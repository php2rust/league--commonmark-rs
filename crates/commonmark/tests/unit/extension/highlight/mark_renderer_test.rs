//! Upstream: league/commonmark tests/unit/Extension/Highlight/MarkRendererTest.php

use commonmark::extension::highlight::{Mark, MarkRenderer};
use commonmark::node::inline::Text;
use commonmark::renderer::NodeRendererInterface;
use php_value::Value;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{FakeChildNodeRenderer, attributes, element};

#[test]
fn testRender() {
    let inline = Mark::node(Some("=="));
    inline
        .data_mut()
        .set("attributes/id", Value::from("some\"&amp;id"))
        .unwrap();
    let fake_renderer = FakeChildNodeRenderer::pretend_children_exist();

    let result = element(MarkRenderer.render(&inline, &fake_renderer));

    assert_eq!(result.get_tag_name(), "mark");
    assert!(result.get_contents_as_string().contains("::children::"));
    assert_eq!(attributes(&result), [("id", "some\"&amp;id")]);
}

#[test]
fn testRenderWithInvalidNodeType() {
    let inline = Text::node("ruh roh");
    let fake_renderer = FakeChildNodeRenderer::default();

    assert_error(
        MarkRenderer.render(&inline, &fake_renderer),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
