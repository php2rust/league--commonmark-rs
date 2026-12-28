//! `HighlightExtension`: `==text==` becomes `<mark>text</mark>`.
//!
//! Upstream: league/commonmark src/Extension/Highlight/HighlightExtension.php src/Extension/Highlight/Mark.php src/Extension/Highlight/MarkDelimiterProcessor.php src/Extension/Highlight/MarkRenderer.php

#![expect(
    clippy::disallowed_types,
    reason = "the processor and the renderer are shared like PHP objects by the environment"
)]

use std::rc::Rc;

use php2rs_compatibility_tools::value::Value;

use crate::delimiter::Delimiter;
use crate::delimiter::processor::DelimiterProcessorInterface;
use crate::environment::{Aware, Environment, ExtensionInterface};
use crate::exception::Result;
use crate::extension::common_mark::node::inline::{DELIMITED_INTERFACE, Delimited};
use crate::node::{ABSTRACT_INLINE, Node, NodeValue};
use crate::renderer::{
    ChildNodeRendererInterface, NodeRendererInterface, XmlNodeRendererInterface, xml_tag,
};
use crate::util::html_element::{Closing, Html, HtmlElement, attributes_from_array};

/// `League\CommonMark\Extension\Mark\Mark`.
pub const MARK: &str = "League\\CommonMark\\Extension\\Highlight\\Mark";

/// `HighlightExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct HighlightExtension;

impl ExtensionInterface for HighlightExtension {
    fn register(&self, environment: &Environment) -> Result<()> {
        environment.add_delimiter_processor(Rc::new(MarkDelimiterProcessor))?;
        environment.add_renderer(MARK, Rc::new(MarkRenderer), 0)?;
        Ok(())
    }
}

/// `Mark`: highlighted text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    delimiter: String,
}

impl Default for Mark {
    fn default() -> Self {
        Self::new("==")
    }
}

impl Mark {
    /// `new Mark($delimiter)`.
    pub fn new(delimiter: &str) -> Self {
        Self {
            delimiter: delimiter.to_owned(),
        }
    }

    /// `new Mark($delimiter)` as a node (the default is `==`).
    pub fn node(delimiter: Option<&str>) -> Node {
        Node::new(delimiter.map_or_else(Self::default, Self::new))
    }
}

impl Delimited for Mark {
    fn get_opening_delimiter(&self) -> &str {
        &self.delimiter
    }

    fn get_closing_delimiter(&self) -> &str {
        &self.delimiter
    }
}

impl NodeValue for Mark {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("delimiter", Value::from(self.delimiter.as_str()))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[MARK, ABSTRACT_INLINE]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[DELIMITED_INTERFACE]
    }
}

/// `MarkDelimiterProcessor`.
#[derive(Debug, Default, Clone, Copy)]
pub struct MarkDelimiterProcessor;

impl Aware for MarkDelimiterProcessor {}

impl DelimiterProcessorInterface for MarkDelimiterProcessor {
    fn get_opening_character(&self) -> String {
        "=".to_owned()
    }

    fn get_closing_character(&self) -> String {
        "=".to_owned()
    }

    fn get_min_length(&self) -> i64 {
        2
    }

    fn get_delimiter_use(&self, opener: &Delimiter, closer: &Delimiter) -> Result<i64> {
        if opener.get_length() > 2 && closer.get_length() > 2 {
            return Ok(0);
        }

        if opener.get_length() != closer.get_length() {
            return Ok(0);
        }

        // $opener and $closer are the same length so we just return one of them
        Ok(opener.get_length())
    }

    fn process(&self, opener: &Node, closer: &Node, delimiter_use: i64) -> Result<()> {
        let count = usize::try_from(delimiter_use).unwrap_or(0);
        let mark = Mark::node(Some(&"=".repeat(count)));

        let mut tmp = opener.next();
        while let Some(current) = tmp.filter(|n| !n.ptr_eq(closer)) {
            let next = current.next();
            mark.append_child(&current)?;
            tmp = next;
        }

        opener.insert_after(&mark)
    }

    fn get_cache_key(&self, closer: &Delimiter) -> Option<String> {
        // getDelimiterUse() returns 0 for every possible opener once the closer exceeds 2
        // characters, so all longer closers behave identically and can share a bucket.
        // Clamping keeps the key space bounded, which is what makes the delimiter stack's
        // lower-bound cache amortize.
        Some(format!("={}", closer.get_length().min(3)))
    }
}

/// `MarkRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct MarkRenderer;

impl Aware for MarkRenderer {}

impl NodeRendererInterface for MarkRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(MARK, node)?;

        Ok(Some(
            HtmlElement::new(
                "mark",
                attributes_from_array(&node.attributes()),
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

xml_tag!(MarkRenderer, "mark");
