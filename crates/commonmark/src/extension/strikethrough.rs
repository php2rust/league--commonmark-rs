//! `StrikethroughExtension`: `~~text~~` becomes `<del>text</del>`.
//!
//! Upstream: league/commonmark src/Extension/Strikethrough/StrikethroughExtension.php src/Extension/Strikethrough/Strikethrough.php src/Extension/Strikethrough/StrikethroughDelimiterProcessor.php src/Extension/Strikethrough/StrikethroughRenderer.php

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

/// `League\CommonMark\Extension\Strikethrough\Strikethrough`.
pub const STRIKETHROUGH: &str = "League\\CommonMark\\Extension\\Strikethrough\\Strikethrough";

/// `StrikethroughExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct StrikethroughExtension;

impl ExtensionInterface for StrikethroughExtension {
    fn register(&self, environment: &Environment) -> Result<()> {
        environment.add_delimiter_processor(Rc::new(StrikethroughDelimiterProcessor))?;
        environment.add_renderer(STRIKETHROUGH, Rc::new(StrikethroughRenderer), 0)?;
        Ok(())
    }
}

/// `Strikethrough`: struck-through text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Strikethrough {
    delimiter: String,
}

impl Default for Strikethrough {
    fn default() -> Self {
        Self::new("~~")
    }
}

impl Strikethrough {
    /// `new Strikethrough($delimiter)`.
    pub fn new(delimiter: &str) -> Self {
        Self {
            delimiter: delimiter.to_owned(),
        }
    }

    /// `new Strikethrough($delimiter)` as a node (the default is `~~`).
    pub fn node(delimiter: Option<&str>) -> Node {
        Node::new(delimiter.map_or_else(Self::default, Self::new))
    }
}

impl Delimited for Strikethrough {
    fn get_opening_delimiter(&self) -> &str {
        &self.delimiter
    }

    fn get_closing_delimiter(&self) -> &str {
        &self.delimiter
    }
}

impl NodeValue for Strikethrough {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("delimiter", Value::from(self.delimiter.as_str()))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[STRIKETHROUGH, ABSTRACT_INLINE]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[DELIMITED_INTERFACE]
    }
}

/// `StrikethroughDelimiterProcessor`.
#[derive(Debug, Default, Clone, Copy)]
pub struct StrikethroughDelimiterProcessor;

impl Aware for StrikethroughDelimiterProcessor {}

impl DelimiterProcessorInterface for StrikethroughDelimiterProcessor {
    fn get_opening_character(&self) -> String {
        "~".to_owned()
    }

    fn get_closing_character(&self) -> String {
        "~".to_owned()
    }

    fn get_min_length(&self) -> i64 {
        1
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

    fn is_transparent(&self) -> bool {
        true
    }

    fn process(&self, opener: &Node, closer: &Node, delimiter_use: i64) -> Result<()> {
        let count = usize::try_from(delimiter_use).unwrap_or(0);
        let strikethrough = Strikethrough::node(Some(&"~".repeat(count)));

        let mut tmp = opener.next();
        while let Some(current) = tmp.filter(|n| !n.ptr_eq(closer)) {
            let next = current.next();
            strikethrough.append_child(&current)?;
            tmp = next;
        }

        opener.insert_after(&strikethrough)
    }

    fn get_cache_key(&self, closer: &Delimiter) -> Option<String> {
        // getDelimiterUse() returns 0 for every possible opener once the closer exceeds 2
        // characters, so all longer closers behave identically and can share a bucket.
        // Clamping keeps the key space bounded, which is what makes the delimiter stack's
        // lower-bound cache amortize.
        Some(format!("~{}", closer.get_length().min(3)))
    }
}

/// `StrikethroughRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct StrikethroughRenderer;

impl Aware for StrikethroughRenderer {}

impl NodeRendererInterface for StrikethroughRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(STRIKETHROUGH, node)?;

        Ok(Some(
            HtmlElement::new(
                "del",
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

xml_tag!(StrikethroughRenderer, "strikethrough");
