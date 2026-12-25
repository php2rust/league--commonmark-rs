//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Parser/Block/ListBlockStartParserTest.php

use php2rs_league_commonmark::environment::Aware;
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::node::block::{
    ListBlock, ListItem, TYPE_BULLET, TYPE_ORDERED,
};
use php2rs_league_commonmark::extension::common_mark::parser::block::list::ListBlockStartParser;
use php2rs_league_commonmark::parser::Cursor;
use php2rs_league_commonmark::parser::block::document_block_parser::DocumentBlockParser;
use php2rs_league_commonmark::parser::block::{
    BlockStart, BlockStartParserInterface, ParagraphParser, shared,
};
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParserState;
use php2rs_league_commonmark::reference::shared_reference_map;

use crate::unit::renderer::fake_child_node_renderer::create_configuration;

/// Stands in for `createMock(MarkdownParserStateInterface::class)`: the
/// mock's parsers are neither a paragraph nor a list.
pub fn parser_state() -> MarkdownParserState {
    let document = shared(DocumentBlockParser::new(shared_reference_map()));
    MarkdownParserState::new(document.clone(), document)
}

fn try_start(line: &str, config: &str) -> Result<Option<BlockStart>> {
    try_start_at(&mut Cursor::new(line), config, &parser_state())
}

fn try_start_at(
    cursor: &mut Cursor,
    config: &str,
    state: &MarkdownParserState,
) -> Result<Option<BlockStart>> {
    let parser = ListBlockStartParser::default();
    parser.set_configuration(&create_configuration(config))?;
    parser.try_start(cursor, state)
}

/// The mock whose `getLastMatchedBlockParser()` is a paragraph parser.
fn paragraph_state() -> MarkdownParserState {
    let paragraph = shared(ParagraphParser::new());
    MarkdownParserState::new(paragraph.clone(), paragraph)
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

#[test]
fn testCustomMarkerAfterMultibytePrefixAndTab() {
    let mut cursor = Cursor::new("é\t^ item");
    cursor.advance();

    let start = try_start_at(
        &mut cursor,
        r#"{"commonmark": {"unordered_list_markers": ["^"]}}"#,
        &parser_state(),
    )
    .unwrap();

    let (block, _) = list_and_item(start);
    assert_eq!(block.list_data.bullet_char.as_deref(), Some("^"));
    assert_eq!(block.list_data.marker_offset, 3);
    assert_eq!(cursor.get_remainder(), "item");
}

#[test]
fn testEmptyMultibyteBulletCannotInterruptParagraph() {
    let mut cursor = Cursor::new("•");

    let start = try_start_at(
        &mut cursor,
        r#"{"commonmark": {"unordered_list_markers": ["•"]}}"#,
        &paragraph_state(),
    )
    .unwrap();

    assert!(start.is_none());
    assert_eq!(cursor.get_position(), 0);
}

#[test]
fn testMultibyteBulletCharIsTheFullCharacter() {
    let mut cursor = Cursor::new("é\t• item");
    cursor.advance();

    let start = try_start_at(
        &mut cursor,
        r#"{"commonmark": {"unordered_list_markers": ["-", "•"]}}"#,
        &parser_state(),
    )
    .unwrap();

    let (block, _) = list_and_item(start);
    assert_eq!(block.list_data.bullet_char.as_deref(), Some("•"));
    assert_eq!(block.list_data.marker_offset, 3);
    assert_eq!(block.list_data.padding, 2);
    assert_eq!(cursor.get_remainder(), "item");
}

#[test]
fn testMultibyteBulletDoesNotMatchCharactersSharingItsLeadByte() {
    for line in ["– item", "€ item"] {
        let mut cursor = Cursor::new(line);
        let start = try_start_at(
            &mut cursor,
            r#"{"commonmark": {"unordered_list_markers": ["-", "•"]}}"#,
            &parser_state(),
        )
        .unwrap();

        assert!(start.is_none(), "{line}");
        assert_eq!(cursor.get_position(), 0);
    }
}

#[test]
fn testEmptyOrderedItemAfterPrefixCannotInterruptParagraph() {
    let mut cursor = Cursor::new("é 1) \t");
    cursor.advance();

    let start = try_start_at(&mut cursor, "{}", &paragraph_state()).unwrap();

    assert!(start.is_none());
    assert_eq!(cursor.get_position(), 1);
}

#[test]
fn testDoesNotSearchAheadForListMarkers() {
    let mut cursor = Cursor::new("> x 1. - item");
    cursor.advance_by(2, false);

    let start = try_start_at(&mut cursor, "{}", &parser_state()).unwrap();

    assert!(start.is_none());
    assert_eq!(cursor.get_position(), 2);
}
