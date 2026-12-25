//! Upstream: league/commonmark tests/unit/Extension/DescriptionList/Renderer/DescriptionRendererTest.php

use php2rs_league_commonmark::extension::description_list::{Description, DescriptionRenderer};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::Paragraph;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, element, other_block,
};

#[test]
fn testRender() {
    let description = Description::node(false);
    description
        .append_child(&Node::new(Paragraph::default()))
        .unwrap();

    let result =
        element(DescriptionRenderer.render(&description, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "dd");
    assert!(result.get_contents_as_string().contains("::children::"));
}

#[test]
fn testRenderWithInvalidType() {
    let block = other_block(false);

    assert_error(
        DescriptionRenderer.render(&block, &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
