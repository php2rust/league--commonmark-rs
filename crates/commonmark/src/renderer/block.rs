//! The renderers of the core blocks: the document and paragraphs.
//!
//! Upstream: league/commonmark src/Renderer/Block/DocumentRenderer.php src/Renderer/Block/ParagraphRenderer.php

use php2rs_compatibility_tools::value::Value;

use super::{ChildNodeRendererInterface, NodeRendererInterface, XmlNodeRendererInterface};
use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::description_list::Description;
use crate::node::Node;
use crate::node::block::{DOCUMENT, PARAGRAPH};
use crate::util::html_element::{Closing, Html, HtmlElement, attributes_from_array};

/// `DocumentRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct DocumentRenderer;

impl Aware for DocumentRenderer {}

impl NodeRendererInterface for DocumentRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(DOCUMENT, node)?;

        let whole_doc = child_renderer.render_nodes(&node.children())?;

        Ok(Some(if whole_doc.is_empty() {
            Html::empty()
        } else {
            format!("{whole_doc}\n").into()
        }))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for DocumentRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("document".to_owned())
    }

    fn get_xml_attributes(&self, _node: &Node) -> Result<Vec<(String, Value)>> {
        Ok(vec![(
            "xmlns".to_owned(),
            Value::from("http://commonmark.org/xml/1.0"),
        )])
    }
}

/// `ParagraphRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ParagraphRenderer;

impl ParagraphRenderer {
    fn in_tight_list(node: &Node) -> bool {
        // Only check up to two (2) levels above this for tightness
        let mut current = node.parent();
        for level in 0..2 {
            let Some(parent) = current else {
                return false;
            };
            if let Some(tight) = parent.value().tight() {
                // Unlike a list, a description directly contains its
                // paragraphs, so those of a nested block aren't its own
                return tight && !(level == 1 && parent.is::<Description>());
            }
            current = parent.parent();
        }

        false
    }
}

impl Aware for ParagraphRenderer {}

impl NodeRendererInterface for ParagraphRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(PARAGRAPH, node)?;

        if Self::in_tight_list(node) {
            return Ok(Some(child_renderer.render_nodes(&node.children())?.into()));
        }

        let attrs = attributes_from_array(&node.attributes());

        Ok(Some(
            HtmlElement::new(
                "p",
                attrs,
                child_renderer.render_nodes(&node.children())?,
                Closing::Normal,
            )
            .into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for ParagraphRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("paragraph".to_owned())
    }

    fn get_xml_attributes(&self, _node: &Node) -> Result<Vec<(String, Value)>> {
        Ok(Vec::new())
    }
}
