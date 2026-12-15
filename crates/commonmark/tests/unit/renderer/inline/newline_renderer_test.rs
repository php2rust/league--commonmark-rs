//! Upstream: league/commonmark tests/unit/Renderer/Inline/NewlineRendererTest.php

use commonmark::environment::Aware;
use commonmark::node::inline::{HARDBREAK, Newline, SOFTBREAK};
use commonmark::renderer::NodeRendererInterface;
use commonmark::renderer::inline::NewlineRenderer;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, create_configuration, other_inline, string,
};

#[test]
fn testRenderHardbreak() {
    let renderer = NewlineRenderer::default();
    let inline = Newline::node(HARDBREAK);
    let result = string(renderer.render(&inline, &FakeChildNodeRenderer::default()));
    assert!(result.contains("<br />"), "{result}");
}

#[test]
fn testRenderSoftbreak() {
    let renderer = NewlineRenderer::default();
    let inline = Newline::node(SOFTBREAK);
    renderer
        .set_configuration(&create_configuration(
            r#"{"renderer": {"soft_break": "::softbreakChar::"}}"#,
        ))
        .unwrap();
    let result = string(renderer.render(&inline, &FakeChildNodeRenderer::default()));
    assert!(result.contains("::softbreakChar::"), "{result}");
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        NewlineRenderer::default().render(&other_inline(true), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
