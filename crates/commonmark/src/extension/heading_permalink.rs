//! `HeadingPermalinkExtension`: a permalink anchor in each heading.
//!
//! Upstream: league/commonmark src/Extension/HeadingPermalink/HeadingPermalinkExtension.php src/Extension/HeadingPermalink/HeadingPermalink.php src/Extension/HeadingPermalink/HeadingPermalinkProcessor.php src/Extension/HeadingPermalink/HeadingPermalinkRenderer.php

#![expect(
    clippy::disallowed_types,
    reason = "the processor and the renderer are shared like PHP objects by the environment"
)]

use std::cell::RefCell;
use std::rc::Rc;

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, ops};

use crate::config::{Configuration, Expect, ReadOnlyConfiguration};
use crate::environment::{Aware, Environment, ExtensionInterface, WeakEnvironment};
use crate::event::{DOCUMENT_PARSED_EVENT, DocumentParsedEvent};
use crate::exception::{Error, Result};
use crate::extension::common_mark::node::block::Heading;
use crate::node::node_iterator::FLAG_BLOCKS_ONLY;
use crate::node::string_container_helper::get_child_text;
use crate::node::{ABSTRACT_INLINE, Node, NodeValue, RAW_MARKUP_CONTAINER_INTERFACE};
use crate::normalizer::NormalizerObject;
use crate::renderer::{
    ChildNodeRendererInterface, ConfigurationSlot, NodeRendererInterface, XmlNodeRendererInterface,
};
use crate::util::html_element::{Closing, Html, HtmlElement, attributes_from_array};

/// `League\CommonMark\Extension\HeadingPermalink\HeadingPermalink`.
pub const HEADING_PERMALINK: &str =
    "League\\CommonMark\\Extension\\HeadingPermalink\\HeadingPermalink";

/// `HeadingPermalinkProcessor::INSERT_BEFORE`.
pub const INSERT_BEFORE: &str = "before";
/// `HeadingPermalinkProcessor::INSERT_AFTER`.
pub const INSERT_AFTER: &str = "after";
/// `HeadingPermalinkProcessor::INSERT_NONE`.
pub const INSERT_NONE: &str = "none";

/// `HeadingPermalinkRenderer::DEFAULT_SYMBOL`.
pub const DEFAULT_SYMBOL: &str = "¶";

/// `HeadingPermalinkExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct HeadingPermalinkExtension;

impl ExtensionInterface for HeadingPermalinkExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        builder.add_schema(
            "heading_permalink",
            Expect::structure([
                (
                    "min_heading_level",
                    Expect::int().min(1.0).max(6.0).default(1),
                ),
                (
                    "max_heading_level",
                    Expect::int().min(1.0).max(6.0).default(6),
                ),
                (
                    "insert",
                    Expect::any_of_values([INSERT_BEFORE, INSERT_AFTER, INSERT_NONE])
                        .default(INSERT_BEFORE),
                ),
                ("id_prefix", Expect::string().default("content")),
                ("apply_id_to_heading", Expect::bool().default(false)),
                ("heading_class", Expect::string().default("")),
                ("fragment_prefix", Expect::string().default("content")),
                ("html_class", Expect::string().default("heading-permalink")),
                ("title", Expect::string().default("Permalink")),
                ("symbol", Expect::string().default(DEFAULT_SYMBOL)),
                ("aria_hidden", Expect::bool().default(true)),
            ]),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        let processor = Rc::new(HeadingPermalinkProcessor::default());
        let listener = Rc::clone(&processor);
        environment.add_event_listener_on(
            DOCUMENT_PARSED_EVENT,
            Rc::new(move |event| {
                event
                    .downcast_mut::<DocumentParsedEvent>()
                    .map_or(Ok(()), |event| listener.invoke(event))
            }),
            processor.as_ref(),
            -100,
        )?;
        environment.add_renderer(
            HEADING_PERMALINK,
            Rc::new(HeadingPermalinkRenderer::default()),
            0,
        )?;
        Ok(())
    }
}

/// `HeadingPermalink`: the permalink anchor of a heading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeadingPermalink {
    slug: String,
}

impl HeadingPermalink {
    /// `new HeadingPermalink($slug)`.
    pub fn new(slug: impl Into<String>) -> Self {
        Self { slug: slug.into() }
    }

