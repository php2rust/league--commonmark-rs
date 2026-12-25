//! The renderers of the CommonMark blocks.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Renderer/Block/BlockQuoteRenderer.php src/Extension/CommonMark/Renderer/Block/FencedCodeRenderer.php src/Extension/CommonMark/Renderer/Block/HeadingRenderer.php src/Extension/CommonMark/Renderer/Block/HtmlBlockRenderer.php src/Extension/CommonMark/Renderer/Block/IndentedCodeRenderer.php src/Extension/CommonMark/Renderer/Block/ListBlockRenderer.php src/Extension/CommonMark/Renderer/Block/ListItemRenderer.php src/Extension/CommonMark/Renderer/Block/ThematicBreakRenderer.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, ops};

use crate::config::ReadOnlyConfiguration;
use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::block::html_block::HTML_BLOCK;
use crate::extension::common_mark::node::block::{
    BLOCK_QUOTE, DELIM_PERIOD, FENCED_CODE, FencedCode, HEADING, Heading, INDENTED_CODE,
    LIST_BLOCK, LIST_BLOCK_CLASS_CHAIN, LIST_ITEM, ListBlock, ListData, THEMATIC_BREAK,
    TYPE_BULLET,
};
use crate::node::Node;
use crate::node::block::Paragraph;
use crate::renderer::{
    ChildNodeRendererInterface, ConfigurationSlot, NodeRendererInterface, XmlNodeRendererInterface,
    xml_tag,
};
use crate::util::html_element::{
    AttributeValue, Closing, Html, HtmlElement, attributes_from_array,
};
use crate::util::{html_filter, xml};

fn element(tag: &str, attrs: &PhpArray, contents: impl Into<Html>, closing: Closing) -> Html {
    HtmlElement::new(tag, attributes_from_array(attrs), contents, closing).into()
}

/// `BlockQuoteRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct BlockQuoteRenderer;

impl Aware for BlockQuoteRenderer {}

impl NodeRendererInterface for BlockQuoteRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(BLOCK_QUOTE, node)?;

        let attrs = node.attributes();

        let filling = child_renderer.render_nodes(&node.children())?;
        let inner_separator = child_renderer.get_inner_separator()?;
        if filling.is_empty() {
            return Ok(Some(element(
                "blockquote",
                &attrs,
                inner_separator,
                Closing::Normal,
            )));
        }

        Ok(Some(element(
            "blockquote",
            &attrs,
            format!("{inner_separator}{filling}{inner_separator}"),
            Closing::Normal,
        )))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

xml_tag!(BlockQuoteRenderer, "block_quote");

/// `FencedCodeRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct FencedCodeRenderer;

impl Aware for FencedCodeRenderer {}

impl NodeRendererInterface for FencedCodeRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(FENCED_CODE, node)?;

        let mut attrs = node.attributes();

        let (info_words, literal) = node
            .downcast::<FencedCode>()
            .map_or_default(|code| (code.get_info_words(), code.literal.clone()));
        if let Some(first) = info_words.first().filter(|word| !word.is_empty()) {
            let class = if first.starts_with("language-") {
                first.clone()
            } else {
                format!("language-{first}")
            };

            append(&mut attrs, "class", Value::from(class));
        }

        let code = HtmlElement::new(
            "code",
            attributes_from_array(&attrs),
            xml::escape(&literal),
            Closing::Normal,
        );
        Ok(Some(
            HtmlElement::new("pre", [], code, Closing::Normal).into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

/// `Data::append($key, $value)` on an attributes array.
fn append(attrs: &mut PhpArray, key: &str, value: Value) {
    let key = Key::from(key);
    let mut list = match attrs.get(&key) {
        None | Some(Value::Null) => PhpArray::new(),
        Some(Value::Array(list)) => list.clone(),
        Some(other) => PhpArray::list([other.clone()]),
    };
    let _ = list.push(value);
    attrs.insert(key, Value::Array(list));
}

impl XmlNodeRendererInterface for FencedCodeRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("code_block".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        Node::assert_instance_of(FENCED_CODE, node)?;

        let info = node
            .downcast::<FencedCode>()
            .and_then(|code| code.info.clone());
        Ok(match info {
            Some(info) if !info.is_empty() => vec![("info".to_owned(), Value::from(info))],
            _ => Vec::new(),
        })
    }
}

/// `HeadingRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct HeadingRenderer;

fn heading_level(node: &Node) -> Result<i64> {
    Node::assert_instance_of(HEADING, node)?;
    Ok(node
        .downcast::<Heading>()
        .map_or(1, |heading| heading.level))
}

impl Aware for HeadingRenderer {}

impl NodeRendererInterface for HeadingRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        let tag = format!("h{}", heading_level(node)?);

        let attrs = node.attributes();

        Ok(Some(element(
            &tag,
            &attrs,
            child_renderer.render_nodes(&node.children())?,
            Closing::Normal,
        )))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for HeadingRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("heading".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        Ok(vec![("level".to_owned(), Value::Int(heading_level(node)?))])
    }
}

/// `HtmlBlockRenderer`.
#[derive(Debug, Default)]
pub struct HtmlBlockRenderer {
    config: ConfigurationSlot,
}

