//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Inline/StrongRendererTest.php

use commonmark::extension::common_mark::node::inline::Strong;
use commonmark::extension::common_mark::renderer::inline::StrongRenderer;
use commonmark::renderer::NodeRendererInterface;
use php_value::Value;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, attributes, element, other_inline,
};

#[test]
fn testRender() {
    let inline = Strong::node(Some("**"));
    inline
        .data_mut()
        .set("attributes/id", Value::from("foo"))
        .unwrap();
    let result =
        element(StrongRenderer.render(&inline, &FakeChildNodeRenderer::pretend_children_exist()));

    assert_eq!(result.get_tag_name(), "strong");
    assert!(result.get_contents_as_string().contains("::children::"));
    assert_eq!(attributes(&result), [("id", "foo")]);
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        StrongRenderer.render(&other_inline(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
