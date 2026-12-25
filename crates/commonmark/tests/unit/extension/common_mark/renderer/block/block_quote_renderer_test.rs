//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Block/BlockQuoteRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::extension::common_mark::node::block::BlockQuote;
use php2rs_league_commonmark::extension::common_mark::renderer::block::BlockQuoteRenderer;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, attributes, element, other_block,
};

#[test]
fn testRenderEmptyBlockQuote() {
    let block = BlockQuote::node();
    block
        .data_mut()
        .set("attributes/id", Value::from("id"))
        .unwrap();
    let result = element(BlockQuoteRenderer.render(&block, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "blockquote");
    assert_eq!(result.get_contents_as_string(), "");
    assert_eq!(attributes(&result), [("id", "id")]);
}

#[test]
fn testRenderBlockQuote() {
    let block = BlockQuote::node();
    block
        .data_mut()
        .set("attributes/id", Value::from("id"))
        .unwrap();
    let result = element(
        BlockQuoteRenderer.render(&block, &FakeChildNodeRenderer::pretend_children_exist()),
    );

    assert_eq!(result.get_tag_name(), "blockquote");
    assert!(result.get_contents_as_string().contains("::children::"));
    assert_eq!(attributes(&result), [("id", "id")]);
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        BlockQuoteRenderer.render(&other_block(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
