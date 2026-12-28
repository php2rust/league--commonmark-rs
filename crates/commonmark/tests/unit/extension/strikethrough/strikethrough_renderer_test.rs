//! Upstream: league/commonmark tests/unit/Extension/Strikethrough/StrikethroughRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::extension::strikethrough::{Strikethrough, StrikethroughRenderer};
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{FakeChildNodeRenderer, attributes, element};

#[test]
fn testRender() {
    let inline = Strikethrough::node(Some("~~"));
    inline
        .data_mut()
        .set("attributes/id", Value::from("some\"&amp;id"))
        .unwrap();
    let fake_renderer = FakeChildNodeRenderer::pretend_children_exist();

    let result = element(StrikethroughRenderer.render(&inline, &fake_renderer));

    assert_eq!(result.get_tag_name(), "del");
    assert!(result.get_contents_as_string().contains("::children::"));
    assert_eq!(attributes(&result), [("id", "some\"&amp;id")]);
}

#[test]
fn testRenderWithInvalidNodeType() {
    let inline = Text::node("ruh roh");
    let fake_renderer = FakeChildNodeRenderer::default();

    assert_error(
        StrikethroughRenderer.render(&inline, &fake_renderer),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
