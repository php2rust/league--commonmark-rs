//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Parser/Inline/BacktickParserTest.php

use php2rs_league_commonmark::extension::common_mark::node::inline::Code;
use php2rs_league_commonmark::extension::common_mark::parser::inline::backtick::BacktickParser;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::Paragraph;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::parser::Cursor;
use php2rs_league_commonmark::parser::inline::InlineParserInterface;
use php2rs_league_commonmark::parser::inline_parser_context::InlineParserContext;
use php2rs_league_commonmark::reference::shared_reference_map;
use rstest::rstest;

use crate::support::{common_mark_converter, convert};

/// `createParser($string)`: the parser, the context (which holds the
/// cursor) and the paragraph.
fn create_parser(string: &str) -> (BacktickParser, InlineParserContext, Node) {
    let paragraph = Node::new(Paragraph::default());
    let context = InlineParserContext::new(
        Cursor::new(string),
        paragraph.clone(),
        shared_reference_map(),
        i64::MAX,
    );

    (BacktickParser::default(), context, paragraph)
}

/// `$parser->parse($context->withMatches([$match]))`.
fn parse(parser: &BacktickParser, context: &mut InlineParserContext, m: &str) -> bool {
    context.set_matches(vec![m.to_owned()]);
    parser.parse(context).unwrap()
}

#[rstest]
#[case("This is `just` a test", "just")]
#[case("Из: твоя `feature` ветка", "feature")]
#[case("Из: твоя `тест` ветка", "тест")]
fn testParse(#[case] string: &str, #[case] expected_contents: &str) {
    let (parser, mut inline_context, paragraph) = create_parser(string);

    // Move to just before the first backtick
    let first_backtick_pos = string.chars().position(|c| c == '`').unwrap();
    let cursor = inline_context.get_cursor();
    cursor.advance_by(i64::try_from(first_backtick_pos).unwrap(), false);
    let current = cursor.get_current_character().unwrap().to_owned();

    assert!(parse(&parser, &mut inline_context, &current));

    let code_block = paragraph.first_child().unwrap();
    assert!(code_block.downcast::<Code>().is_some());

    assert_eq!(code_block.literal().as_deref(), Some(expected_contents));
}

#[test]
fn testParseOpenerPartwayThroughRun() {
    // As after an escape consumes the first backtick of "\``a`"
    let (parser, mut context, paragraph) = create_parser("\\``a`");
    context.get_cursor().advance_by(2, false);

    assert!(parse(&parser, &mut context, "`"));

    let code = paragraph.first_child().unwrap();
    assert!(code.downcast::<Code>().is_some());
    assert_eq!(code.literal().as_deref(), Some("a"));
    assert!(context.get_cursor().is_at_end());
}

#[rstest]
#[case::one_backtick_closer_seen_during_the_scan("```x \\``y`", Some("y"))]
#[case::no_one_backtick_run_anywhere("```x \\``y", None)]
fn testParseAfterFullScan(#[case] string: &str, #[case] expected_code: Option<&str>) {
    let (parser, mut context, paragraph) = create_parser(string);

    // The leading three-backtick run has no closer, so this scans to the
    // end of the line
    assert!(parse(&parser, &mut context, "`"));
    assert_eq!(context.get_cursor().get_position(), 3);

    // Then open partway through the "``" run, after its escaped first
    // backtick
    let backslash = i64::try_from(string.find('\\').unwrap()).unwrap();
    context.get_cursor().advance_by(backslash + 2 - 3, false);
    assert!(parse(&parser, &mut context, "`"));

    let last = paragraph.last_child().unwrap();
    match expected_code {
        None => {
            assert!(last.downcast::<Text>().is_some());
            assert_eq!(last.literal().as_deref(), Some("`"));
        }
        Some(expected_code) => {
            assert!(last.downcast::<Code>().is_some());
            assert_eq!(last.literal().as_deref(), Some(expected_code));
        }
    }
}

#[test]
fn testCloserIsRememberedAfterLaterScanStopsEarly() {
    // The unclosed "```" scans everything, then the scan for "`" stops at
    // the first "``"
    assert_eq!(
        "<p>```x <code>a``b</code> <code>c &lt;b&gt;</code></p>\n",
        convert(&common_mark_converter("[]"), "```x `a``b` ``c <b>``")
    );
}

#[test]
fn testOpenerAfterBackslashes() {
    // dataForTestOpenerAfterBackslashes()
    for odd in [1, 3, 5, 7] {
        for (backslashes, expected) in [(odd, "`<code>a</code> ``"), (odd + 1, "<code>a` </code>")]
        {
            let html = convert(
                &common_mark_converter("[]"),
                &format!("{}``a` ``", "\\".repeat(backslashes)),
            );

            assert_eq!(
                format!("<p>{}{expected}</p>\n", "\\".repeat(backslashes / 2)),
                html
            );
        }
    }
}

#[rstest]
#[case(1, 1001)]
#[case(2, 1002)]
#[case(1000, 1001)]
#[case(1000, 2000)]
fn testLongRunsAreMatchedWhole(#[case] opener_length: usize, #[case] inner_length: usize) {
    let ticks = "`".repeat(opener_length);
    let literal = format!("a{}<b>", "`".repeat(inner_length));

    let (parser, mut context, paragraph) = create_parser(&format!("{ticks}{literal}{ticks}"));
    assert!(parse(&parser, &mut context, "`"));

    let code = paragraph.first_child().unwrap();
    assert!(code.downcast::<Code>().is_some());
    assert_eq!(code.literal(), Some(literal));
    assert!(context.get_cursor().is_at_end());
}

#[test]
fn testParseWhenNotAtBacktick() {
    let (parser, mut context, paragraph) = create_parser("a`b`");

    assert!(!parse(&parser, &mut context, "`"));
    assert_eq!(context.get_cursor().get_position(), 0);
    assert!(!paragraph.has_children());
}
