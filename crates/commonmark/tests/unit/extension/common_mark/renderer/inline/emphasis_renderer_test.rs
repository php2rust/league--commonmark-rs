//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Inline/EmphasisRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::extension::common_mark::node::inline::Emphasis;
use php2rs_league_commonmark::extension::common_mark::renderer::inline::EmphasisRenderer;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, attributes, element, other_inline,
};

#[test]
fn testRender() {
    let inline = Emphasis::node(Some("*"));
    inline
        .data_mut()
        .set("attributes/id", Value::from("foo"))
        .unwrap();
    let result =
        element(EmphasisRenderer.render(&inline, &FakeChildNodeRenderer::pretend_children_exist()));

    assert_eq!(result.get_tag_name(), "em");
    assert!(result.get_contents_as_string().contains("::children::"));
    assert_eq!(attributes(&result), [("id", "foo")]);
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        EmphasisRenderer.render(&other_inline(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
