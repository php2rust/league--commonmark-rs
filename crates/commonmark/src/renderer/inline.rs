//! The renderers of the core inlines: text and newlines.
//!
//! Upstream: league/commonmark src/Renderer/Inline/NewlineRenderer.php src/Renderer/Inline/TextRenderer.php

use std::cell::RefCell;

use php2rs_compatibility_tools::value::Value;

use super::{
    ChildNodeRendererInterface, NodeRendererInterface, XmlNodeRendererInterface, string_option,
};
use crate::config::ReadOnlyConfiguration;
use crate::environment::Aware;
use crate::exception::{Error, Result};
use crate::node::Node;
use crate::node::inline::{HARDBREAK, NEWLINE, Newline, SOFTBREAK, TEXT};
use crate::util::html_element::Html;
use crate::util::xml;

/// `NewlineRenderer`.
#[derive(Debug, Default)]
pub struct NewlineRenderer {
    config: RefCell<Option<ReadOnlyConfiguration>>,
}

impl Aware for NewlineRenderer {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        *self.config.borrow_mut() = Some(configuration.clone());
        Ok(())
    }
}

fn newline_type(node: &Node) -> Result<i64> {
    Node::assert_instance_of(NEWLINE, node)?;
    Ok(node
        .downcast::<Newline>()
        .map_or(SOFTBREAK, |n| n.get_type()))
}

impl NodeRendererInterface for NewlineRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        if newline_type(node)? == HARDBREAK {
            return Ok(Some("<br />\n".into()));
        }

        let config = self.config.borrow();
        let config = config.as_ref().ok_or_else(|| {
            Error::Php {
                class: "Error",
                message: "Typed property League\\CommonMark\\Renderer\\Inline\\NewlineRenderer::$config must not be accessed before initialization".to_owned(),
            }
        })?;
        Ok(Some(string_option(config, "renderer/soft_break")?.into()))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for NewlineRenderer {
    fn get_xml_tag_name(&self, node: &Node) -> Result<String> {
        let name = if newline_type(node)? == SOFTBREAK {
            "softbreak"
        } else {
            "linebreak"
        };
        Ok(name.to_owned())
    }

    fn get_xml_attributes(&self, _node: &Node) -> Result<Vec<(String, Value)>> {
        Ok(Vec::new())
    }
}

/// `TextRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct TextRenderer;

impl Aware for TextRenderer {}

impl NodeRendererInterface for TextRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(TEXT, node)?;

        Ok(Some(
            xml::escape(&node.literal().unwrap_or_default()).into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for TextRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("text".to_owned())
    }

    fn get_xml_attributes(&self, _node: &Node) -> Result<Vec<(String, Value)>> {
        Ok(Vec::new())
    }
}
