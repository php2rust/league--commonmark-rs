//! The CommonMark block nodes.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Node/Block/BlockQuote.php src/Extension/CommonMark/Node/Block/FencedCode.php src/Extension/CommonMark/Node/Block/Heading.php src/Extension/CommonMark/Node/Block/IndentedCode.php src/Extension/CommonMark/Node/Block/ListBlock.php src/Extension/CommonMark/Node/Block/ListData.php src/Extension/CommonMark/Node/Block/ListItem.php src/Extension/CommonMark/Node/Block/ThematicBreak.php

pub mod html_block;

use php2rs_compatibility_tools::value::Value;

pub use self::html_block::HtmlBlock;
use crate::node::{
    ABSTRACT_BLOCK, Node, NodeValue, STRING_CONTAINER_INTERFACE, TIGHT_BLOCK_INTERFACE,
};
use crate::util::preg;

/// `League\CommonMark\Extension\CommonMark\Node\Block\BlockQuote`.
pub const BLOCK_QUOTE: &str = "League\\CommonMark\\Extension\\CommonMark\\Node\\Block\\BlockQuote";
/// `League\CommonMark\Extension\CommonMark\Node\Block\FencedCode`.
pub const FENCED_CODE: &str = "League\\CommonMark\\Extension\\CommonMark\\Node\\Block\\FencedCode";
/// `League\CommonMark\Extension\CommonMark\Node\Block\Heading`.
pub const HEADING: &str = "League\\CommonMark\\Extension\\CommonMark\\Node\\Block\\Heading";
/// `League\CommonMark\Extension\CommonMark\Node\Block\IndentedCode`.
pub const INDENTED_CODE: &str =
    "League\\CommonMark\\Extension\\CommonMark\\Node\\Block\\IndentedCode";
/// `League\CommonMark\Extension\CommonMark\Node\Block\ListBlock`.
pub const LIST_BLOCK: &str = "League\\CommonMark\\Extension\\CommonMark\\Node\\Block\\ListBlock";
/// `League\CommonMark\Extension\CommonMark\Node\Block\ListItem`.
pub const LIST_ITEM: &str = "League\\CommonMark\\Extension\\CommonMark\\Node\\Block\\ListItem";
/// `League\CommonMark\Extension\CommonMark\Node\Block\ThematicBreak`.
pub const THEMATIC_BREAK: &str =
    "League\\CommonMark\\Extension\\CommonMark\\Node\\Block\\ThematicBreak";

/// `BlockQuote`.
#[derive(Debug, Clone, Copy, Default)]
pub struct BlockQuote;

impl BlockQuote {
    /// `new BlockQuote()`.
    pub fn node() -> Node {
        Node::new(Self)
    }
}

impl NodeValue for BlockQuote {
    fn class_chain(&self) -> &'static [&'static str] {
        &[BLOCK_QUOTE, ABSTRACT_BLOCK]
    }
}

/// `FencedCode`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FencedCode {
    /// `$info`.
    pub info: Option<String>,
    /// `$literal`.
    pub literal: String,
    /// `$length`.
    pub length: i64,
    /// `$char`.
    pub char: String,
    /// `$offset`.
    pub offset: i64,
}

impl FencedCode {
    /// `new FencedCode($length, $char, $offset)`.
    pub fn new(length: i64, char: impl Into<String>, offset: i64) -> Self {
        Self {
            info: None,
            literal: String::new(),
            length,
            char: char.into(),
            offset,
        }
    }

    /// `getInfoWords()`: the info string split on white space.
    pub fn get_info_words(&self) -> Vec<String> {
        preg::split_whitespace(self.info.as_deref().unwrap_or(""))
    }
}

impl NodeValue for FencedCode {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        let mut properties = Vec::new();
        if let Some(info) = &self.info {
            properties.push(("info", Value::from(info.as_str())));
        }
        properties.extend([
            ("literal", Value::from(self.literal.as_str())),
            ("length", Value::from(self.length)),
            ("char", Value::from(self.char.as_str())),
            ("offset", Value::from(self.offset)),
        ]);
        properties
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[FENCED_CODE, ABSTRACT_BLOCK]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[STRING_CONTAINER_INTERFACE]
    }

    fn literal(&self) -> Option<&str> {
        Some(&self.literal)
    }

    fn set_literal(&mut self, literal: String) {
        self.literal = literal;
    }
}

/// `Heading`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Heading {
    /// `$level`.
    pub level: i64,
}