    /// `new HeadingPermalink($slug)` as a node.
    pub fn node(slug: impl Into<String>) -> Node {
        Node::new(Self::new(slug))
    }

    /// `getSlug()`.
    pub fn get_slug(&self) -> &str {
        &self.slug
    }
}

impl NodeValue for HeadingPermalink {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("slug", Value::from(self.slug.as_str()))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[HEADING_PERMALINK, ABSTRACT_INLINE]
    }
}

/// `HeadingPermalinkProcessor`: adds a [`HeadingPermalink`] to each
/// heading when the document is parsed.
#[derive(Debug, Default)]
pub struct HeadingPermalinkProcessor {
    environment: RefCell<WeakEnvironment>,
    slug_normalizer: RefCell<Option<Object>>,
    config: RefCell<Option<ReadOnlyConfiguration>>,
}

impl Aware for HeadingPermalinkProcessor {
    fn set_environment(&self, environment: &WeakEnvironment) {
        environment.clone_into(&mut self.environment.borrow_mut());
    }

    fn set_configuration(&self, _configuration: &ReadOnlyConfiguration) -> Result<()> {
        let environment = self.environment.borrow().upgrade();
        environment.map_or(Ok(()), |environment| self.set_environment_ref(&environment))
    }
}

impl HeadingPermalinkProcessor {
    /// `setEnvironment($environment)`: keeps the configuration and the slug
    /// normalizer of the environment.
    ///
    /// # Errors
    ///
    /// When a `slug_normalizer` option is invalid.
    pub fn set_environment_ref(&self, environment: &Environment) -> Result<()> {
        *self.config.borrow_mut() = Some(environment.get_configuration());
        *self.slug_normalizer.borrow_mut() = Some(environment.get_slug_normalizer()?);
        Ok(())
    }

    fn config(&self) -> Result<ReadOnlyConfiguration> {
        self.config.borrow().clone().ok_or_else(|| Error::Php {
            class: "Error",
            message: "Typed property League\\CommonMark\\Extension\\HeadingPermalink\\HeadingPermalinkProcessor::$config must not be accessed before initialization".to_owned(),
        })
    }

    /// `__invoke($e)`.
    ///
    /// # Errors
    ///
    /// `InvalidConfigurationException` for an invalid `insert` option, or
    /// when an option cannot be read.
    pub fn invoke(&self, e: &DocumentParsedEvent) -> Result<()> {
        let config = self.config()?;
        let min = ops::to_int(&config.get("heading_permalink/min_heading_level")?);
        let max = ops::to_int(&config.get("heading_permalink/max_heading_level")?);
        let apply_to_heading = config
            .get("heading_permalink/apply_id_to_heading")?
            .is_truthy();
        let mut id_prefix = to_string(&config.get("heading_permalink/id_prefix")?);
        let slug_length = ops::to_int(&config.get("slug_normalizer/max_length")?);
        let heading_class = to_string(&config.get("heading_permalink/heading_class")?);

        if !id_prefix.is_empty() {
            id_prefix.push('-');
        }

        for node in e.get_document().iterator(FLAG_BLOCKS_ONLY) {
            let level = node.downcast::<Heading>().map(|heading| heading.level);
            if let Some(level) = level
                && level >= min
                && level <= max
            {
                self.add_heading_link(
                    &config,
                    &node,
                    slug_length,
                    &id_prefix,
                    apply_to_heading,
                    &heading_class,
                )?;
            }
        }
        Ok(())
    }

