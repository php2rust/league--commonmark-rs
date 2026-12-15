//! The `SmartPunct` extension: only its `Quote` node is ported (the
//! fallback XML renderer test uses it; the extension is out of scope).
//!
//! Upstream: league/commonmark src/Extension/SmartPunct/Quote.php

use php_value::Value;

use crate::node::inline::ABSTRACT_STRING_CONTAINER;
use crate::node::{ABSTRACT_INLINE, Node, NodeValue, STRING_CONTAINER_INTERFACE};

/// `League\CommonMark\Extension\SmartPunct\Quote`.
pub const QUOTE: &str = "League\\CommonMark\\Extension\\SmartPunct\\Quote";

/// `Quote::DOUBLE_QUOTE`.
pub const DOUBLE_QUOTE: &str = "\"";
/// `Quote::DOUBLE_QUOTE_OPENER`.
pub const DOUBLE_QUOTE_OPENER: &str = "\u{201c}";
/// `Quote::DOUBLE_QUOTE_CLOSER`.
pub const DOUBLE_QUOTE_CLOSER: &str = "\u{201d}";
/// `Quote::SINGLE_QUOTE`.
pub const SINGLE_QUOTE: &str = "'";
/// `Quote::SINGLE_QUOTE_OPENER`.
pub const SINGLE_QUOTE_OPENER: &str = "\u{2018}";
/// `Quote::SINGLE_QUOTE_CLOSER`.
pub const SINGLE_QUOTE_CLOSER: &str = "\u{2019}";

/// `Quote`: an `AbstractStringContainer`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Quote {
    /// `$literal`.
    pub literal: String,
}

impl Quote {
    /// `new Quote($contents)`.
    pub fn node(contents: impl Into<String>) -> Node {
        Node::new(Self {
            literal: contents.into(),
        })
    }
}

impl NodeValue for Quote {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("literal", Value::from(self.literal.as_str()))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[QUOTE, ABSTRACT_STRING_CONTAINER, ABSTRACT_INLINE]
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
