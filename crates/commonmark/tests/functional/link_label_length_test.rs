//! Upstream: league/commonmark tests/functional/LinkLabelLengthTest.php

use rstest::rstest;

use crate::support::{common_mark_converter, convert, trim};

const LIMIT: usize = 999;

/// `provideTestCases()`: input and expected output.
fn case(kind: &str, char: &str, over: bool) -> (String, String) {
    let label = char.repeat(if over { LIMIT + 1 } else { LIMIT });
    let definition = format!("[{label}]: /url\n\n");
    match (kind, over) {
        ("shortcut", false) => (
            format!("{definition}[{label}]"),
            format!("<p><a href=\"/url\">{label}</a></p>"),
        ),
        ("shortcut", true) => (
            format!("{definition}[{label}]"),
            format!("<p>[{label}]: /url</p>\n<p>[{label}]</p>"),
        ),
        ("collapsed", false) => (
            format!("{definition}[{label}][]"),
            format!("<p><a href=\"/url\">{label}</a></p>"),
        ),
        ("collapsed", true) => (
            format!("{definition}[{label}][]"),
            format!("<p>[{label}]: /url</p>\n<p>[{label}][]</p>"),
        ),
        ("full", false) => (
            format!("{definition}[text][{label}]"),
            "<p><a href=\"/url\">text</a></p>".to_owned(),
        ),
        _ => (
            format!("{definition}[text][{label}]"),
            format!("<p>[{label}]: /url</p>\n<p>[text][{label}]</p>"),
        ),
    }
}

#[rstest]
#[case::shortcut_ascii_at_the_limit("shortcut", "a", false)]
#[case::shortcut_ascii_over_the_limit("shortcut", "a", true)]
#[case::collapsed_ascii_at_the_limit("collapsed", "a", false)]
#[case::collapsed_ascii_over_the_limit("collapsed", "a", true)]
#[case::shortcut_multibyte_at_the_limit("shortcut", "é", false)]
#[case::shortcut_multibyte_over_the_limit("shortcut", "é", true)]
#[case::collapsed_multibyte_at_the_limit("collapsed", "é", false)]
#[case::collapsed_multibyte_over_the_limit("collapsed", "é", true)]
#[case::full_ascii_at_the_limit("full", "a", false)]
#[case::full_ascii_over_the_limit("full", "a", true)]
fn testLabelLengthBoundary(#[case] kind: &str, #[case] char: &str, #[case] over: bool) {
    let (input, expected_output) = case(kind, char, over);

    assert_eq!(
        expected_output,
        trim(&convert(&common_mark_converter("[]"), &input))
    );
}

#[test]
fn testWhitespaceIsCountedBeforeItIsCollapsed() {
    let converter = common_mark_converter("[]");

    let at_limit = format!("[a b]: /url\n\n[a{}b]", " ".repeat(LIMIT - 2));
    assert!(convert(&converter, &at_limit).contains("<a href=\"/url\">"));

    let too_long = format!("[a b]: /url\n\n[a{}b]", " ".repeat(LIMIT - 1));
    assert!(!convert(&converter, &too_long).contains("<a href=\"/url\">"));
}