    fn add_heading_link(
        &self,
        config: &ReadOnlyConfiguration,
        heading: &Node,
        slug_length: i64,
        id_prefix: &str,
        apply_to_heading: bool,
        heading_class: &str,
    ) -> Result<()> {
        let text = get_child_text(heading, &[RAW_MARKUP_CONTAINER_INTERFACE]);
        // The context has no `node` entry: a node is not a PHP value here.
        let mut context = PhpArray::new();
        context.insert("length", Value::from(slug_length));
        let normalizer = self.slug_normalizer.borrow().clone();
        let mut slug = normalizer
            .as_ref()
            .and_then(|normalizer| normalizer.downcast_ref::<NormalizerObject>())
            .and_then(|normalizer| normalizer.with(|n| n.normalize(&text, &context)))
            .unwrap_or_default();

        if apply_to_heading {
            // The id may have been set by other code, so it isn't
            // guaranteed to be a usable string
            let existing_id = if heading.data().has("attributes/id")? {
                heading.data().get("attributes/id")?
            } else {
                Value::Null
            };
            if let Value::String(existing_id) = &existing_id
                && !existing_id.as_bytes().is_empty()
            {
                slug = existing_id.to_string_lossy().into_owned();
            }
            heading
                .data_mut()
                .set("attributes/id", Value::from(format!("{id_prefix}{slug}")))?;
        }

        if !heading_class.is_empty() {
            heading
                .data_mut()
                .append("attributes/class", Value::from(heading_class))?;
        }

        let heading_link_anchor = HeadingPermalink::node(slug);

        match config.get("heading_permalink/insert")? {
            Value::String(insert) if insert.as_bytes() == INSERT_BEFORE.as_bytes() => {
                heading.prepend_child(&heading_link_anchor)
            }
            Value::String(insert) if insert.as_bytes() == INSERT_AFTER.as_bytes() => {
                heading.append_child(&heading_link_anchor)
            }
            Value::String(insert) if insert.as_bytes() == INSERT_NONE.as_bytes() => Ok(()),
            _ => Err(Error::InvalidConfiguration(
                "Invalid configuration value for heading_permalink/insert; expected 'before', 'after', or 'none'".to_owned(),
            )),
        }
    }
}

/// `(string) $value`.
fn to_string(value: &Value) -> String {
    ops::to_string(value).map_or_else(|_| String::new(), |s| s.to_string_lossy().into_owned())
}

/// `htmlspecialchars($string)` (`ENT_QUOTES | ENT_SUBSTITUTE`).
fn htmlspecialchars(string: &str) -> String {
    let mut escaped = String::with_capacity(string.len());
    for c in string.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#039;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

/// `HeadingPermalinkRenderer`.
#[derive(Debug, Default)]
pub struct HeadingPermalinkRenderer {
    config: ConfigurationSlot,
}

const RENDERER_CLASS: &str =
    "League\\CommonMark\\Extension\\HeadingPermalink\\HeadingPermalinkRenderer";

impl Aware for HeadingPermalinkRenderer {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl NodeRendererInterface for HeadingPermalinkRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(HEADING_PERMALINK, node)?;

        let slug = node
            .downcast::<HeadingPermalink>()
            .map_or_else(String::new, |permalink| permalink.slug.clone());

        let get = |key: &str| self.config.get(RENDERER_CLASS, key);

        let mut fragment_prefix = to_string(&get("heading_permalink/fragment_prefix")?);
        if !fragment_prefix.is_empty() {
            fragment_prefix.push('-');
        }

        let mut attrs = node.data().get_data("attributes")?;
        let append_id = !get("heading_permalink/apply_id_to_heading")?.is_truthy();

        if append_id {
            let mut id_prefix = to_string(&get("heading_permalink/id_prefix")?);
            if !id_prefix.is_empty() {
                id_prefix.push('-');
            }

            attrs.set("id", Value::from(format!("{id_prefix}{slug}")))?;
        }

        attrs.set("href", Value::from(format!("#{fragment_prefix}{slug}")))?;
        attrs.append("class", get("heading_permalink/html_class")?)?;

        let hidden = get("heading_permalink/aria_hidden")?;
        if hidden.is_truthy() {
            attrs.set("aria-hidden", Value::from("true"))?;
            // A focusable element removed from the accessibility tree is a
            // WCAG 4.1.2 failure, so the link must also be taken out of
            // the tab order
            attrs.set("tabindex", Value::from("-1"))?;
        }

        attrs.set("title", get("heading_permalink/title")?)?;

        let symbol = to_string(&get("heading_permalink/symbol")?);

        Ok(Some(
            HtmlElement::new(
                "a",
                attributes_from_array(&attrs.export()),
                htmlspecialchars(&symbol),
                Closing::Normal,
            )
            .into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for HeadingPermalinkRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("heading_permalink".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        Node::assert_instance_of(HEADING_PERMALINK, node)?;

        let slug = node
            .downcast::<HeadingPermalink>()
            .map_or_else(String::new, |permalink| permalink.slug.clone());
        Ok(vec![("slug".to_owned(), Value::from(slug))])
    }
}
