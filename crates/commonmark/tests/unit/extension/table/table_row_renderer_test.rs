//! Upstream: league/commonmark tests/unit/Extension/Table/TableRowRendererTest.php

use commonmark::extension::table::node::TYPE_BODY;
use commonmark::extension::table::{TableRow, TableRowRenderer, TableSection};
use commonmark::renderer::NodeRendererInterface;
use php_value::Value;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{FakeChildNodeRenderer, element};

#[test]
fn testRenderWithTableRow() {
    let table_row = TableRow::node();
    table_row
        .data_mut()
        .set("attributes/class", Value::from("foo"))
        .unwrap();

    let child_renderer = FakeChildNodeRenderer::pretend_children_exist();

    let renderer = TableRowRenderer;

    assert_eq!(
        element(renderer.render(&table_row, &child_renderer)).to_string(),
        "<tr class=\"foo\">::children::</tr>"
    );
}

#[test]
fn testRenderWithWrongType() {
    assert_error(
        TableRowRenderer.render(
            &TableSection::node(TYPE_BODY),
            &FakeChildNodeRenderer::default(),
        ),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
