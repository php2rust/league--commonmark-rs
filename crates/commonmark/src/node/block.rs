//! The core block nodes: the document and paragraphs.
//!
//! Upstream: league/commonmark src/Node/Block/Document.php src/Node/Block/Paragraph.php

use std::fmt;

use php2rs_compatibility_tools::value::Value;

use super::{ABSTRACT_BLOCK, Node, NodeValue};
use crate::parser::Cursor;
use crate::reference::{SharedReferenceMap, shared_reference_map};

/// `League\CommonMark\Node\Block\Document`.
pub const DOCUMENT: &str = "League\\CommonMark\\Node\\Block\\Document";
/// `League\CommonMark\Node\Block\Paragraph`.
pub const PARAGRAPH: &str = "League\\CommonMark\\Node\\Block\\Paragraph";

/// `Document`: the root, with the document's link references.
#[derive(Clone)]
pub struct Document {
    reference_map: SharedReferenceMap,
}

impl fmt::Debug for Document {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Document").finish_non_exhaustive()
    }
}

impl Document {
    /// `new Document($referenceMap)`: a document node, starting at line 1.
    pub fn node(reference_map: Option<SharedReferenceMap>) -> Node {
        let node = Node::new(Self {
            reference_map: reference_map.unwrap_or_else(shared_reference_map),
        });
        node.set_start_line(Some(1));
        node
    }

    /// `getReferenceMap()`.
    pub fn get_reference_map(&self) -> SharedReferenceMap {
        self.reference_map.clone()
    }

    /// `canContain($block)`: a document holds any block.
    #[expect(clippy::unused_self, reason = "an instance method in PHP")]
    pub const fn can_contain(&self, _block: &Node) -> bool {
        true
    }

    /// `isCode()`.
    #[expect(clippy::unused_self, reason = "an instance method in PHP")]
    pub const fn is_code(&self) -> bool {
        false
    }

    /// `matchesNextLine($cursor)`: a document continues on every line.
    #[expect(clippy::unused_self, reason = "an instance method in PHP")]
    pub const fn matches_next_line(&self, _cursor: &Cursor) -> bool {
        true
    }
}

impl NodeValue for Document {
    fn class_chain(&self) -> &'static [&'static str] {
        &[DOCUMENT, ABSTRACT_BLOCK]
    }
}

/// `Paragraph`.
#[derive(Debug, Clone, Default)]
pub struct Paragraph {
    /// `$onlyContainsLinkReferenceDefinitions`.
    pub only_contains_link_reference_definitions: bool,
}

impl NodeValue for Paragraph {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![(
            "onlyContainsLinkReferenceDefinitions",
            Value::Bool(self.only_contains_link_reference_definitions),
        )]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[PARAGRAPH, ABSTRACT_BLOCK]
    }
}
