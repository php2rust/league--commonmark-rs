//! Upstream: league/commonmark tests/unit/Renderer/Block/ParagraphRendererTest.php

use commonmark::node::Node;
use commonmark::node::block::Paragraph;
use commonmark::renderer::NodeRendererInterface;
use commonmark::renderer::block::ParagraphRenderer;
use php_value::Value;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, attributes, element, other_block,
};

#[test]
fn testRender() {
    let block = Node::new(Paragraph::default());
    block
        .data_mut()
        .set("attributes/id", Value::from("foo"))
        .unwrap();
    let result =
        element(ParagraphRenderer.render(&block, &FakeChildNodeRenderer::pretend_children_exist()));

    assert_eq!(result.get_tag_name(), "p");
    assert!(result.get_contents_as_string().contains("::children::"));
    assert_eq!(attributes(&result), [("id", "foo")]);
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        ParagraphRenderer.render(&other_block(true), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
