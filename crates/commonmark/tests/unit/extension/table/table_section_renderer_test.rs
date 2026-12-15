//! Upstream: league/commonmark tests/unit/Extension/Table/TableSectionRendererTest.php

use commonmark::extension::table::node::{TYPE_BODY, TYPE_DATA};
use commonmark::extension::table::{TableCell, TableRow, TableSection, TableSectionRenderer};
use commonmark::renderer::NodeRendererInterface;
use php_value::Value;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{FakeChildNodeRenderer, element, string};

#[test]
fn testRenderWithTableSection() {
    let table_section = TableSection::node(TYPE_BODY);
    table_section
        .data_mut()
        .set("attributes/class", Value::from("foo"))
        .unwrap();
    table_section.append_child(&TableRow::node()).unwrap();

    let child_renderer = FakeChildNodeRenderer::pretend_children_exist();

    let renderer = TableSectionRenderer;

    assert_eq!(
        element(renderer.render(&table_section, &child_renderer)).to_string(),
        "<tbody class=\"foo\">::children::</tbody>"
    );
}

#[test]
fn testRenderWithEmptyTableSection() {
    let table_section = TableSection::node(TYPE_BODY);
    let child_renderer = FakeChildNodeRenderer::default();

    let renderer = TableSectionRenderer;

    assert_eq!(string(renderer.render(&table_section, &child_renderer)), "");
}

#[test]
fn testRenderWithWrongType() {
    assert_error(
        TableSectionRenderer.render(
            &TableCell::node(TYPE_DATA, None),
            &FakeChildNodeRenderer::default(),
        ),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
