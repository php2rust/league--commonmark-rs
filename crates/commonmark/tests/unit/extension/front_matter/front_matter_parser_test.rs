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
        ]
        .map(str::to_owned),
    );
    cases
}

/// The scanner must find the delimiters exactly where
/// `/\A---\R.*?\R---(?:\R|\z)/s` would if `\R` excluded U+0085.
#[test]
fn testDelimitersAreFoundWhereTheEquivalentRegexFindsThem() {
    for markdown in provide_delimiter_edge_cases() {
        let matched = preg::captures(
            "/\\A---(?!\\x85)\\R.*?(?!\\x85)\\R---(?:(?!\\x85)\\R|\\z)/su",
            &markdown,
        )
        .unwrap()
        .and_then(|matches| matches.into_iter().next().flatten());
        let (expected_front_matter, expected_content) = matched.map_or_else(
            || (Value::Null, markdown.clone()),
            |matched| {
                (
                    Value::from(preg::replace("/---\\R?$/", "", &matched).unwrap()),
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