impl Heading {
    /// `new Heading($level)`.
    pub fn node(level: i64) -> Node {
        Node::new(Self { level })
    }
}

impl NodeValue for Heading {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("level", Value::from(self.level))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[HEADING, ABSTRACT_BLOCK]
    }
}

/// `IndentedCode`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndentedCode {
    /// `$literal`.
    pub literal: String,
}

impl NodeValue for IndentedCode {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("literal", Value::from(self.literal.as_str()))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[INDENTED_CODE, ABSTRACT_BLOCK]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[STRING_CONTAINER_INTERFACE]
    }

    fn literal(&self) -> Option<&str> {
        Some(&self.literal)
    }

    fn set_literal(&mut self, literal: String) {
        self.literal = literal;
    }
}

/// `ListBlock::TYPE_BULLET`.
pub const TYPE_BULLET: &str = "bullet";
/// `ListBlock::TYPE_ORDERED`.
pub const TYPE_ORDERED: &str = "ordered";
/// `ListBlock::DELIM_PERIOD`.
pub const DELIM_PERIOD: &str = "period";
/// `ListBlock::DELIM_PAREN`.
pub const DELIM_PAREN: &str = "paren";

/// `ListData`: what the list marker says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListData {
    /// `$start`.
    pub start: Option<i64>,
    /// `$padding`.
    pub padding: i64,
    /// `$type` ([`TYPE_BULLET`] or [`TYPE_ORDERED`]).
    pub r#type: String,
    /// `$delimiter`.
    pub delimiter: Option<String>,
    /// `$bulletChar`.
    pub bullet_char: Option<String>,
    /// `$markerOffset`.
    pub marker_offset: i64,
}

impl ListData {
    /// `equals($data)`: the same type, delimiter and bullet.
    pub fn equals(&self, data: &Self) -> bool {
        self.r#type == data.r#type
            && self.delimiter == data.delimiter
            && self.bullet_char == data.bullet_char
    }
}

/// The class chain of a `ListBlock`.
pub const LIST_BLOCK_CLASS_CHAIN: &[&str] = &[LIST_BLOCK, ABSTRACT_BLOCK];

/// `ListBlock`, or a subclass of it (the `TableOfContents` extension's
/// `TableOfContents`), named by its class chain: a subclass node is a
/// `ListBlock` value, as it is `instanceof ListBlock` in PHP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListBlock {
    /// `$tight`.
    pub tight: bool,
    /// `$listData`.
    pub list_data: ListData,
    /// The class and its parents ([`LIST_BLOCK_CLASS_CHAIN`] for a
    /// `ListBlock`).
    pub class_chain: &'static [&'static str],
}

impl ListBlock {
    /// `new ListBlock($listData)`.
    pub fn node(list_data: ListData) -> Node {
        Self::subclass_node(list_data, LIST_BLOCK_CLASS_CHAIN)
    }

    /// `new <subclass>($listData)`: a node of a subclass of `ListBlock`
    /// whose class and parents are `class_chain`.
    pub fn subclass_node(list_data: ListData, class_chain: &'static [&'static str]) -> Node {
        Node::new(Self {
            tight: false,
            list_data,
            class_chain,
        })
    }
}

impl NodeValue for ListBlock {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("tight", Value::Bool(self.tight))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        self.class_chain
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[TIGHT_BLOCK_INTERFACE]
    }

    fn tight(&self) -> Option<bool> {
        Some(self.tight)
    }

    fn set_tight(&mut self, tight: bool) {
        self.tight = tight;
    }
}

/// `ListItem`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListItem {
    /// `$listData`.
    pub list_data: ListData,
}

impl ListItem {
    /// `new ListItem($listData)`.
    pub fn node(list_data: ListData) -> Node {
        Node::new(Self { list_data })
    }
}

impl NodeValue for ListItem {
    fn class_chain(&self) -> &'static [&'static str] {
        &[LIST_ITEM, ABSTRACT_BLOCK]
    }
}

/// `ThematicBreak`.
#[derive(Debug, Clone, Copy, Default)]
pub struct ThematicBreak;

impl ThematicBreak {
    /// `new ThematicBreak()`.
    pub fn node() -> Node {
        Node::new(Self)
    }
}

impl NodeValue for ThematicBreak {
    fn class_chain(&self) -> &'static [&'static str] {
        &[THEMATIC_BREAK, ABSTRACT_BLOCK]
    }
}
