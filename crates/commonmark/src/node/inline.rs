//! The core inline nodes: text and line breaks.
//!
//! Upstream: league/commonmark src/Node/Inline/AbstractStringContainer.php src/Node/Inline/Text.php src/Node/Inline/Newline.php

use php2rs_compatibility_tools::value::Value;

use super::{ABSTRACT_INLINE, Node, NodeValue, STRING_CONTAINER_INTERFACE};

/// `League\CommonMark\Node\Inline\AbstractStringContainer`.
pub const ABSTRACT_STRING_CONTAINER: &str =
    "League\\CommonMark\\Node\\Inline\\AbstractStringContainer";
/// `League\CommonMark\Node\Inline\Text`.
pub const TEXT: &str = "League\\CommonMark\\Node\\Inline\\Text";
/// `League\CommonMark\Node\Inline\Newline`.
pub const NEWLINE: &str = "League\\CommonMark\\Node\\Inline\\Newline";

/// `Text`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Text {
    /// `$literal`.
    pub literal: String,
}

impl Text {
    /// `new Text($contents)`.
    pub fn node(contents: impl Into<String>) -> Node {
        Node::new(Self {
            literal: contents.into(),
        })
    }

    /// `new Text($contents, ['delim' => true])`: the text of a delimiter
    /// run or bracket.
    pub fn node_with_delim(contents: impl Into<String>) -> Node {
        let node = Self::node(contents);
        // Setting a top-level key cannot fail.
        let _ = node.data_mut().set("delim", Value::Bool(true));
        node
    }

    /// `append($literal)`.
    pub fn append(&mut self, literal: &str) {
        self.literal.push_str(literal);
    }
}

impl NodeValue for Text {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("literal", Value::from(self.literal.as_str()))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[TEXT, ABSTRACT_STRING_CONTAINER, ABSTRACT_INLINE]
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

/// `Newline::HARDBREAK`.
pub const HARDBREAK: i64 = 0;
/// `Newline::SOFTBREAK`.
pub const SOFTBREAK: i64 = 1;

/// `Newline`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Newline {
    r#type: i64,
}

impl Newline {
    /// `new Newline($breakType)`.
    pub fn node(break_type: i64) -> Node {
        Node::new(Self { r#type: break_type })
    }

    /// `getType()`.
    pub const fn get_type(self) -> i64 {
        self.r#type
    }
}

impl NodeValue for Newline {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("type", Value::from(self.get_type()))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[NEWLINE, ABSTRACT_INLINE]
    }
}
