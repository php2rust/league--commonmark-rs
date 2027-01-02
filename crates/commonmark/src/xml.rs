//! Markdown to XML: the XML renderer, its fallback for nodes whose
//! renderers have no XML form, and the converter.
//!
//! Upstream: league/commonmark src/Xml/FallbackNodeXmlRenderer.php src/Xml/MarkdownToXmlConverter.php src/Xml/XmlRenderer.php

#![expect(
    clippy::disallowed_types,
    reason = "the renderer shares the environment and its renderers like PHP objects"
)]

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt::Write as _;
use std::rc::Rc;

use php2rs_compatibility_tools::value::{Key, Value, ops};

use crate::environment::EnvironmentRef;
use crate::event::DocumentPreRenderEvent;
use crate::exception::{Error, Result};
use crate::node::Node;
use crate::output::RenderedContent;
use crate::parser::MarkdownParser;
use crate::renderer::{DocumentRendererInterface, SharedNodeRenderer, XmlNodeRendererInterface};
use crate::util::xml;

/// `FallbackNodeXmlRenderer`: the tag name comes from the node's class,
/// the attributes from its data and its own properties.
#[derive(Debug, Default)]
pub struct FallbackNodeXmlRenderer {
    class_cache: RefCell<HashMap<&'static str, String>>,
}

impl FallbackNodeXmlRenderer {
    /// `isValueUsable($var)`: a string, an int, a float or a bool.
    const fn is_value_usable(var: &Value) -> bool {
        matches!(
            var,
            Value::String(_) | Value::Int(_) | Value::Float(_) | Value::Bool(_)
        )
    }
}

impl XmlNodeRendererInterface for FallbackNodeXmlRenderer {
    fn get_xml_tag_name(&self, node: &Node) -> Result<String> {
        let class_name = node.value().class_chain()[0];
        if let Some(tag) = self.class_cache.borrow().get(class_name) {
            return Ok(tag.clone());
        }

        let r#type = if node.is_block() { "block" } else { "inline" };
        let short_name = if class_name.contains("@anonymous") {
            "anonymous".to_owned()
        } else {
            class_name
                .rsplit('\\')
                .next()
                .unwrap_or(class_name)
                .to_ascii_lowercase()
        };

        let tag = format!("custom_{type}_{short_name}");
        self.class_cache
            .borrow_mut()
            .insert(class_name, tag.clone());
        Ok(tag)
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        let mut attrs: Vec<(String, Value)> = Vec::new();
        let mut set = |key: String, value: Value| {
            if let Some(slot) = attrs.iter_mut().find(|(k, _)| *k == key) {
                slot.1 = value;
            } else {
                attrs.push((key, value));
            }
        };
        for (k, v) in node.data().export().iter() {
            if Self::is_value_usable(v) {
                let key = match k {
                    Key::Int(i) => i.to_string(),
                    Key::Str(s) => s.to_string_lossy().into_owned(),
                };
                set(key, v.clone());
            }
        }

        for (name, value) in node.value().properties() {
            if Self::is_value_usable(&value) {
                set(name.to_owned(), value);
            }
        }

        Ok(attrs)
    }
}

/// `XmlRenderer`.
#[derive(Debug)]
pub struct XmlRenderer {
    environment: EnvironmentRef,
    fallback_renderer: Rc<FallbackNodeXmlRenderer>,
    renderer_cache: RefCell<HashMap<&'static str, Option<SharedNodeRenderer>>>,
}

/// `XmlRenderer::INDENTATION`.
const INDENTATION: &str = "    ";

impl XmlRenderer {
    /// `new XmlRenderer($environment)`.
    pub fn new(environment: EnvironmentRef) -> Self {
        Self {
            environment,
            fallback_renderer: Rc::new(FallbackNodeXmlRenderer::default()),
            renderer_cache: RefCell::new(HashMap::new()),
        }
    }

    fn get_max_indentation_level(&self) -> Result<usize> {
        let level = ops::to_int(
            &self
                .environment
                .get_configuration()
                .get("xml/max_indentation_level")?,
        );
        Ok(usize::try_from(level).unwrap_or(0))
    }

    fn tag(name: &str, attrs: &[(String, Value)], self_closing: bool) -> Result<String> {
        let mut result = format!("<{name}");
        for (key, value) in attrs {
            let _ = write!(result, " {key}=\"{}\"", Self::convert_and_escape(value)?);
        }

        if self_closing {
            result.push_str(" /");
        }

        result.push('>');

        Ok(result)
    }

