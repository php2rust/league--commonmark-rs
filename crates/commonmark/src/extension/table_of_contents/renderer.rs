//! The table of contents renderers.
//!
//! Upstream: league/commonmark src/Extension/TableOfContents/TableOfContentsPlaceholderRenderer.php src/Extension/TableOfContents/TableOfContentsReferenceRenderer.php src/Extension/TableOfContents/TableOfContentsRenderer.php

use php2rs_compatibility_tools::value::Value;

use super::node::{TABLE_OF_CONTENTS_REFERENCE, TableOfContentsReference};
use crate::environment::Aware;
use crate::exception::{Error, Result};
use crate::node::Node;
use crate::renderer::{
    ChildNodeRendererInterface, NodeRendererInterface, SharedNodeRenderer,
    XmlNodeRendererInterface, xml_tag,
};
use crate::util::html_element::Html;

/// `TableOfContentsPlaceholderRenderer`: a placeholder that could not be
/// replaced, so the parser won't error out.
#[derive(Debug, Default, Clone, Copy)]
pub struct TableOfContentsPlaceholderRenderer;

impl Aware for TableOfContentsPlaceholderRenderer {}

impl NodeRendererInterface for TableOfContentsPlaceholderRenderer {
    fn render(
        &self,
        _node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Ok(Some(Html::from("<!-- table of contents -->")))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

xml_tag!(
    TableOfContentsPlaceholderRenderer,
    "table_of_contents_placeholder"
);

/// `TableOfContentsReferenceRenderer`: the shared table of contents,
/// rendered once.
#[derive(Debug, Default, Clone, Copy)]
pub struct TableOfContentsReferenceRenderer;

impl Aware for TableOfContentsReferenceRenderer {}

impl NodeRendererInterface for TableOfContentsReferenceRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(TABLE_OF_CONTENTS_REFERENCE, node)?;

        let Some((toc, cache)) = node
            .downcast::<TableOfContentsReference>()
            .map(|reference| {
                (
                    reference.get_table_of_contents(),
                    reference.get_render_cache(),
                )
            })
        else {
            return Ok(Some(Html::empty()));
        };

        let html = if let Some(html) = cache.get_html() {
            html
        } else {
            let html = child_renderer.render_nodes(&[toc])?;
            cache.set_html(html.clone());
            html
        };

        Ok(Some(Html::from(html)))
    }
}

/// `TableOfContentsRenderer`: renders as its inner (list block) renderer,
/// with its own XML tag.
#[derive(Debug)]
pub struct TableOfContentsRenderer {
    inner_renderer: SharedNodeRenderer,
}

impl TableOfContentsRenderer {
    /// `new TableOfContentsRenderer($innerRenderer)`: the inner renderer
    /// is also an `XmlNodeRendererInterface`.
    pub fn new(inner_renderer: SharedNodeRenderer) -> Self {
        Self { inner_renderer }
    }
}

impl Aware for TableOfContentsRenderer {}

impl NodeRendererInterface for TableOfContentsRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        self.inner_renderer.render(node, child_renderer)
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for TableOfContentsRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("table_of_contents".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        self.inner_renderer
            .as_xml()
            .ok_or_else(|| Error::Php {
                class: "Error",
                message: "Call to undefined method getXmlAttributes()".to_owned(),
            })?
            .get_xml_attributes(node)
    }
}
