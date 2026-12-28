//! The table renderers.
//!
//! Upstream: league/commonmark src/Extension/Table/TableRenderer.php src/Extension/Table/TableSectionRenderer.php src/Extension/Table/TableRowRenderer.php src/Extension/Table/TableCellRenderer.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use super::node::{
    ALIGN_CENTER, ALIGN_LEFT, ALIGN_RIGHT, TABLE, TABLE_CELL, TABLE_ROW, TABLE_SECTION, TYPE_HEAD,
    TYPE_HEADER, TableCell, TableSection,
};
use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::attributes::merge_attributes;
use crate::node::Node;
use crate::renderer::{
    ChildNodeRendererInterface, NodeRendererInterface, XmlNodeRendererInterface, xml_tag,
};
use crate::util::html_element::{Closing, Html, HtmlElement, attributes_from_array};
use crate::util::mb;

fn element(tag: &str, attrs: &PhpArray, contents: impl Into<Html>) -> Html {
    HtmlElement::new(tag, attributes_from_array(attrs), contents, Closing::Normal).into()
}

/// `TableRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct TableRenderer;

impl Aware for TableRenderer {}

impl NodeRendererInterface for TableRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(TABLE, node)?;

        let attrs = node.attributes();

        let separator = child_renderer.get_inner_separator()?;

        let children = child_renderer.render_nodes(&node.children())?;

        Ok(Some(element(
            "table",
            &attrs,
            format!("{separator}{}{separator}", mb::trim(&children)),
        )))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

xml_tag!(TableRenderer, "table");

/// `TableSectionRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct TableSectionRenderer;

impl Aware for TableSectionRenderer {}

impl NodeRendererInterface for TableSectionRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(TABLE_SECTION, node)?;

        if !node.has_children() {
            return Ok(Some(Html::empty()));
        }

        let attrs = node.attributes();

        let separator = child_renderer.get_inner_separator()?;

        let is_head = node
            .downcast::<TableSection>()
            .is_some_and(|section| section.get_type() == TYPE_HEAD);
        let tag = if is_head { "thead" } else { "tbody" };

        let children = child_renderer.render_nodes(&node.children())?;
        Ok(Some(element(
            tag,
            &attrs,
            format!("{separator}{children}{separator}"),
        )))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for TableSectionRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("table_section".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        Node::assert_instance_of(TABLE_SECTION, node)?;

        let r#type = node
            .downcast::<TableSection>()
            .map_or_else(String::new, |section| section.get_type().to_owned());
        Ok(vec![("type".to_owned(), Value::from(r#type))])
    }
}

/// `TableRowRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct TableRowRenderer;

impl Aware for TableRowRenderer {}

impl NodeRendererInterface for TableRowRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(TABLE_ROW, node)?;

        let attrs = node.attributes();

        let separator = child_renderer.get_inner_separator()?;

        let children = child_renderer.render_nodes(&node.children())?;
        Ok(Some(element(
            "tr",
            &attrs,
            format!("{separator}{children}{separator}"),
        )))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

xml_tag!(TableRowRenderer, "table_row");

/// `TableCellRenderer`.
#[derive(Debug, Clone)]
pub struct TableCellRenderer {
    alignment_attributes: PhpArray,
}

impl Default for TableCellRenderer {
    fn default() -> Self {
        Self::new(Self::default_attributes())
    }
}

impl TableCellRenderer {
    /// `new TableCellRenderer($alignmentAttributes)`: the attributes of each
    /// alignment (`left`, `center`, `right`).
    pub const fn new(alignment_attributes: PhpArray) -> Self {
        Self {
            alignment_attributes,
        }
    }

    /// `TableCellRenderer::DEFAULT_ATTRIBUTES`.
    pub fn default_attributes() -> PhpArray {
        let mut attributes = PhpArray::new();
        for align in [ALIGN_LEFT, ALIGN_CENTER, ALIGN_RIGHT] {
            let mut attrs = PhpArray::new();
            attrs.insert("align", Value::from(align));
            attributes.insert(align, Value::Array(attrs));
        }
        attributes
    }
}

impl Aware for TableCellRenderer {}

impl NodeRendererInterface for TableCellRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(TABLE_CELL, node)?;

        let mut attrs = node.attributes();

        let (align, is_header) = node.downcast::<TableCell>().map_or((None, false), |cell| {
            (
                cell.get_align().map(str::to_owned),
                cell.get_type() == TYPE_HEADER,
            )
        });
        if let Some(alignment) = align {
            let extra = match self
                .alignment_attributes
                .get(&Key::from(alignment.as_str()))
            {
                Some(Value::Array(extra)) => extra.clone(),
                _ => PhpArray::new(),
            };
            attrs = merge_attributes(&attrs, &extra);
        }

        let tag = if is_header { "th" } else { "td" };

        let children = child_renderer.render_nodes(&node.children())?;
        Ok(Some(element(tag, &attrs, children)))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for TableCellRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("table_cell".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        Node::assert_instance_of(TABLE_CELL, node)?;

        let (r#type, align) = node
            .downcast::<TableCell>()
            .map_or_else(Default::default, |cell| {
                (
                    cell.get_type().to_owned(),
                    cell.get_align().map(str::to_owned),
                )
            });
        let mut ret = vec![("type".to_owned(), Value::from(r#type))];
        if let Some(align) = align {
            ret.push(("align".to_owned(), Value::from(align)));
        }
        Ok(ret)
    }
}
