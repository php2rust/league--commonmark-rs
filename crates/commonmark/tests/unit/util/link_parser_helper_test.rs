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

#[rstest]
#[case("[link](http://example.com)", 6)]
#[case(r"[\]: test", 0)]
fn testParseLinkLabel(#[case] input: &str, #[case] expected: i64) {
    let mut cursor = Cursor::new(input);
    assert_eq!(
        link_parser_helper::parse_link_label(&mut cursor).unwrap(),
        expected
    );
}
