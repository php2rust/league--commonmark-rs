//! Upstream: league/commonmark tests/unit/Renderer/Block/DocumentRendererTest.php

use commonmark::extension::common_mark::node::block::ThematicBreak;
use commonmark::node::block::Document;
use commonmark::renderer::NodeRendererInterface;
use commonmark::renderer::block::DocumentRenderer;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{FakeChildNodeRenderer, other_block, string};

#[test]
fn testRenderEmptyDocument() {
    let block = Document::node(None);
    let result = string(DocumentRenderer.render(&block, &FakeChildNodeRenderer::default()));
    assert_eq!(result, "");
}

#[test]
fn testRenderDocument() {
    let block = Document::node(None);
    block.append_child(&ThematicBreak::node()).unwrap();
    let result = string(DocumentRenderer.render(&block, &FakeChildNodeRenderer::default()));
    assert!(result.contains("::children::"), "{result}");
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        DocumentRenderer.render(&other_block(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
