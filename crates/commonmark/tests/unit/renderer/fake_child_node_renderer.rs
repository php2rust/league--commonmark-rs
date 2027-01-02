//! `FakeChildNodeRenderer`, and what the renderer tests share: their
//! configuration, stubs and result checks.
//!
//! Upstream: league/commonmark tests/unit/Renderer/FakeChildNodeRenderer.php

use std::cell::Cell;
use std::fmt;

use php2rs_league_commonmark::config::{ReadOnlyConfiguration, reader};
use php2rs_league_commonmark::environment::{Aware, Environment, ExtensionInterface};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::{Document, Paragraph};
use php2rs_league_commonmark::node::inline::{Newline, SOFTBREAK, Text};
use php2rs_league_commonmark::renderer::{ChildNodeRendererInterface, NodeRendererInterface};
use php2rs_league_commonmark::util::html_element::{AttributeValue, Html, HtmlElement};

use crate::support::json_array;

/// `FakeChildNodeRenderer`.
#[derive(Debug, Default)]
pub struct FakeChildNodeRenderer {
    always_output_children: bool,
}

impl FakeChildNodeRenderer {
    /// `pretendChildrenExist()`.
    pub const fn pretend_children_exist() -> Self {
        Self {
            always_output_children: true,
        }
    }
}

impl ChildNodeRendererInterface for FakeChildNodeRenderer {
    fn render_nodes(&self, nodes: &[Node]) -> Result<String> {
        if self.always_output_children {
            return Ok("::children::".to_owned());
        }

        // Only return '::children::' if the iterable isn't empty
        Ok(if nodes.is_empty() {
            String::new()
        } else {
            "::children::".to_owned()
        })
    }

    fn get_block_separator(&self) -> Result<String> {
        Ok(String::new())
    }

    fn get_inner_separator(&self) -> Result<String> {
        Ok(String::new())
    }
}

/// A renderer stub: `render()` returns `result` and counts its calls.
#[derive(Debug)]
pub struct StubRenderer {
    result: Option<&'static str>,
    /// The number of `render()` calls.
    pub calls: Cell<usize>,
}

impl StubRenderer {
    /// A stub returning `result`.
    pub const fn new(result: Option<&'static str>) -> Self {
        Self {
            result,
            calls: Cell::new(0),
        }
    }
}

impl Aware for StubRenderer {}

impl NodeRendererInterface for StubRenderer {
    fn render(
        &self,
        _node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        self.calls.set(self.calls.get() + 1);
        Ok(self.result.map(Html::from))
    }
}

/// A renderer stub whose `render()` calls a function
/// (`willReturnCallback()`).
pub struct CallbackRenderer<F>(pub F);

impl<F> fmt::Debug for CallbackRenderer<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CallbackRenderer")
    }
}

impl<F> Aware for CallbackRenderer<F> {}

impl<F> NodeRendererInterface for CallbackRenderer<F>
where
    F: Fn(&Node, &dyn ChildNodeRendererInterface) -> Result<Option<Html>>,
{
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        (self.0)(node, child_renderer)
    }
}

/// `createConfiguration($values)`: the default configuration with the
/// CommonMark schema, merged with `values` (JSON).
pub fn create_configuration(values: &str) -> ReadOnlyConfiguration {
    let mut config = Environment::create_default_configuration();
    CommonMarkCoreExtension.configure_schema(&mut config);
    config.merge(&json_array(values));
    reader(&config.into_shared())
}

/// The rendered element (`$result instanceof HtmlElement`).
pub fn element(result: Result<Option<Html>>) -> HtmlElement {
    match result.unwrap() {
        Some(Html::Element(element)) => *element,
        other => panic!("not an HtmlElement: {other:?}"),
    }
}

/// The rendered string (`assertIsString($result)`).
pub fn string(result: Result<Option<Html>>) -> String {
    match result.unwrap() {
        Some(Html::Text(text)) => text,
        other => panic!("not a string: {other:?}"),
    }
}

/// `getAllAttributes()` as name and string value pairs.
pub fn attributes(element: &HtmlElement) -> Vec<(&str, &str)> {
    element
        .get_all_attributes()
        .iter()
        .map(|(k, v)| match v {
            AttributeValue::Str(s) => (k.as_str(), s.as_str()),
            AttributeValue::Bool(b) => panic!("{k} is {b}"),
        })
        .collect()
}

/// `getAttribute($key)` of a string attribute.
pub fn attribute<'a>(element: &'a HtmlElement, key: &str) -> Option<&'a str> {
    element.get_attribute(key).map(|v| match v {
        AttributeValue::Str(s) => s.as_str(),
        AttributeValue::Bool(b) => panic!("{key} is {b}"),
    })
}

/// The element contents (`getContents(false)` that is an element).
pub fn inner_element(element: &HtmlElement) -> HtmlElement {
    match element.get_contents() {
        Html::Element(inner) => (**inner).clone(),
        other => panic!("not an HtmlElement: {other:?}"),
    }
}

/// Upstream's `createStub(AbstractBlock::class)`: a block of a class the
/// renderer does not take (`Paragraph`, or `Document` for the paragraph
/// renderer).
pub fn other_block(not_paragraph: bool) -> Node {
    if not_paragraph {
        Document::node(None)
    } else {
        Node::new(Paragraph::default())
    }
}

/// Upstream's `createStub(AbstractInline::class)`: an inline of a class
/// the renderer does not take (`Newline`, or `Text` for the newline
/// renderer).
pub fn other_inline(not_newline: bool) -> Node {
    if not_newline {
        Text::node("")
    } else {
        Newline::node(SOFTBREAK)
    }
}
