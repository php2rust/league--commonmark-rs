//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Parser/Block/ListBlockStartParserTest.php

use commonmark::environment::Aware;
use commonmark::exception::Result;
use commonmark::extension::common_mark::node::block::{
    ListBlock, ListItem, TYPE_BULLET, TYPE_ORDERED,
};
use commonmark::extension::common_mark::parser::block::list::ListBlockStartParser;
use commonmark::parser::Cursor;
use commonmark::parser::block::document_block_parser::DocumentBlockParser;
use commonmark::parser::block::{BlockStart, BlockStartParserInterface, shared};
use commonmark::parser::markdown_parser::MarkdownParserState;
use commonmark::reference::shared_reference_map;

use crate::unit::renderer::fake_child_node_renderer::create_configuration;

/// Stands in for `createMock(MarkdownParserStateInterface::class)`: the
/// mock's parsers are neither a paragraph nor a list.
fn parser_state() -> MarkdownParserState {
    let document = shared(DocumentBlockParser::new(shared_reference_map()));
    MarkdownParserState::new(document.clone(), document)
}

fn try_start(line: &str, config: &str) -> Result<Option<BlockStart>> {
    let mut cursor = Cursor::new(line);

    let parser = ListBlockStartParser::default();
    parser.set_configuration(&create_configuration(config))?;
    parser.try_start(&mut cursor, &parser_state())
}

/// The list block and the list item that the start holds.
fn list_and_item(start: Option<BlockStart>) -> (ListBlock, ListItem) {
    let start = start.expect("a block start");

    let parsers = start.get_block_parsers();
    assert_eq!(parsers.len(), 2);

    let block = parsers[0].borrow().get_block();
    let block = block.downcast::<ListBlock>().expect("a ListBlock").clone();

    let item = parsers[1].borrow().get_block();
    let item = item.downcast::<ListItem>().expect("a ListItem").clone();

    (block, item)
}

#[test]
fn testOrderedListStartingAtOne() {
    let (block, item) = list_and_item(try_start("1. Foo", "{}").unwrap());

    assert_eq!(block.list_data.r#type, TYPE_ORDERED);
    assert_eq!(block.list_data.start, Some(1));

    assert_eq!(item.list_data.r#type, TYPE_ORDERED);
}

#[test]
fn testOrderedListStartingAtTwo() {
    let (block, item) = list_and_item(try_start("2. Foo", "{}").unwrap());

    assert_eq!(block.list_data.r#type, TYPE_ORDERED);
    assert_eq!(block.list_data.start, Some(2));

    assert_eq!(item.list_data.r#type, TYPE_ORDERED);
}

#[test]
fn testUnorderedListWithDashMarker() {
    let (block, item) = list_and_item(try_start("- Foo", "{}").unwrap());

    assert_eq!(block.list_data.r#type, TYPE_BULLET);
    assert_eq!(block.list_data.bullet_char.as_deref(), Some("-"));

    assert_eq!(item.list_data.r#type, TYPE_BULLET);
}

#[test]
fn testUnorderedListWithAsteriskMarker() {
    let (block, item) = list_and_item(try_start("* Foo", "{}").unwrap());

    assert_eq!(block.list_data.r#type, TYPE_BULLET);
    assert_eq!(block.list_data.bullet_char.as_deref(), Some("*"));

    assert_eq!(item.list_data.r#type, TYPE_BULLET);
}

#[test]
fn testUnorderedListWithPlusMarker() {
    let (block, item) = list_and_item(try_start("+ Foo", "{}").unwrap());

    assert_eq!(block.list_data.r#type, TYPE_BULLET);
    assert_eq!(block.list_data.bullet_char.as_deref(), Some("+"));

    assert_eq!(item.list_data.r#type, TYPE_BULLET);
}

#[test]
fn testUnorderedListWithCustomMarker() {
    let (block, item) = list_and_item(
        try_start(
            "^ Foo",
            r#"{"commonmark": {"unordered_list_markers": ["^"]}}"#,
        )
        .unwrap(),
    );

    assert_eq!(block.list_data.r#type, TYPE_BULLET);
    assert_eq!(block.list_data.bullet_char.as_deref(), Some("^"));

    assert_eq!(item.list_data.r#type, TYPE_BULLET);
}

#[test]
fn testUnorderedListWithDisabledMarker() {
    let start = try_start(
        "+ Foo",
        r#"{"commonmark": {"unordered_list_markers": ["-", "*"]}}"#,
    )
    .unwrap();

    assert!(start.is_none());
}

#[test]
fn testInvalidListMarkerConfiguration() {
    let error = try_start(
        "- Foo",
        r#"{"commonmark": {"unordered_list_markers": "-"}}"#,
    )
    .unwrap_err();

    assert!(
        error.is_instance_of("League\\Config\\Exception\\InvalidConfigurationException"),
        "{error}"
    );
    assert!(error.message().contains("expects to be list"), "{error}");
}
