//! Upstream: league/commonmark tests/unit/Extension/TaskList/TaskListItemMarkerRendererTest.php

use php2rs_league_commonmark::extension::task_list::{
    TaskListItemMarker, TaskListItemMarkerRenderer,
};
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, attribute, element, other_inline,
};

#[test]
fn testWithCheckedItem() {
    let renderer = TaskListItemMarkerRenderer;
    let html_renderer = FakeChildNodeRenderer::default();

    let item = TaskListItemMarker::node(true);

    let result = element(renderer.render(&item, &html_renderer));

    assert_eq!(result.get_tag_name(), "input");
    assert_eq!(attribute(&result, "type"), Some("checkbox"));
    assert!(result.get_attribute("checked").is_some());
}

#[test]
fn testWithUncheckedItem() {
    let renderer = TaskListItemMarkerRenderer;
    let html_renderer = FakeChildNodeRenderer::default();

    let item = TaskListItemMarker::node(false);

    let result = element(renderer.render(&item, &html_renderer));

    assert_eq!(result.get_tag_name(), "input");
    assert_eq!(attribute(&result, "type"), Some("checkbox"));
    assert!(result.get_attribute("checked").is_none());
}

#[test]
fn testWithInvalidInlineElement() {
    let renderer = TaskListItemMarkerRenderer;
    let html_renderer = FakeChildNodeRenderer::default();

    let item = other_inline(true);

    assert_error(
        renderer.render(&item, &html_renderer),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
