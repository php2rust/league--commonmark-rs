//! Upstream: league/commonmark tests/unit/Extension/DescriptionList/Renderer/DescriptionTermRendererTest.php

use php2rs_league_commonmark::extension::description_list::{
    DescriptionTerm, DescriptionTermRenderer,
};
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, element, other_block,
};

#[test]
fn testRender() {
    let term = DescriptionTerm::node();
    term.append_child(&Text::node("whatever")).unwrap();

    let result = element(DescriptionTermRenderer.render(&term, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "dt");
    assert!(result.get_contents_as_string().contains("::children::"));
}

#[test]
fn testRenderWithInvalidType() {
    let block = other_block(false);

    assert_error(
        DescriptionTermRenderer.render(&block, &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
