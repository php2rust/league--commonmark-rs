//! Upstream: league/commonmark tests/unit/Parser/InlineParserEngineTest.php

use std::cell::RefCell;

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::environment::{Aware, Environment, EnvironmentRef};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::node::inline::Link;
use php2rs_league_commonmark::extension::common_mark::parser::inline::brackets::{
    CloseBracketParser, OpenBracketParser,
};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::Paragraph;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::parser::inline::{InlineParserInterface, InlineParserMatch};
use php2rs_league_commonmark::parser::inline_parser_context::InlineParserContext;
use php2rs_league_commonmark::parser::inline_parser_engine::InlineParserEngine;
use php2rs_league_commonmark::reference::shared_reference_map;
use php2rs_league_commonmark::share;

use super::inline::fake_inline_parser::FakeInlineParser;

const LINE: &str = "The quick brown fox jumps over the lazy dog";

fn environment() -> EnvironmentRef {
    Environment::new(&PhpArray::new()).unwrap()
}

/// `(new InlineParserEngine($environment, new ReferenceMap()))->parse($line,
/// $paragraph)`: the paragraph.
fn parse(environment: EnvironmentRef, line: &str) -> Node {
    let engine = InlineParserEngine::new(environment, shared_reference_map()).unwrap();
    let paragraph = Node::new(Paragraph::default());
    engine.parse(line, &paragraph).unwrap();
    paragraph
}

#[test]
fn testParseWithDefaultPriorityOrder() {
    let color_parser = share(FakeInlineParser::new(InlineParserMatch::string("brown")));
    let adjective_parser = share(FakeInlineParser::new(InlineParserMatch::one_of(&[
        "quick", "brown", "lazy",
    ])));
    let five_letter_parser = share(FakeInlineParser::new(InlineParserMatch::regex(
        r"\b\w{5}\b",
    )));

    let environment = environment();
    environment
        .add_inline_parser(color_parser.clone(), 0)
        .unwrap();
    environment
        .add_inline_parser(adjective_parser.clone(), 0)
        .unwrap();
    environment
        .add_inline_parser(five_letter_parser.clone(), 0)
        .unwrap();

    parse(environment, LINE);

    assert_eq!(color_parser.get_matches(), ["brown"]);
    assert_eq!(adjective_parser.get_matches(), ["quick", "lazy"]);
    assert_eq!(five_letter_parser.get_matches(), ["jumps"]);
}

#[test]
fn testParseWithDifferentPriorityOrder() {
    let color_parser = share(FakeInlineParser::new(InlineParserMatch::string("brown")));
    let adjective_parser = share(FakeInlineParser::new(InlineParserMatch::one_of(&[
        "quick", "brown", "lazy",
    ])));
    let five_letter_parser = share(FakeInlineParser::new(InlineParserMatch::regex(
        r"\b\w{5}\b",
    )));

    let environment = environment();
    environment
        .add_inline_parser(color_parser.clone(), 100)
        .unwrap();
    environment
        .add_inline_parser(adjective_parser.clone(), -100)
        .unwrap();
    environment
        .add_inline_parser(five_letter_parser.clone(), 0)
        .unwrap();

    parse(environment, LINE);

    assert_eq!(color_parser.get_matches(), ["brown"]);
    assert_eq!(adjective_parser.get_matches(), ["lazy"]);
    assert_eq!(five_letter_parser.get_matches(), ["quick", "jumps"]);
}

#[test]
fn testParseWithNoInlineParsers() {
    let paragraph = parse(environment(), LINE);

    assert_eq!(paragraph.children().len(), 1);
    let child = paragraph.first_child().unwrap();
    assert!(child.downcast::<Text>().is_some());
    assert_eq!(child.literal().as_deref(), Some(LINE));
}

#[test]
fn testParseWithMultipleMatchesAtMultibyteOffsets() {
    let parser = share(FakeInlineParser::new(InlineParserMatch::one_of(&[
        "!", "?",
    ])));

    let environment = environment();
    environment.add_inline_parser(parser.clone(), 0).unwrap();

    let paragraph = parse(environment, "é!中?😀!");

    assert_eq!(parser.get_matches(), ["!", "?", "!"]);
    assert_eq!(
        paragraph.first_child().unwrap().literal().as_deref(),
        Some("é!中?😀!")
    );
}

/// The anonymous parser of `parseWithRecordingParser()`: records each call
/// and never parses anything.
#[derive(Debug)]
struct RecordingParser {
    calls: RefCell<Vec<(i64, String)>>,
    regex: String,
}

impl Aware for RecordingParser {}

impl InlineParserInterface for RecordingParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::regex(&self.regex)
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let position = inline_context.get_cursor().get_position();
        let full_match = inline_context.get_full_match().to_owned();
        self.calls.borrow_mut().push((position, full_match));

        Ok(false)
    }
}

