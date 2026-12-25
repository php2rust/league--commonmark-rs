//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Block/FencedCodeRendererTest.php

use php2rs_league_commonmark::extension::common_mark::node::block::FencedCode;
use php2rs_league_commonmark::extension::common_mark::renderer::block::FencedCodeRenderer;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::Document;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::{assert_error, json};
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, attribute, element, inner_element, other_block,
};

/// A fenced code block in a document.
fn block(info: Option<&str>) -> (Node, Node) {
    let document = Document::node(None);
    let mut code = FencedCode::new(3, "~", 0);
    code.info = info.map(str::to_owned);
    "echo \"hello world!\";".clone_into(&mut code.literal);
    let block = Node::new(code);
    block
        .data_mut()
        .set("attributes", json(r#"{"id": "foo", "class": "bar"}"#))
        .unwrap();
    document.append_child(&block).unwrap();
    (document, block)
}

#[test]
fn testRenderWithLanguageSpecified() {
    let (_document, block) = block(Some("php"));
    let result = element(FencedCodeRenderer.render(&block, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "pre");
    let code = inner_element(&result);
    assert_eq!(code.get_tag_name(), "code");
    assert!(
        attribute(&code, "class")
            .unwrap()
            .contains("bar language-php")
    );
    assert!(code.get_contents_as_string().contains("hello world"));
}

#[test]
fn testRenderWithoutLanguageSpecified() {
    let (_document, block) = block(None);
    let result = element(FencedCodeRenderer.render(&block, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "pre");
    let code = inner_element(&result);
    assert_eq!(code.get_tag_name(), "code");
    assert_eq!(attribute(&code, "class"), Some("bar"));
    assert!(code.get_contents_as_string().contains("hello world"));
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        FencedCodeRenderer.render(&other_block(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
