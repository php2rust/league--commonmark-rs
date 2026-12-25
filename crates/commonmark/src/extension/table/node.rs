//! The table nodes.
//!
//! Upstream: league/commonmark src/Extension/Table/Table.php src/Extension/Table/TableSection.php src/Extension/Table/TableRow.php src/Extension/Table/TableCell.php

use php2rs_compatibility_tools::value::Value;

use crate::node::{ABSTRACT_BLOCK, Node, NodeValue};

/// `League\CommonMark\Extension\Table\Table`.
pub const TABLE: &str = "League\\CommonMark\\Extension\\Table\\Table";
/// `League\CommonMark\Extension\Table\TableSection`.
pub const TABLE_SECTION: &str = "League\\CommonMark\\Extension\\Table\\TableSection";
/// `League\CommonMark\Extension\Table\TableRow`.
pub const TABLE_ROW: &str = "League\\CommonMark\\Extension\\Table\\TableRow";
/// `League\CommonMark\Extension\Table\TableCell`.
pub const TABLE_CELL: &str = "League\\CommonMark\\Extension\\Table\\TableCell";

/// `TableSection::TYPE_HEAD`.
pub const TYPE_HEAD: &str = "head";
/// `TableSection::TYPE_BODY`.
pub const TYPE_BODY: &str = "body";
/// `TableCell::TYPE_HEADER`.
pub const TYPE_HEADER: &str = "header";
/// `TableCell::TYPE_DATA`.
pub const TYPE_DATA: &str = "data";
/// `TableCell::ALIGN_LEFT`.
pub const ALIGN_LEFT: &str = "left";
/// `TableCell::ALIGN_RIGHT`.
pub const ALIGN_RIGHT: &str = "right";
/// `TableCell::ALIGN_CENTER`.
pub const ALIGN_CENTER: &str = "center";

/// `Table`.
#[derive(Debug, Clone, Copy, Default)]
pub struct Table;

impl Table {
    /// `new Table()`.
    pub fn node() -> Node {
        Node::new(Self)
    }
}

impl NodeValue for Table {
    fn class_chain(&self) -> &'static [&'static str] {
        &[TABLE, ABSTRACT_BLOCK]
    }
}

/// `TableSection`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableSection {
    r#type: String,
}

impl Default for TableSection {
    fn default() -> Self {
        Self::new(TYPE_BODY)
    }
}

impl TableSection {
    /// `new TableSection($type)`.
    pub fn new(r#type: &str) -> Self {
        Self {
            r#type: r#type.to_owned(),
        }
    }

    /// `new TableSection($type)` as a node.
    pub fn node(r#type: &str) -> Node {
        Node::new(Self::new(r#type))
    }

    /// `getType()`.
    pub fn get_type(&self) -> &str {
        &self.r#type
    }

    /// `isHead()`.
    pub fn is_head(&self) -> bool {
        self.r#type == TYPE_HEAD
    }

    /// `isBody()`.
    pub fn is_body(&self) -> bool {
        self.r#type == TYPE_BODY
    }
}

impl NodeValue for TableSection {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("type", Value::from(self.r#type.as_str()))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[TABLE_SECTION, ABSTRACT_BLOCK]
    }
}

/// `TableRow`.
#[derive(Debug, Clone, Copy, Default)]
pub struct TableRow;

impl TableRow {
    /// `new TableRow()`.
    pub fn node() -> Node {
        Node::new(Self)
    }
}

impl NodeValue for TableRow {
    fn class_chain(&self) -> &'static [&'static str] {
        &[TABLE_ROW, ABSTRACT_BLOCK]
    }
}

/// `TableCell`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TableCell {
    r#type: String,
    align: Option<String>,
}

impl Default for TableCell {
    fn default() -> Self {
        Self::new(TYPE_DATA, None)
    }
}

impl TableCell {
    /// `new TableCell($type, $align)`.
    pub fn new(r#type: &str, align: Option<&str>) -> Self {
        Self {
            r#type: r#type.to_owned(),
            align: align.map(str::to_owned),
        }
    }

    /// `new TableCell($type, $align)` as a node.
    pub fn node(r#type: &str, align: Option<&str>) -> Node {
        Node::new(Self::new(r#type, align))
    }

    /// `getType()`.
    pub fn get_type(&self) -> &str {
        &self.r#type
    }

    /// `setType($type)`.
    pub fn set_type(&mut self, r#type: &str) {
        r#type.clone_into(&mut self.r#type);
    }

    /// `getAlign()`.
    pub fn get_align(&self) -> Option<&str> {
        self.align.as_deref()
    }

    /// `setAlign($align)`.
    pub fn set_align(&mut self, align: Option<&str>) {
        self.align = align.map(str::to_owned);
    }
}

impl NodeValue for TableCell {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        let mut properties = vec![("type", Value::from(self.r#type.as_str()))];
        if let Some(align) = &self.align {
            properties.push(("align", Value::from(align.as_str())));
        }
        properties
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[TABLE_CELL, ABSTRACT_BLOCK]
    }
}
