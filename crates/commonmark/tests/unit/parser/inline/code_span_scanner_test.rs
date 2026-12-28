//! Upstream: league/commonmark tests/unit/Parser/Inline/CodeSpanScannerTest.php

use php2rs_league_commonmark::parser::Cursor;
use php2rs_league_commonmark::parser::inline::code_span_scanner::CodeSpanScanner;

#[test]
fn testMovingBackBeforeAFailedScan() {
    let scanner = CodeSpanScanner::default();
    let mut cursor = Cursor::new("`` a `` b");
    let start = cursor.save_state();

    cursor.advance_by(7, false);
    assert!(!scanner.advance_past_closer(2, &mut cursor, 1));
    assert_eq!(cursor.get_position(), 7);

    cursor.restore_state(start);
    cursor.advance_by(2, false);
    assert!(scanner.advance_past_closer(2, &mut cursor, 1));
    assert_eq!(cursor.get_position(), 7);
}

#[test]
fn testReuseWithAnotherCursor() {
    let scanner = CodeSpanScanner::default();

    assert!(!scanner.advance_past_closer(1, &mut Cursor::new("a"), 1));
    assert!(scanner.advance_past_closer(1, &mut Cursor::new("a`"), 2));
}

#[test]
fn testLongestAllowedCloser() {
    let scanner = CodeSpanScanner::default();
    let line = |length| format!("a{}", "`".repeat(length));

    assert!(scanner.advance_past_closer(1000, &mut Cursor::new(&line(1000)), 1));
    assert!(!scanner.advance_past_closer(1001, &mut Cursor::new(&line(1001)), 2));
}
