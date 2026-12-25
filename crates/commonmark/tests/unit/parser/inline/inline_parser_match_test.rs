//! Upstream: league/commonmark tests/unit/Parser/Inline/InlineParserMatchTest.php

use php2rs_league_commonmark::parser::inline::InlineParserMatch;
use rstest::rstest;

use crate::support::assert_error;

fn complex_example() -> InlineParserMatch {
    InlineParserMatch::join(&[
        InlineParserMatch::string("foo"),
        InlineParserMatch::one_of(&["bar", "baz"]),
        InlineParserMatch::regex(r"\d+"),
    ])
    .unwrap()
}

fn complex_example_case_sensitive_individually() -> InlineParserMatch {
    InlineParserMatch::join(&[
        InlineParserMatch::string("foo").case_sensitive(),
        InlineParserMatch::one_of(&["bar", "baz"]).case_sensitive(),
        InlineParserMatch::regex(r"\d+").case_sensitive(),
    ])
    .unwrap()
}

#[rstest]
#[case(InlineParserMatch::string("."), r"/\./i")]
#[case(InlineParserMatch::string("..."), r"/\.\.\./i")]
#[case(InlineParserMatch::string("foo"), "/foo/i")]
#[case(InlineParserMatch::string("foo").case_sensitive(), "/foo/")]
#[case(InlineParserMatch::string("🎉"), "/🎉/i")]
#[case(InlineParserMatch::string("/r/"), r"/\/r\//i")]
#[case(InlineParserMatch::one_of(&["foo", "bar"]), "/foo|bar/i")]
#[case(InlineParserMatch::one_of(&["foo", "bar"]).case_sensitive(), "/foo|bar/")]
#[case(InlineParserMatch::one_of(&["foo", ".", "[x]"]), r"/foo|\.|\[x\]/i")]
#[case(InlineParserMatch::regex(r"[\w-_]{3,}"), r"/[\w-_]{3,}/i")]
#[case(InlineParserMatch::regex(r"[\w-_]{3,}").case_sensitive(), r"/[\w-_]{3,}/")]
#[case(complex_example(), r"/(foo)(bar|baz)(\d+)/i")]
#[case(complex_example().case_sensitive().case_sensitive(), r"/(foo)(bar|baz)(\d+)/")]
#[case(
    complex_example_case_sensitive_individually(),
    r"/(foo)(bar|baz)(\d+)/"
)]
fn testGetRegex(#[case] definition: InlineParserMatch, #[case] expected_regex: &str) {
    assert_eq!(definition.get_regex(), expected_regex);
}

#[test]
fn testCannotMixCaseSensitivity() {
    assert_error(
        InlineParserMatch::join(&[
            InlineParserMatch::string("foo").case_sensitive(),
            InlineParserMatch::one_of(&["bar", "baz"]),
            InlineParserMatch::regex(r"\d+"),
        ]),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
