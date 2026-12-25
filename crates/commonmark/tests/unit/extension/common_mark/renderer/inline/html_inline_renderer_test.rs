//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Inline/HtmlInlineRendererTest.php

use php2rs_league_commonmark::environment::Aware;
use php2rs_league_commonmark::extension::common_mark::node::inline::HtmlInline;
use php2rs_league_commonmark::extension::common_mark::renderer::inline::HtmlInlineRenderer;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, create_configuration, other_inline, string,
};

/// `setUp()` (`html_input` allow), then the configuration `values`.
fn renderer(values: &str) -> HtmlInlineRenderer {
    let renderer = HtmlInlineRenderer::default();
    renderer
        .set_configuration(&create_configuration(r#"{"html_input": "allow"}"#))
        .unwrap();
    renderer
        .set_configuration(&create_configuration(values))
        .unwrap();
    renderer
}

#[test]
fn testRender() {
    let result = string(renderer(r#"{"html_input": "allow"}"#).render(
        &HtmlInline::node("<h1>Test</h1>"),
        &FakeChildNodeRenderer::default(),
    ));
    assert!(result.contains("<h1>Test</h1>"), "{result}");
}

#[test]
fn testRenderAllowHtml() {
    let result = string(renderer(r#"{"html_input": "allow"}"#).render(
        &HtmlInline::node("<h1>Test</h1>"),
        &FakeChildNodeRenderer::default(),
    ));
    assert!(result.contains("<h1>Test</h1>"), "{result}");
}

#[test]
fn testRenderEscapeHtml() {
    let result = string(renderer(r#"{"html_input": "escape"}"#).render(
        &HtmlInline::node("<h1 class=\"test\">Test</h1>"),
        &FakeChildNodeRenderer::default(),
    ));
    assert!(
        result.contains("&lt;h1 class=\"test\"&gt;Test&lt;/h1&gt;"),
        "{result}"
    );
}

#[test]
fn testRenderStripHtml() {
    let result = string(renderer(r#"{"html_input": "strip"}"#).render(
        &HtmlInline::node("<h1>Test</h1>"),
        &FakeChildNodeRenderer::default(),
    ));
    assert_eq!(result, "");
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        renderer(r#"{"html_input": "allow"}"#)
            .render(&other_inline(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
