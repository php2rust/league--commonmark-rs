//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Block/IndentedCodeRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::extension::common_mark::node::block::IndentedCode;
use php2rs_league_commonmark::extension::common_mark::renderer::block::IndentedCodeRenderer;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::Document;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, attribute, attributes, element, inner_element, other_block,
};

#[test]
fn testRender() {
    let document = Document::node(None);
    let block = Node::new(IndentedCode {
        literal: "echo \"hello world!\";".to_owned(),
    });
    block
        .data_mut()
        .set("attributes/id", Value::from("foo"))
        .unwrap();
    document.append_child(&block).unwrap();

    let result = element(IndentedCodeRenderer.render(&block, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "pre");
    let code = inner_element(&result);
    assert_eq!(code.get_tag_name(), "code");
    assert_eq!(attribute(&code, "class"), None);
    assert_eq!(attributes(&code), [("id", "foo")]);
    assert!(code.get_contents_as_string().contains("hello world"));
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        IndentedCodeRenderer.render(&other_block(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
