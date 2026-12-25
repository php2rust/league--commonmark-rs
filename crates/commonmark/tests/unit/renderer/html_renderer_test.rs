//! Upstream: league/commonmark tests/unit/Renderer/HtmlRendererTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::environment::{Environment, EnvironmentRef};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::{DOCUMENT, Document, PARAGRAPH, Paragraph};
use php2rs_league_commonmark::node::inline::{TEXT, Text};
use php2rs_league_commonmark::renderer::html_renderer::HtmlRenderer;
use php2rs_league_commonmark::renderer::{ChildNodeRendererInterface, DocumentRendererInterface};
use php2rs_league_commonmark::share;

use super::fake_child_node_renderer::StubRenderer;
use crate::support::assert_error;

fn environment() -> EnvironmentRef {
    Environment::new(&PhpArray::new()).unwrap()
}

#[test]
fn testRenderDocumentCallsDocumentRenderer() {
    let document = Document::node(None);
    let environment = environment();
    environment
        .add_renderer(DOCUMENT, share(StubRenderer::new(Some("::document::"))), 0)
        .unwrap();

    let html_renderer = HtmlRenderer::new(environment);
    assert_eq!(
        html_renderer
            .render_document(&document)
            .unwrap()
            .to_string(),
        "::document::"
    );
}

#[test]
fn testRenderNodesWithBlocks() {
    let environment = environment();
    environment
        .add_renderer(PARAGRAPH, share(StubRenderer::new(Some("::block::"))), 0)
        .unwrap();
    let ast = Document::node(None);
    ast.append_child(&Node::new(Paragraph::default())).unwrap();
    ast.append_child(&Node::new(Paragraph::default())).unwrap();

    let renderer = HtmlRenderer::new(environment);
    assert_eq!(
        renderer.render_nodes(&ast.children()).unwrap(),
        "::block::\n::block::"
    );
}

#[test]
fn testRenderNodesWithInlines() {
    let environment = environment();
    environment
        .add_renderer(TEXT, share(StubRenderer::new(Some("::inline::"))), 0)
        .unwrap();
    let ast = Node::new(Paragraph::default());
    ast.append_child(&Text::node("")).unwrap();
    ast.append_child(&Text::node("")).unwrap();

    let renderer = HtmlRenderer::new(environment);
    assert_eq!(
        renderer.render_nodes(&ast.children()).unwrap(),
        "::inline::::inline::"
    );
}

#[test]
fn testRenderNodesFallsBackWhenFirstRendererReturnsNull() {
    let renderer1 = share(StubRenderer::new(None));
    let renderer2 = share(StubRenderer::new(Some("::result::")));
    let environment = environment();
    environment
        .add_renderer(TEXT, renderer1.clone(), 0)
        .unwrap();
    environment
        .add_renderer(TEXT, renderer2.clone(), 0)
        .unwrap();

    let renderer = HtmlRenderer::new(environment);
    let output = renderer.render_nodes(&[Text::node("")]).unwrap();

    assert_eq!(output, "::result::");
    assert_eq!((renderer1.calls.get(), renderer2.calls.get()), (1, 1));
}

/// Upstream mocks an environment without renderers; this one has none.
#[test]
fn testRenderNodesWithMissingRenderer() {
    let renderer = HtmlRenderer::new(environment());
    assert_error(
        renderer.render_nodes(&[Node::new(Paragraph::default())]),
        "League\\CommonMark\\Renderer\\NoMatchingRendererException",
        "",
    );
}
