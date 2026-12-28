//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Block/ListBlockRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::extension::common_mark::node::block::{
    ListBlock, ListData, TYPE_BULLET, TYPE_ORDERED,
};
use php2rs_league_commonmark::extension::common_mark::renderer::block::ListBlockRenderer;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::renderer::NodeRendererInterface;
use rstest::rstest;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, attribute, attributes, element, other_block,
};

/// `createOrderedListBlock()` / `createUnorderedListBlock()`.
fn list_block(r#type: &str, start: Option<i64>) -> Node {
    let data = ListData {
        r#type: r#type.to_owned(),
        start,
        ..ListData::default()
    };
    let block = ListBlock::node(data);
    block
        .data_mut()
        .set("attributes/id", Value::from("foo"))
        .unwrap();
    block
}

#[rstest]
#[case(None, None)]
#[case(Some(0), Some("0"))]
#[case(Some(1), None)]
#[case(Some(2), Some("2"))]
#[case(Some(42), Some("42"))]
fn testRenderOrderedList(#[case] list_start: Option<i64>, #[case] expected: Option<&str>) {
    let list = list_block(TYPE_ORDERED, list_start);
    let result =
        element(ListBlockRenderer.render(&list, &FakeChildNodeRenderer::pretend_children_exist()));

    assert_eq!(result.get_tag_name(), "ol");
    assert_eq!(attribute(&result, "start"), expected);
    assert!(result.get_contents_as_string().contains("::children::"));
    assert_eq!(attribute(&result, "id"), Some("foo"));
}

#[test]
fn testRenderUnorderedList() {
    let list = list_block(TYPE_BULLET, None);
    let result =
        element(ListBlockRenderer.render(&list, &FakeChildNodeRenderer::pretend_children_exist()));

    assert_eq!(result.get_tag_name(), "ul");
    assert!(result.get_contents_as_string().contains("::children::"));
    assert_eq!(attributes(&result), [("id", "foo")]);
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        ListBlockRenderer.render(&other_block(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
