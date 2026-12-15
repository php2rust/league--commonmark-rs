//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Block/ListItemRendererTest.php

use commonmark::extension::common_mark::node::block::{ListData, ListItem};
use commonmark::extension::common_mark::renderer::block::ListItemRenderer;
use commonmark::renderer::NodeRendererInterface;
use php_value::Value;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, element, other_block,
};

#[test]
fn testRenderUnorderedList() {
    let block = ListItem::node(ListData::default());
    block
        .data_mut()
        .set("attributes/id", Value::from("foo"))
        .unwrap();
    let result =
        element(ListItemRenderer.render(&block, &FakeChildNodeRenderer::pretend_children_exist()));

    assert_eq!(result.get_tag_name(), "li");
    assert_eq!(result.to_string(), r#"<li id="foo">::children::</li>"#);
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        ListItemRenderer.render(&other_block(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