/// Parses a line with one inline parser that records each call and never
/// parses anything: the `(position, full match)` of each call, and the
/// resulting text.
fn parse_with_recording_parser(regex: &str, line: &str) -> (Vec<(i64, String)>, String) {
    let parser = share(RecordingParser {
        calls: RefCell::new(Vec::new()),
        regex: regex.to_owned(),
    });

    let environment = environment();
    environment.add_inline_parser(parser.clone(), 0).unwrap();

    let paragraph = parse(environment, line);

    let text = paragraph.first_child().unwrap();
    assert!(text.downcast::<Text>().is_some());

    let calls = parser.calls.borrow().clone();
    (calls, text.literal().unwrap_or_default())
}

fn calls(expected: &[(i64, &str)]) -> Vec<(i64, String)> {
    expected
        .iter()
        .map(|(p, m)| (*p, (*m).to_owned()))
        .collect()
}

#[test]
fn testRegexThatMatchesBeforeThePreviousMatchEnds() {
    // \K inside a lookbehind lets a match start before the previous one
    // ended (PHP 8.4's PCRE allows \K in lookarounds, so upstream does not
    // skip the test)
    let (actual, text) = parse_with_recording_parser(r"(?<=\Kx)y|(?=x)|x", "éxy");

    assert_eq!(actual, calls(&[(1, ""), (1, "x"), (1, "xy")]));
    assert_eq!(text, "éxy");
}

#[test]
fn testRegexThatMatchesTwiceAtOnePosition() {
    let (actual, text) = parse_with_recording_parser("(?=x)|x", "éx");

    assert_eq!(actual, calls(&[(1, ""), (1, "x")]));
    assert_eq!(text, "éx");
}

#[test]
fn testRegexThatFailsPartWayThroughTheLineIsIgnored() {
    // Upstream lowers `pcre.backtrack_limit` to 100 for `a|(?:x+x+)+y`;
    // the Rust regex engine has no such setting and matches that pattern
    // without backtracking. `a|(?:x+x+)+(?=y)` needs the backtracking
    // engine and hits its limit on this line, as it does in PHP 8.4 with
    // the default limit (recorded: no calls).
    //
    // "a" matches before the regex hits the backtracking limit, but a regex
    // that fails is ignored for the whole line
    let line = format!("a {}", "x".repeat(30));
    let (actual, text) = parse_with_recording_parser("a|(?:x+x+)+(?=y)", &line);

    assert_eq!(actual, calls(&[]));
    assert_eq!(text, line);
}

/// See <https://github.com/thephpleague/commonmark/issues/951>. Rust has no
/// `mb_internal_encoding()`; the engine always counts UTF-8 characters.
#[test]
fn testMultibyteDetectionRegressionFromIssue951() {
    let environment = environment();
    environment
        .add_inline_parser(share(CloseBracketParser::default()), 30)
        .unwrap();
    environment
        .add_inline_parser(share(OpenBracketParser), 20)
        .unwrap();

    let paragraph = parse(environment, "AAA ÀÀ [label](https://url)");

    assert_eq!(paragraph.children().len(), 2);

    let text = paragraph.first_child().unwrap();
    assert!(text.downcast::<Text>().is_some());
    assert_eq!(text.literal().as_deref(), Some("AAA ÀÀ "));

    let link = paragraph.last_child().unwrap();
    assert_eq!(
        link.first_child().unwrap().literal().as_deref(),
        Some("label")
    );
    assert_eq!(link.downcast::<Link>().unwrap().url, "https://url");
}

#[test]
fn testNoMatchesWithAnEmptyOrPlainCell() {
    let environment = environment();
    environment
        .add_inline_parser(
            share(FakeInlineParser::new(InlineParserMatch::string("!"))),
            0,
        )
        .unwrap();
    let engine = InlineParserEngine::new(environment, shared_reference_map()).unwrap();
    let paragraph = Node::new(Paragraph::default());

    engine.parse(" \t ", &paragraph).unwrap();
    assert!(!paragraph.has_children());

    engine.parse("  café 中文  ", &paragraph).unwrap();
    assert_eq!(paragraph.children().len(), 1);
    assert_eq!(
        paragraph.first_child().unwrap().literal().as_deref(),
        Some("café 中文")
    );
}

#[test]
fn testNoMatchesStillMergesExistingText() {
    let paragraph = Node::new(Paragraph::default());
    paragraph.append_child(&Text::node("a")).unwrap();
    paragraph.append_child(&Text::node("b")).unwrap();

    let engine = InlineParserEngine::new(environment(), shared_reference_map()).unwrap();
    engine.parse("c", &paragraph).unwrap();

    assert_eq!(paragraph.children().len(), 1);
    assert_eq!(
        paragraph.first_child().unwrap().literal().as_deref(),
        Some("abc")
    );
}
