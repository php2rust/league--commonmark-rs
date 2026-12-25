//! Upstream: league/commonmark tests/unit/Util/XmlTest.php

use php2rs_league_commonmark::util::xml;
use rstest::rstest;

#[rstest]
#[case("foo", "foo")]
#[case("&copy;", "&amp;copy;")]
#[case("<script>", "&lt;script&gt;")]
#[case("&#x0000;", "&amp;#x0000;")]
fn testEscape(#[case] input: &str, #[case] expected: &str) {
    assert_eq!(xml::escape(input), expected);
}
