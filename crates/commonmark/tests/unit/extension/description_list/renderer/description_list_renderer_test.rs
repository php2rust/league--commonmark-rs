//! Upstream: league/commonmark tests/unit/Extension/DescriptionList/Renderer/DescriptionListRendererTest.php

use php2rs_league_commonmark::extension::description_list::{
    Description, DescriptionList, DescriptionListRenderer, DescriptionTerm,
};
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, element, other_block,
};

#[test]
fn testRender() {
    let list = DescriptionList::node();
    list.append_child(&DescriptionTerm::node()).unwrap();
    list.append_child(&Description::node(false)).unwrap();

    let result = element(DescriptionListRenderer.render(&list, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "dl");
    assert!(result.get_contents_as_string().contains("::children::"));
}

#[test]
fn testRenderWithInvalidType() {
    let block = other_block(false);

    assert_error(
        DescriptionListRenderer.render(&block, &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
