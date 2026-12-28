//! Upstream: league/commonmark tests/unit/Util/LinkParserHelperTest.php

use php2rs_league_commonmark::parser::Cursor;
use php2rs_league_commonmark::util::link_parser_helper;
use rstest::rstest;

#[rstest]
#[case("www.google.com", "www.google.com")]
#[case("<www.google.com>", "www.google.com")]
#[case("<www.google.com> is great", "www.google.com")]
// Regression test for https://github.com/thephpleague/commonmark/issues/403
#[case(r"\b\", "%5Cb%5C")]
fn testParseLinkDestination(#[case] input: &str, #[case] expected: &str) {
    let mut cursor = Cursor::new(input);
    assert_eq!(
        link_parser_helper::parse_link_destination(&mut cursor)
            .unwrap()
            .as_deref(),
        Some(expected)
    );
}

/// `dataProviderForTestParseLinkLabel()`.
fn data_provider_for_test_parse_link_label() -> Vec<(String, i64)> {
    let mut data: Vec<(String, i64)> = [
        ("[link](http://example.com)", 6),
        ("[]", 2),
        ("foo", 0),
        ("[\\]: test", 0),
        ("[foo\\]", 0),
        ("[foo\\\\]", 7),
        ("[foo\\]]", 7),
        ("[foo\\\\\\]]", 9),
        ("[foo\\\nbar]", 10),
        ("[foo\\\n]", 7),
        ("[foo\\\\\nbar]", 11),
        ("[foo\\\n[bar]]", 0),
        ("[foo\\\n\\[bar\\]]", 14),
        ("[foo\\ébar]", 10),
    ]
    .map(|(input, expected)| (input.to_owned(), expected))
    .into();
    data.extend(
        [
            ("a", 999, "", 1001),
            ("a", 1000, "", 0),
            ("\\\\", 499, "a", 1001),
            ("\\\\", 500, "", 0),
            ("é", 501, "", 503),
            ("中", 334, "", 336),
            ("中", 999, "", 1001),
            ("中", 1000, "", 0),
        ]
        .map(|(text, times, end, expected)| (format!("[{}{end}]", text.repeat(times)), expected)),
    );
    data
}

#[test]
fn testParseLinkLabel() {
    for (input, expected) in data_provider_for_test_parse_link_label() {
        let mut cursor = Cursor::new(&input);
        assert_eq!(
            link_parser_helper::parse_link_label(&mut cursor).unwrap(),
            expected,
            "{input}"
        );
        assert_eq!(cursor.get_position(), expected, "{input}");
    }
}

#[rstest]
#[case("foo", "[bar] baz", 5)]
#[case("foo", "bar [baz]", 0)]
#[case("foo", "[bar", 0)]
#[case("é中😀", "[bar] baz", 5)]
#[case("é中😀", "[é\\中\\\n😀] baz", 8)]
#[case("é中😀", "中[bar]", 0)]
#[case("é中😀", &format!("[{}] baz", "中".repeat(999)), 1001)]
#[case("é中😀", &format!("[{}] baz", "中".repeat(1000)), 0)]
fn testParseLinkLabelInMiddleOfLine(
    #[case] before: &str,
    #[case] input: &str,
    #[case] expected: i64,
) {
    let mut cursor = Cursor::new(&format!("{before}{input}"));
    let start = i64::try_from(before.chars().count()).unwrap();
    cursor.advance_by(start, false);

    assert_eq!(
        link_parser_helper::parse_link_label(&mut cursor).unwrap(),
        expected
    );
    assert_eq!(cursor.get_position(), start + expected);
}
