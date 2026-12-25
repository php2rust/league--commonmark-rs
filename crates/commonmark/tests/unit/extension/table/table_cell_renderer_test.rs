//! Upstream: league/commonmark tests/unit/Extension/Table/TableCellRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::extension::table::node::{
    ALIGN_CENTER, TYPE_BODY, TYPE_DATA, TYPE_HEADER,
};
use php2rs_league_commonmark::extension::table::{TableCell, TableCellRenderer, TableSection};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::{assert_error, json_array};
use crate::unit::renderer::fake_child_node_renderer::{FakeChildNodeRenderer, element};

fn cell(r#type: &str, align: Option<&str>) -> Node {
    let table_cell = TableCell::node(r#type, align);
    table_cell
        .data_mut()
        .set("attributes/class", Value::from("foo"))
        .unwrap();
    table_cell
}

#[test]
fn testRenderWithTableHeader() {
    let table_cell = cell(TYPE_HEADER, None);

    let child_renderer = FakeChildNodeRenderer::pretend_children_exist();

    let renderer = TableCellRenderer::default();

    assert_eq!(
        element(renderer.render(&table_cell, &child_renderer)).to_string(),
        "<th class=\"foo\">::children::</th>"
    );
}

#[test]
fn testRenderWithTableCell() {
    let table_cell = cell(TYPE_DATA, None);

    let child_renderer = FakeChildNodeRenderer::pretend_children_exist();

    let renderer = TableCellRenderer::default();

    assert_eq!(
        element(renderer.render(&table_cell, &child_renderer)).to_string(),
        "<td class=\"foo\">::children::</td>"
    );
}

#[test]
fn testRenderWithTableCellHavingAlignment() {
    let table_cell = cell(TYPE_DATA, Some(ALIGN_CENTER));

    let child_renderer = FakeChildNodeRenderer::pretend_children_exist();

    let renderer = TableCellRenderer::default();

    assert_eq!(
        element(renderer.render(&table_cell, &child_renderer)).to_string(),
        "<td class=\"foo\" align=\"center\">::children::</td>"
    );
}

#[test]
fn testRenderWithTableCellWithCustomAttributes() {
    let table_cell = cell(TYPE_DATA, Some(ALIGN_CENTER));

    let child_renderer = FakeChildNodeRenderer::pretend_children_exist();

    let renderer = TableCellRenderer::new(json_array(
        r#"{
            "left": {"class": "foo", "style": "text-align: left"},
            "center": {"class": "bar", "style": "text-align: center"},
            "right": {"class": "baz", "style": "text-align: right"}
        }"#,
    ));

    assert_eq!(
        element(renderer.render(&table_cell, &child_renderer)).to_string(),
        "<td class=\"foo bar\" style=\"text-align: center\">::children::</td>"
    );
}

#[test]
fn testRenderWithWrongType() {
    assert_error(
        TableCellRenderer::default().render(
            &TableSection::node(TYPE_BODY),
            &FakeChildNodeRenderer::default(),
        ),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
