//! The footnote nodes.
//!
//! Upstream: league/commonmark src/Extension/Footnote/Node/Footnote.php src/Extension/Footnote/Node/FootnoteBackref.php src/Extension/Footnote/Node/FootnoteContainer.php src/Extension/Footnote/Node/FootnoteRef.php

use php2rs_compatibility_tools::value::{PhpArray, Value};

use crate::dot_access_data::Mode;
use crate::node::{ABSTRACT_BLOCK, ABSTRACT_INLINE, Node, NodeValue};
use crate::reference::Reference;

/// `League\CommonMark\Extension\Footnote\Node\Footnote`.
pub const FOOTNOTE: &str = "League\\CommonMark\\Extension\\Footnote\\Node\\Footnote";
/// `League\CommonMark\Extension\Footnote\Node\FootnoteBackref`.
pub const FOOTNOTE_BACKREF: &str = "League\\CommonMark\\Extension\\Footnote\\Node\\FootnoteBackref";
/// `League\CommonMark\Extension\Footnote\Node\FootnoteContainer`.
pub const FOOTNOTE_CONTAINER: &str =
    "League\\CommonMark\\Extension\\Footnote\\Node\\FootnoteContainer";
/// `League\CommonMark\Extension\Footnote\Node\FootnoteRef`.
pub const FOOTNOTE_REF: &str = "League\\CommonMark\\Extension\\Footnote\\Node\\FootnoteRef";
/// `League\CommonMark\Reference\ReferenceableInterface`.
pub const REFERENCEABLE_INTERFACE: &str = "League\\CommonMark\\Reference\\ReferenceableInterface";

/// `Footnote`: a footnote definition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Footnote {
    reference: Reference,
}

impl Footnote {
    /// `new Footnote($reference)`.
    pub const fn new(reference: Reference) -> Self {
        Self { reference }
    }

    /// `new Footnote($reference)` as a node.
    pub fn node(reference: Reference) -> Node {
        Node::new(Self::new(reference))
    }

    /// `getReference()`.
    pub const fn get_reference(&self) -> &Reference {
        &self.reference
    }
}

impl NodeValue for Footnote {
    fn class_chain(&self) -> &'static [&'static str] {
        &[FOOTNOTE, ABSTRACT_BLOCK]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[REFERENCEABLE_INTERFACE]
    }

    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("reference", Value::new_object(self.reference.clone()))]
    }
}

/// `FootnoteBackref`: the link from the footnote on the bottom of the
/// document back to the reference.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FootnoteBackref {
    reference: Reference,
}

impl FootnoteBackref {
    /// `new FootnoteBackref($reference)`.
    pub const fn new(reference: Reference) -> Self {
        Self { reference }
    }

    /// `new FootnoteBackref($reference)` as a node.
    pub fn node(reference: Reference) -> Node {
        Node::new(Self::new(reference))
    }

    /// `getReference()`.
    pub const fn get_reference(&self) -> &Reference {
        &self.reference
    }
}

impl NodeValue for FootnoteBackref {
    fn class_chain(&self) -> &'static [&'static str] {
        &[FOOTNOTE_BACKREF, ABSTRACT_INLINE]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[REFERENCEABLE_INTERFACE]
    }

    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("reference", Value::new_object(self.reference.clone()))]
    }
}

/// `FootnoteContainer`: the block that holds the footnotes.
#[derive(Debug, Clone, Copy, Default)]
pub struct FootnoteContainer;

impl FootnoteContainer {
    /// `new FootnoteContainer()`.
    pub fn node() -> Node {
        Node::new(Self)
    }
}

impl NodeValue for FootnoteContainer {
    fn class_chain(&self) -> &'static [&'static str] {
        &[FOOTNOTE_CONTAINER, ABSTRACT_BLOCK]
    }
}

/// `FootnoteRef`: a reference to a footnote; an anonymous (inline)
/// footnote also has its content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FootnoteRef {
    reference: Reference,
    content: Option<String>,
}

impl FootnoteRef {
    /// `new FootnoteRef($reference, $content)`.
    pub const fn new(reference: Reference, content: Option<String>) -> Self {
        Self { reference, content }
    }

    /// `new FootnoteRef($reference, $content)` as a node.
    pub fn node(reference: Reference, content: Option<String>) -> Node {
        Node::new(Self::new(reference, content))
    }

    /// `new FootnoteRef($reference, $content, $data)` as a node: the data
    /// is imported when there is any.
    pub fn node_with_data(reference: Reference, content: Option<String>, data: &PhpArray) -> Node {
        let node = Self::node(reference, content);
        if !data.is_empty() {
            node.data_mut().import(data, Mode::Replace);
        }
        node
    }

    /// `getReference()`.
    pub const fn get_reference(&self) -> &Reference {
        &self.reference
    }

    /// `setReference($reference)`.
    pub fn set_reference(&mut self, reference: Reference) {
        self.reference = reference;
    }

    /// `getContent()`.
    pub fn get_content(&self) -> Option<&str> {
        self.content.as_deref()
    }
}

impl NodeValue for FootnoteRef {
    fn class_chain(&self) -> &'static [&'static str] {
        &[FOOTNOTE_REF, ABSTRACT_INLINE]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[REFERENCEABLE_INTERFACE]
    }

    fn properties(&self) -> Vec<(&'static str, Value)> {
        let mut properties = vec![("reference", Value::new_object(self.reference.clone()))];
        if let Some(content) = &self.content {
            properties.push(("content", Value::from(content.as_str())));
        }
        properties
    }
}
