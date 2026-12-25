//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Block/ThematicBreakRendererTest.php

use php2rs_league_commonmark::extension::common_mark::node::block::ThematicBreak;
use php2rs_league_commonmark::extension::common_mark::renderer::block::ThematicBreakRenderer;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, element, other_block,
};

#[test]
fn testRender() {
    let block = ThematicBreak::node();
    let result = element(ThematicBreakRenderer.render(&block, &FakeChildNodeRenderer::default()));
    assert_eq!(result.get_tag_name(), "hr");
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        ThematicBreakRenderer.render(&other_block(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
