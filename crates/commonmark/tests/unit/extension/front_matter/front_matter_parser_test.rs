//! Upstream: league/commonmark tests/unit/Extension/FrontMatter/FrontMatterParserTest.php

#![expect(
    clippy::disallowed_types,
    reason = "the data parsers are shared like PHP objects, as the parser takes them"
)]

use std::rc::Rc;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::front_matter::data::{
    FrontMatterDataParserInterface, SymfonyYamlFrontMatterParser,
};
use php2rs_league_commonmark::extension::front_matter::{
    FrontMatterParser, FrontMatterParserInterface, FrontMatterProviderInterface,
};
use php2rs_league_commonmark::util::preg;
use rstest::rstest;

use crate::support::json;

fn symfony_parser() -> FrontMatterParser {
    FrontMatterParser::new(Rc::new(SymfonyYamlFrontMatterParser))
}

#[test]
fn testWithFrontMatter() {
    let markdown = "---\ntitle: Hello World!\npublished: true\n---\nYay\n---";

    let parser = symfony_parser();

    let parsed_data = parser.parse(markdown).unwrap();

    assert_eq!(
        parsed_data.get_front_matter(),
        json(r#"{"title": "Hello World!", "published": true}"#)
    );
    assert_eq!(parsed_data.get_content(), "Yay\n---");
}

#[test]
fn testWithFrontMatterOnlyAndNoTrailingNewline() {
    let parsed_data = symfony_parser()
        .parse("---\ntitle: Hello World!\nlayout: home\n---")
        .unwrap();

    assert_eq!(
        parsed_data.get_front_matter(),
        json(r#"{"title": "Hello World!", "layout": "home"}"#)
    );
    assert_eq!(parsed_data.get_content(), "");
}

#[test]
fn testWithFrontMatterThatsJustAString() {
    let markdown = "---\nHello World!\n---\nYay\n---";

    let parser = symfony_parser();

    let parsed_data = parser.parse(markdown).unwrap();

    assert_eq!(parsed_data.get_front_matter(), Value::from("Hello World!"));
    assert_eq!(parsed_data.get_content(), "Yay\n---");
}

#[test]
fn testWithNoFrontMatter() {
    let markdown = "# Hello World!\n\n---\nThis is not front matter\n---";

    let parser = symfony_parser();

    let parsed_data = parser.parse(markdown).unwrap();

    assert!(parsed_data.get_front_matter().is_null());
    assert_eq!(parsed_data.get_content(), markdown);
}

#[test]
fn testWithInvalidFrontMatterDelimiters() {
    let markdown = "---\nThis is a heading\n-----------------";

    let parser = symfony_parser();

    let parsed_data = parser.parse(markdown).unwrap();

    assert!(parsed_data.get_front_matter().is_null());
    assert_eq!(parsed_data.get_content(), markdown);
}

#[test]
fn testWithVeryLargeFrontMatter() {
    let value = "a".repeat(1_100_000);
    let markdown = format!("---\ntitle: \"{value}\"\n---\n\nbody");

    let parsed_data = symfony_parser().parse(&markdown).unwrap();

    let mut expected = PhpArray::new();
    expected.insert("title", Value::from(value.as_str()));
    assert_eq!(parsed_data.get_front_matter(), Value::Array(expected));
    assert_eq!(parsed_data.get_content(), "body");
}

/// The anonymous data parser of the test: the front matter as it is.
#[derive(Debug)]
struct VerbatimDataParser;

impl FrontMatterDataParserInterface for VerbatimDataParser {
    fn parse(&self, front_matter: &str) -> Result<Value> {
        Ok(Value::from(front_matter))
    }
}

/// `provideDelimiterEdgeCases()`.
fn provide_delimiter_edge_cases() -> Vec<String> {
    let newlines = ["\n", "\r\n", "\r", "\u{b}", "\u{c}"];
    let mut cases = Vec::new();
    for a in newlines {
        for b in newlines {
            cases.push(format!("---{a}a{b}---{a}body"));
            cases.push(format!("---{a}{b}---{b}body"));
            cases.push(format!("---{a}a{b}---"));
        }

        cases.push(format!("---{a}"));
    }

    cases.extend(
        [
            "---\n---\nbody",
            "---\n\n---\nbody",
            "---\r\n---\r\nbody",
            "---\na\n----\nb\n---\n\n\nbody",
            "---\na---\nb\n---\nbody",
            "---\na\n---b\n---\nbody",
            "--\na\n---\nbody",
            "---a\nb\n---\nbody",
            " ---\na\n---\nbody",
            "---\na\n---",
            "---",
            "",
            "---\nÅ---\nbody",
            "---\nÅ---\nb\n---\nbody",
            "---\nÅ\n---\n\nÅ",
            "---\na\u{85}---\nbody",
            "---\n---",
            "---\n---\nb\n---\nbody",
            "---\n----\nbody",
            "--- \na\n---\t\nbody",
            "--- \t\r\na\r\n--- \t\r\nbody",
            "---\na\n--- ",
            "--- \n---\nbody",
            "---\n--- \nbody",
            "---\na\n--- b\n---\nbody",
            "--- a\nb\n---\nbody",
            "--- ---\na\n---\nbody",
            "---\u{a0}\na\n---\nbody",
            "--- ",
        ]
        .map(str::to_owned),
    );
    cases
}

/// The scanner must find the delimiters exactly where
/// `/\A---[ \t]*\R(?:.*?\R)??---[ \t]*(?:\R|\z)/s` would if `\R` excluded
/// U+0085.
#[test]
fn testDelimitersAreFoundWhereTheEquivalentRegexFindsThem() {
    for markdown in provide_delimiter_edge_cases() {
        let matched = preg::captures(
            "/\\A---[ \\t]*(?!\\x85)\\R(?:.*?(?!\\x85)\\R)??---[ \\t]*(?:(?!\\x85)\\R|\\z)/su",
            &markdown,
        )
        .unwrap()
        .and_then(|matches| matches.into_iter().next().flatten());
        let (expected_front_matter, expected_content) = matched.map_or_else(
            || (Value::Null, markdown.clone()),
            |matched| {
                (
                    Value::from(preg::replace("/---[ \\t]*\\R?$/", "", &matched).unwrap()),
                    preg::replace("/\\A\\R+/", "", &markdown[matched.len()..]).unwrap(),
                )
            },
        );

        let parsed_data = FrontMatterParser::new(Rc::new(VerbatimDataParser))
            .parse(&markdown)
            .unwrap();

        assert_eq!(
            parsed_data.get_front_matter(),
            expected_front_matter,
            "{markdown:?}"
        );
        assert_eq!(parsed_data.get_content(), expected_content, "{markdown:?}");
    }
}

#[test]
fn testDelimiterInTheMiddleOfALineDoesNotCloseFrontMatter() {
    // provideDelimitersAfterMultibyteCharacters(): the last byte of these
    // letters is \x85
    for markdown in ["---\na: х---\n", "---\na: х---", "---\na: Å---\nbody"] {
        let parsed_data = symfony_parser().parse(markdown).unwrap();

        assert!(parsed_data.get_front_matter().is_null(), "{markdown}");
        assert_eq!(parsed_data.get_content(), markdown);
    }
}

#[test]
fn testMultibyteCharactersAreNotCountedAsNewlines() {
    let parsed_data = symfony_parser()
        .parse("---\ntitle: хх\nname: Å\nsize: ⅓\n---\n\n# H")
        .unwrap();

    assert_eq!(
        parsed_data.get_front_matter(),
        json(r#"{"title": "хх", "name": "Å", "size": "⅓"}"#)
    );
    assert_eq!(parsed_data.get_lines(), [(7, "# H")]);
}

#[rstest]
#[case::front_matter("---\ntitle: Hello\n---\n\n# H", json(r#"{"title": "Hello"}"#), "# H")]
#[case::front_matter_with_windows_line_endings(
    "---\r\ntitle: Hello\r\n---\r\n\r\n# H",
    json(r#"{"title": "Hello"}"#),
    "# H"
)]
#[case::no_front_matter("# H", Value::Null, "# H")]
#[case::nothing_else("", Value::Null, "")]
fn testLeadingByteOrderMarkIsIgnored(
    #[case] markdown: &str,
    #[case] expected_front_matter: Value,
    #[case] expected_content: &str,
) {
    let parsed_data = symfony_parser()
        .parse(&format!("\u{feff}{markdown}"))
        .unwrap();

    assert_eq!(parsed_data.get_front_matter(), expected_front_matter);
    assert_eq!(parsed_data.get_content(), expected_content);
}

#[rstest]
#[case::spaces_after_the_opening_delimiter("---  \ntitle: Hello\n---\n\n# H")]
#[case::spaces_after_the_closing_delimiter("---\ntitle: Hello\n---  \n\n# H")]
#[case::tabs_after_both_delimiters("---\t\ntitle: Hello\n---\t\n\n# H")]
#[case::windows_line_endings("--- \r\ntitle: Hello\r\n--- \r\n\r\n# H")]
fn testWhitespaceMayFollowTheDelimiters(#[case] markdown: &str) {
    let parsed_data = symfony_parser().parse(markdown).unwrap();

    assert_eq!(
        parsed_data.get_front_matter(),
        json(r#"{"title": "Hello"}"#)
    );
    assert_eq!(parsed_data.get_lines(), [(5, "# H")]);
}

#[test]
fn testWhitespaceMayFollowTheClosingDelimiterAtTheEndOfTheDocument() {
    let parsed_data = symfony_parser().parse("---\ntitle: Hello\n--- \t").unwrap();

    assert_eq!(
        parsed_data.get_front_matter(),
        json(r#"{"title": "Hello"}"#)
    );
    assert_eq!(parsed_data.get_content(), "");
}

#[rstest]
#[case::followed_by_content("---\n---\n\n# H", &[(4, "# H")])]
#[case::followed_by_a_thematic_break(
    "---\n---\n\n# H\n\n---\n\nbody",
    &[(4, "# H"), (5, ""), (6, "---"), (7, ""), (8, "body")]
)]
#[case::windows_line_endings("---\r\n---\r\n\r\n# H", &[(4, "# H")])]
#[case::spaces_and_tabs_after_the_delimiters("--- \n---\t\n\n# H", &[(4, "# H")])]
#[case::nothing_else("---\n---\n", &[])]
#[case::no_newline_at_the_end("---\n---", &[])]
fn testFrontMatterMayBeEmpty(#[case] markdown: &str, #[case] expected_lines: &[(i64, &str)]) {
    let parsed_data = symfony_parser().parse(markdown).unwrap();

    assert!(parsed_data.get_front_matter().is_null());
    assert_eq!(parsed_data.get_lines(), expected_lines);
}
