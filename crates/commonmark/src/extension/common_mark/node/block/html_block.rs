//! `HtmlBlock`: a block of raw HTML, and its seven start conditions.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Node/Block/HtmlBlock.php

use php2rs_compatibility_tools::value::Value;

use crate::node::{ABSTRACT_BLOCK, NodeValue, RAW_MARKUP_CONTAINER_INTERFACE};

/// `League\CommonMark\Extension\CommonMark\Node\Block\HtmlBlock`.
pub const HTML_BLOCK: &str = "League\\CommonMark\\Extension\\CommonMark\\Node\\Block\\HtmlBlock";

/// `HtmlBlock::TYPE_1_CODE_CONTAINER`.
pub const TYPE_1_CODE_CONTAINER: i64 = 1;
/// `HtmlBlock::TYPE_2_COMMENT`.
pub const TYPE_2_COMMENT: i64 = 2;
/// `HtmlBlock::TYPE_3`.
pub const TYPE_3: i64 = 3;
/// `HtmlBlock::TYPE_4`.
pub const TYPE_4: i64 = 4;
/// `HtmlBlock::TYPE_5_CDATA`.
pub const TYPE_5_CDATA: i64 = 5;
/// `HtmlBlock::TYPE_6_BLOCK_ELEMENT`.
pub const TYPE_6_BLOCK_ELEMENT: i64 = 6;
/// `HtmlBlock::TYPE_7_MISC_ELEMENT`.
pub const TYPE_7_MISC_ELEMENT: i64 = 7;

/// `HtmlBlock`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HtmlBlock {
    /// `$type`: one of the `TYPE_*` constants.
    pub r#type: i64,
    /// `$literal`.
    pub literal: String,
}

impl HtmlBlock {
    /// `new HtmlBlock($type)`.
    pub const fn new(r#type: i64) -> Self {
        Self {
            r#type,
            literal: String::new(),
        }
    }
}

impl NodeValue for HtmlBlock {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![
            ("type", Value::from(self.r#type)),
            ("literal", Value::from(self.literal.as_str())),
        ]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[HTML_BLOCK, ABSTRACT_BLOCK]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[RAW_MARKUP_CONTAINER_INTERFACE]
    }

    fn literal(&self) -> Option<&str> {
        Some(&self.literal)
    }

    fn set_literal(&mut self, literal: String) {
        self.literal = literal;
    }
}
