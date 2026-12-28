//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Block/HtmlBlockRendererTest.php

use php2rs_league_commonmark::environment::Aware;
use php2rs_league_commonmark::extension::common_mark::node::block::html_block::{
    HtmlBlock, TYPE_6_BLOCK_ELEMENT,
};
use php2rs_league_commonmark::extension::common_mark::renderer::block::HtmlBlockRenderer;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, create_configuration, other_block, string,
};

/// `setUp()`, then the configuration `values` (JSON).
fn renderer(values: &str) -> HtmlBlockRenderer {
    let renderer = HtmlBlockRenderer::default();
    renderer
        .set_configuration(&create_configuration("{}"))
        .unwrap();
    renderer
        .set_configuration(&create_configuration(values))
        .unwrap();
    renderer
}

fn block(literal: &str) -> Node {
    let mut block = HtmlBlock::new(TYPE_6_BLOCK_ELEMENT);
    literal.clone_into(&mut block.literal);
    Node::new(block)
}

#[test]
fn testRender() {
    let result = string(renderer("{}").render(
        &block("<button>Test</button>"),
        &FakeChildNodeRenderer::default(),
    ));
    assert!(result.contains("<button>Test</button>"), "{result}");
}

#[test]
fn testRenderAllowHtml() {
    let result = string(renderer(r#"{"html_input": "allow"}"#).render(
        &block("<button>Test</button>"),
        &FakeChildNodeRenderer::default(),
    ));
    assert!(result.contains("<button>Test</button>"), "{result}");
}

#[test]
fn testRenderEscapeHtml() {
    let result = string(renderer(r#"{"html_input": "escape"}"#).render(
        &block("<button class=\"test\">Test</button>"),
        &FakeChildNodeRenderer::default(),
    ));
    assert!(
        result.contains("&lt;button class=\"test\"&gt;Test&lt;/button&gt;"),
        "{result}"
    );
}

#[test]
fn testRenderStripHtml() {
    let result = string(renderer(r#"{"html_input": "strip"}"#).render(
        &block("<button>Test</button>"),
        &FakeChildNodeRenderer::default(),
    ));
    assert_eq!(result, "");
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        renderer("{}").render(&other_block(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
