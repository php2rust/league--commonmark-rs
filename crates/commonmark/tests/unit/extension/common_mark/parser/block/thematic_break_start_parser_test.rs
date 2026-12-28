//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Parser/Block/ThematicBreakStartParserTest.php

use php2rs_league_commonmark::extension::common_mark::parser::block::thematic_break::ThematicBreakStartParser;
use php2rs_league_commonmark::parser::Cursor;
use php2rs_league_commonmark::parser::block::BlockStartParserInterface;

use super::list_block_start_parser_test::parser_state;

#[test]
fn testBreakAfterMultibytePrefixAndTab() {
    let mut cursor = Cursor::new("é\t* *\t* ");
    cursor.advance();

    let start = ThematicBreakStartParser
        .try_start(&mut cursor, &parser_state())
        .unwrap();

    assert!(start.is_some());
    assert!(cursor.is_at_end());
}

#[test]
fn testMarkersBeforeCursorDoNotCountTowardsBreak() {
    let mut cursor = Cursor::new("* * *");
    cursor.advance_by(2, false);

    let start = ThematicBreakStartParser
        .try_start(&mut cursor, &parser_state())
        .unwrap();

    assert!(start.is_none());
    assert_eq!(cursor.get_position(), 2);
}
