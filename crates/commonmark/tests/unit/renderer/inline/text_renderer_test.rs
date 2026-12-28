//! Upstream: league/commonmark tests/unit/Renderer/Inline/TextRendererTest.php

use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::renderer::NodeRendererInterface;
use php2rs_league_commonmark::renderer::inline::TextRenderer;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, other_inline, string,
};

#[test]
fn testRender() {
    let inline = Text::node("foo bar");
    let result = string(TextRenderer.render(&inline, &FakeChildNodeRenderer::default()));
    assert!(result.contains("foo bar"), "{result}");
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        TextRenderer.render(&other_inline(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
