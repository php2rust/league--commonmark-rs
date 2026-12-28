//! The fast path restates rules that `tryContinue()` owns, so every line it
//! accepts must produce exactly what the cursor path would have produced.
//!
//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Parser/Block/CodeBlockFastPathTest.php

use std::collections::BTreeSet;

use php2rs_league_commonmark::extension::common_mark::parser::block::fenced_code::FencedCodeParser;
use php2rs_league_commonmark::extension::common_mark::parser::block::indented_code::IndentedCodeParser;
use php2rs_league_commonmark::parser::Cursor;
use php2rs_league_commonmark::parser::block::{SharedBlockContinueParser, shared};
use rstest::rstest;

const INDENTS: [&str; 19] = [
    "",
    " ",
    "  ",
    "   ",
    "    ",
    "     ",
    "        ",
    "\t",
    " \t",
    "  \t",
    "   \t",
    "    \t",
    "\t\t",
    " \t \t",
    "\r",
    "    \r",
    "\u{a0}",
    "    \u{a0}",
    "\u{3000}",
];
const CONTENTS: [&str; 20] = [
    "",
    "code",
    "é",
    "```",
    "~~~",
    "````  ",
    "~~~~ x",
    "`",
    "~",
    "a`b",
    "x\t",
    " ",
    "\t",
    "\r",
    "a\rb",
    "\u{fffd}",
    "日本語 ",
    "> q",
    "- li",
    "<div>",
];

fn indented() -> SharedBlockContinueParser {
    let parser = shared(IndentedCodeParser::new());
    parser.borrow().get_block().set_start_line(Some(1));
    parser.borrow_mut().add_line("first").unwrap();
    parser
}

fn fence(character: &str, offset: i64) -> SharedBlockContinueParser {
    let parser = shared(FencedCodeParser::new(3, character, offset));
    parser.borrow_mut().add_line("info").unwrap();
    parser
}

/// Closes the block: its literal.
fn close(parser: &SharedBlockContinueParser) -> String {
    parser.borrow_mut().close_block().unwrap();
    parser.borrow().get_block().literal().unwrap()
}

#[rstest]
#[case::indented(indented, true)]
#[case::fence_backtick_offset_0(|| fence("`", 0), true)]
#[case::fence_backtick_offset_2(|| fence("`", 2), false)]
#[case::fence_tilde_offset_0(|| fence("~", 0), true)]
#[case::fence_tilde_offset_2(|| fence("~", 2), false)]
fn testAcceptedLinesMatchTheCursorPath(
    #[case] factory: fn() -> SharedBlockContinueParser,
    #[case] accepts_lines: bool,
) {
    let lines: BTreeSet<String> = INDENTS
        .iter()
        .flat_map(|indent| {
            CONTENTS
                .iter()
                .map(move |content| format!("{indent}{content}"))
        })
        .collect();

    let mut accepted = 0;
    for line in &lines {
        let (fast, slow) = (factory(), factory());

        if !fast.borrow_mut().try_continue_without_cursor(line) {
            assert_eq!(
                close(&slow),
                close(&fast),
                "a rejected line must leave the block untouched: {line:?}"
            );
            continue;
        }
        accepted += 1;

        let mut cursor = Cursor::new(line);
        let continued = slow
            .borrow_mut()
            .try_continue(&mut cursor.clone(), &fast)
            .unwrap()
            .unwrap_or_else(|| panic!("the cursor path does not continue the block: {line:?}"));
        assert!(
            !continued.is_finalize(),
            "the cursor path closes the block: {line:?}"
        );
        cursor.restore_state(continued.get_cursor_state().unwrap());
        slow.borrow_mut().add_line(&cursor.get_remainder()).unwrap();

        // A sentinel keeps trailing-blank-line trimming from hiding differences
        fast.borrow_mut().add_line("end").unwrap();
        slow.borrow_mut().add_line("end").unwrap();

        assert_eq!(close(&slow), close(&fast), "{line:?}");
    }
    // The fast path never takes the lines of an indented fence
    assert_eq!(accepted != 0, accepts_lines);
}
