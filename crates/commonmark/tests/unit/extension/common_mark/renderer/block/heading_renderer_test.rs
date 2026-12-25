//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Block/HeadingRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::extension::common_mark::node::block::Heading;
use php2rs_league_commonmark::extension::common_mark::renderer::block::HeadingRenderer;
use php2rs_league_commonmark::renderer::NodeRendererInterface;
use rstest::rstest;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, attributes, element, other_block,
};

#[rstest]
#[case(1, "h1")]
#[case(2, "h2")]
#[case(3, "h3")]
#[case(4, "h4")]
#[case(5, "h5")]
#[case(6, "h6")]
fn testRender(#[case] level: i64, #[case] expected_tag: &str) {
    let block = Heading::node(level);
    block
        .data_mut()
        .set("attributes/id", Value::from("foo"))
        .unwrap();
    let result =
        element(HeadingRenderer.render(&block, &FakeChildNodeRenderer::pretend_children_exist()));

    assert_eq!(result.get_tag_name(), expected_tag);
    assert!(result.get_contents_as_string().contains("::children::"));
    assert_eq!(attributes(&result), [("id", "foo")]);
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        HeadingRenderer.render(&other_block(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