    fn convert_and_escape(value: &Value) -> Result<String> {
        match value {
            Value::String(s) => Ok(Self::escape(&s.to_string_lossy())),
            Value::Int(_) | Value::Float(_) => Ok(ops::to_string(value)
                .map_or_else(|_| String::new(), |s| s.to_string_lossy().into_owned())),
            Value::Bool(b) => Ok(if *b { "true" } else { "false" }.to_owned()),
            _ => Err(Error::InvalidArgument(
                "$value must be a string, int, float, or bool".to_owned(),
            )),
        }
    }

    /// The XML renderer of the node's class: the first renderer the
    /// environment has for it that is an `XmlNodeRendererInterface`, or
    /// `None` for the fallback.
    /// `escape($string)`: like cmark, replaces the characters that XML 1.0
    /// doesn't allow, not even as references, with U+FFFD.
    fn escape(string: &str) -> String {
        xml::escape(&string.replace(
            |c: char| {
                matches!(
                    c,
                    '\0'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\u{fffe}' | '\u{ffff}'
                )
            },
            "\u{fffd}",
        ))
    }

    fn find_xml_renderer(&self, node: &Node) -> Result<Option<SharedNodeRenderer>> {
        let class_chain = node.value().class_chain();
        let class = class_chain[0];

        if let Some(renderer) = self.renderer_cache.borrow().get(class) {
            return Ok(renderer.clone());
        }

        let found = self
            .environment
            .get_renderers_for_class(class_chain)?
            .into_iter()
            .find(|renderer| renderer.as_xml().is_some());
        self.renderer_cache
            .borrow_mut()
            .insert(class, found.clone());
        Ok(found)
    }
}

impl DocumentRendererInterface for XmlRenderer {
    fn render_document(&self, document: &Node) -> Result<RenderedContent> {
        self.environment
            .dispatch(&mut DocumentPreRenderEvent::new(document.clone(), "xml"))?;

        // Indentation is purely cosmetic, so it's capped to keep the output
        // size linear (rather than quadratic) with respect to the depth of
        // the document.
        let max_indent = self.get_max_indentation_level()?;

        let mut xml = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>");

        let mut indent: usize = 0;
        for event in document.walker() {
            let node = event.get_node();

            let close_immediately = !node.has_children();
            let literal = node.literal();
            let self_closing = close_immediately && literal.is_none();

            let renderer = self.find_xml_renderer(node)?;
            let xml_renderer: &dyn XmlNodeRendererInterface = match &renderer {
                Some(renderer) => renderer.as_xml().unwrap_or(&*self.fallback_renderer),
                None => &*self.fallback_renderer,
            };
            let tag_name = xml_renderer.get_xml_tag_name(node)?;

            if event.is_entering() {
                let attrs = xml_renderer.get_xml_attributes(node)?;

                xml.push('\n');
                xml.push_str(&INDENTATION.repeat(indent.min(max_indent)));
                xml.push_str(&Self::tag(&tag_name, &attrs, self_closing)?);

                if let Some(literal) = &literal {
                    xml.push_str(&Self::escape(literal));
                }

                if close_immediately && !self_closing {
                    xml.push_str(&Self::tag(&format!("/{tag_name}"), &[], false)?);
                }

                if !close_immediately {
                    indent += 1;
                }
            } else if !close_immediately {
                indent = indent.saturating_sub(1);
                xml.push('\n');
                xml.push_str(&INDENTATION.repeat(indent.min(max_indent)));
                xml.push_str(&Self::tag(&format!("/{tag_name}"), &[], false)?);
            }
        }

        xml.push('\n');
        Ok(RenderedContent::new(document.clone(), xml))
    }
}

/// `MarkdownToXmlConverter`.
#[derive(Debug)]
pub struct MarkdownToXmlConverter {
    parser: RefCell<MarkdownParser>,
    renderer: XmlRenderer,
}

impl MarkdownToXmlConverter {
    /// `new MarkdownToXmlConverter($environment)`.
    pub fn new(environment: EnvironmentRef) -> Self {
        Self {
            parser: RefCell::new(MarkdownParser::new(Rc::clone(&environment))),
            renderer: XmlRenderer::new(environment),
        }
    }

    /// `convert($input)`: converts Markdown to XML.
    ///
    /// # Errors
    ///
    /// `UnexpectedEncodingException` for input that is not UTF-8, or the
    /// error of a parser, a renderer or an event listener.
    pub fn convert(&self, input: impl AsRef<[u8]>) -> Result<RenderedContent> {
        let document = self.parser.borrow_mut().parse(input.as_ref())?;
        self.renderer.render_document(&document)
    }

    /// `__invoke($input)`: the same as [`MarkdownToXmlConverter::convert`].
    ///
    /// # Errors
    ///
    /// As [`MarkdownToXmlConverter::convert`].
    pub fn invoke(&self, input: impl AsRef<[u8]>) -> Result<RenderedContent> {
        self.convert(input)
    }
}
