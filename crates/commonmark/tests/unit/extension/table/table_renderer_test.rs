//! Upstream: league/commonmark tests/unit/Extension/Table/TableRendererTest.php

use commonmark::extension::table::node::TYPE_BODY;
use commonmark::extension::table::{Table, TableRenderer, TableSection};
use commonmark::renderer::NodeRendererInterface;
use php_value::Value;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{FakeChildNodeRenderer, element};

#[test]
fn testRenderWithTable() {
    let table_row = Table::node();
    table_row
        .data_mut()
        .set("attributes/class", Value::from("striped"))
        .unwrap();

    let child_renderer = FakeChildNodeRenderer::pretend_children_exist();

    let renderer = TableRenderer;

    assert_eq!(
        element(renderer.render(&table_row, &child_renderer)).to_string(),
        "<table class=\"striped\">::children::</table>"
    );
}

#[test]
fn testRenderWithWrongType() {
    assert_error(
        TableRenderer.render(
            &TableSection::node(TYPE_BODY),
            &FakeChildNodeRenderer::default(),
        ),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
