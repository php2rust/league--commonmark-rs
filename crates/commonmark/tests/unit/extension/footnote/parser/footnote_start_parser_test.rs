//! Upstream: league/commonmark tests/unit/Extension/Footnote/Parser/FootnoteStartParserTest.php

use php2rs_league_commonmark::extension::footnote::Footnote;
use php2rs_league_commonmark::extension::footnote::parser::FootnoteStartParser;
use php2rs_league_commonmark::parser::Cursor;
use php2rs_league_commonmark::parser::block::document_block_parser::DocumentBlockParser;
use php2rs_league_commonmark::parser::block::{BlockStartParserInterface, shared};
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParserState;
use php2rs_league_commonmark::reference::shared_reference_map;

/// Stands in for `createStub(MarkdownParserStateInterface::class)`: the
/// stub's parsers have no lazy continuation lines.
fn parser_state() -> MarkdownParserState {
    let document = shared(DocumentBlockParser::new(shared_reference_map()));
    MarkdownParserState::new(document.clone(), document)
}

/// The label of the footnote the start holds.
fn label(cursor: &mut Cursor) -> String {
    let start = FootnoteStartParser
        .try_start(cursor, &parser_state())
        .unwrap();

    let start = start.expect("a block start");
    assert_eq!(cursor.get_remainder(), "word");

    let block = start.get_block_parsers()[0].borrow().get_block();
    let footnote = block.downcast::<Footnote>().expect("a Footnote");
    footnote.get_reference().get_label().to_owned()
}

#[test]
fn testDefinitionWithNonAsciiLabel() {
    let mut cursor = Cursor::new("[^Über]: word");

    assert_eq!(label(&mut cursor), "Über");
}

#[test]
fn testDefinitionAfterNonAsciiCharacters() {
    let mut cursor = Cursor::new("ÄÖÜ [^ref]: word");
    cursor.advance_by(3, false);

    assert_eq!(label(&mut cursor), "ref");
}