impl Aware for HtmlBlockRenderer {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl NodeRendererInterface for HtmlBlockRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(HTML_BLOCK, node)?;

        let html_input = self.config.get(
            "League\\CommonMark\\Extension\\CommonMark\\Renderer\\Block\\HtmlBlockRenderer",
            "html_input",
        )?;

        let html_input =
            ops::to_string(&html_input).map_or_default(|s| s.to_string_lossy().into_owned());
        Ok(Some(
            html_filter::filter(&node.literal().unwrap_or_default(), &html_input)?.into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

xml_tag!(HtmlBlockRenderer, "html_block");

/// `IndentedCodeRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct IndentedCodeRenderer;

impl Aware for IndentedCodeRenderer {}

impl NodeRendererInterface for IndentedCodeRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(INDENTED_CODE, node)?;

        let attrs = node.attributes();

        let code = element(
            "code",
            &attrs,
            xml::escape(&node.literal().unwrap_or_default()),
            Closing::Normal,
        );
        Ok(Some(
            HtmlElement::new("pre", [], code, Closing::Normal).into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

xml_tag!(IndentedCodeRenderer, "code_block");

/// `ListBlockRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ListBlockRenderer;

fn list_block(node: &Node) -> Result<ListBlock> {
    Node::assert_instance_of(LIST_BLOCK, node)?;
    Ok(node.downcast::<ListBlock>().map_or_else(
        || ListBlock {
            tight: false,
            list_data: ListData::default(),
            class_chain: LIST_BLOCK_CLASS_CHAIN,
        },
        |block| block.clone(),
    ))
}

impl Aware for ListBlockRenderer {}

impl NodeRendererInterface for ListBlockRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        let list_data = list_block(node)?.list_data;

        let tag = if list_data.r#type == TYPE_BULLET {
            "ul"
        } else {
            "ol"
        };

        let mut attrs = attributes_from_array(&node.attributes());

        if let Some(start) = list_data.start.filter(|&start| start != 1) {
            set_attribute(&mut attrs, "start", start.to_string());
        }

        let inner_separator = child_renderer.get_inner_separator()?;

        Ok(Some(
            HtmlElement::new(
                tag,
                attrs,
                format!(
                    "{inner_separator}{}{inner_separator}",
                    child_renderer.render_nodes(&node.children())?
                ),
                Closing::Normal,
            )
            .into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

/// `$attrs[$name] = $value`: replaces the value in place or adds it last.
pub(crate) fn set_attribute(
    attrs: &mut Vec<(String, AttributeValue)>,
    name: &str,
    value: impl Into<AttributeValue>,
) {
    let value = value.into();
    if let Some(slot) = attrs.iter_mut().find(|(key, _)| key == name) {
        slot.1 = value;
    } else {
        attrs.push((name.to_owned(), value));
    }
}

impl XmlNodeRendererInterface for ListBlockRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("list".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        let block = list_block(node)?;
        let data = block.list_data;

        if data.r#type == TYPE_BULLET {
            return Ok(vec![
                ("type".to_owned(), Value::from(data.r#type)),
                (
                    "tight".to_owned(),
                    Value::from(if block.tight { "true" } else { "false" }),
                ),
            ]);
        }

        Ok(vec![
            ("type".to_owned(), Value::from(data.r#type)),
            ("start".to_owned(), Value::Int(data.start.unwrap_or(1))),
            ("tight".to_owned(), Value::Bool(block.tight)),
            (
                "delimiter".to_owned(),
                Value::from(data.delimiter.unwrap_or_else(|| DELIM_PERIOD.to_owned())),
            ),
        ])
    }
}

/// `ListItemRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ListItemRenderer;

impl ListItemRenderer {
    fn needs_block_separator(child: Option<&Node>, in_tight_list: bool) -> bool {
        let Some(child) = child else {
            return false;
        };

        if child.is::<Paragraph>() && in_tight_list {
            return false;
        }

        child.is_block()
    }
}

impl Aware for ListItemRenderer {}

impl NodeRendererInterface for ListItemRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(LIST_ITEM, node)?;

        let mut contents = child_renderer.render_nodes(&node.children())?;

        let in_tight_list = node
            .parent()
            .is_some_and(|parent| parent.value().tight() == Some(true));

        if Self::needs_block_separator(node.first_child().as_ref(), in_tight_list) {
            contents = format!("\n{contents}");
        }

        if Self::needs_block_separator(node.last_child().as_ref(), in_tight_list) {
            contents.push('\n');
        }

        let attrs = node.attributes();

        Ok(Some(element("li", &attrs, contents, Closing::Normal)))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

xml_tag!(ListItemRenderer, "item");

/// `ThematicBreakRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ThematicBreakRenderer;

impl Aware for ThematicBreakRenderer {}

impl NodeRendererInterface for ThematicBreakRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(THEMATIC_BREAK, node)?;

        let attrs = node.attributes();

        Ok(Some(element("hr", &attrs, "", Closing::SelfClosing)))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

xml_tag!(ThematicBreakRenderer, "thematic_break");
