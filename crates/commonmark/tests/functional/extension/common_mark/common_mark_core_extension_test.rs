//! Upstream: league/commonmark tests/functional/Extension/CommonMark/CommonMarkCoreExtensionTest.php

use php2rs_league_commonmark::converter::CommonMarkConverter;
use rstest::rstest;

use crate::support::json_array;

#[rstest]
#[case::em_default("*Emphasis*", "{}", "<p><em>Emphasis</em></p>\n")]
#[case::strong_default("**Strong**", "{}", "<p><strong>Strong</strong></p>\n")]
#[case::underscore_em_default("_Emphasis_", "{}", "<p><em>Emphasis</em></p>\n")]
#[case::underscore_strong_default("__Strong__", "{}", "<p><strong>Strong</strong></p>\n")]
#[case::em_enabled(
    "*Emphasis*",
    r#"{"commonmark": {"enable_em": true}}"#,
    "<p><em>Emphasis</em></p>\n"
)]
#[case::strong_enabled(
    "**Strong**",
    r#"{"commonmark": {"enable_strong": true}}"#,
    "<p><strong>Strong</strong></p>\n"
)]
#[case::underscore_em_enabled(
    "_Emphasis_",
    r#"{"commonmark": {"use_underscore": true}}"#,
    "<p><em>Emphasis</em></p>\n"
)]
#[case::underscore_strong_enabled(
    "__Strong__",
    r#"{"commonmark": {"use_underscore": true}}"#,
    "<p><strong>Strong</strong></p>\n"
)]
#[case::em_disabled(
    "*Emphasis*",
    r#"{"commonmark": {"enable_em": false}}"#,
    "<p>*Emphasis*</p>\n"
)]
#[case::strong_disabled(
    "**Strong**",
    r#"{"commonmark": {"enable_strong": false}}"#,
    "<p>**Strong**</p>\n"
)]
#[case::underscore_em_disabled(
    "_Emphasis_",
    r#"{"commonmark": {"use_underscore": false}}"#,
    "<p>_Emphasis_</p>\n"
)]
#[case::underscore_strong_disabled(
    "__Strong__",
    r#"{"commonmark": {"use_underscore": false}}"#,
    "<p>__Strong__</p>\n"
)]
fn testConfiguration(#[case] markdown: &str, #[case] config: &str, #[case] expected: &str) {
    let converter = CommonMarkConverter::new(&json_array(config)).unwrap();

    assert_eq!(converter.convert(markdown).unwrap().to_string(), expected);
}

#[rstest]
#[case::space(" ", true)]
#[case::tab("\t", true)]
#[case::form_feed("\u{c}", true)]
#[case::no_break_space("\u{a0}", true)]
#[case::ideographic_space("\u{3000}", true)]
#[case::vertical_tab("\u{b}", false)]
#[case::next_line("\u{85}", false)]
#[case::line_separator("\u{2028}", false)]
#[case::paragraph_separator("\u{2029}", false)]
fn testOnlyUnicodeWhitespaceFromTheSpecAllowsUnderscoreToOpenEmphasis(
    #[case] character: &str,
    #[case] is_whitespace: bool,
) {
    let converter = CommonMarkConverter::new(&json_array("{}")).unwrap();

    let expected = if is_whitespace {
        format!("<p>x{character}<em>a</em></p>\n")
    } else {
        format!("<p>x{character}_a_</p>\n")
    };
    assert_eq!(
        converter
            .convert(format!("x{character}_a_"))
            .unwrap()
            .to_string(),
        expected
    );
}

#[rstest]
#[case::end_of_paragraph("a \u{c}", "<p>a</p>\n")]
#[case::last_line_of_paragraph("a\n\u{c}", "<p>a</p>\n")]
#[case::after_a_hard_line_break("a  \n\u{c}", "<p>a</p>\n")]
#[case::mixed_with_other_whitespace("a\u{c} \u{c}\t", "<p>a</p>\n")]
#[case::heading("# a \u{c}", "<h1>a</h1>\n")]
#[case::start_and_middle_are_kept_as_in_cmark("\u{c}a\u{c}b", "<p>\u{c}a\u{c}b</p>\n")]
fn testTrailingFormFeedsAreTrimmed(#[case] markdown: &str, #[case] expected: &str) {
    let converter = CommonMarkConverter::new(&json_array("{}")).unwrap();

    assert_eq!(converter.convert(markdown).unwrap().to_string(), expected);
}

#[rstest]
#[case::_334_three_byte_characters_1002_bytes("中", 334, true)]
#[case::_501_two_byte_characters_1002_bytes("é", 501, true)]
#[case::_251_four_byte_characters_1004_bytes("😀", 251, true)]
#[case::_999_three_byte_characters_max_length("中", 999, true)]
#[case::_1000_three_byte_characters_over_max_length("中", 1000, false)]
fn testMultibyteFullReferenceLinkLabels(
    #[case] character: &str,
    #[case] length: usize,
    #[case] should_link: bool,
) {
    let converter = CommonMarkConverter::new(&json_array("{}")).unwrap();
    let label = character.repeat(length);

    for (url, text, linked) in [
        ("/url", "[text]", "<a href=\"/url\">text</a>"),
        ("/img.png", "![alt]", "<img src=\"/img.png\" alt=\"alt\" />"),
    ] {
        let expected = if should_link {
            format!("<p>{linked}</p>\n")
        } else {
            format!("<p>[{label}]: {url}</p>\n<p>{text}[{label}]</p>\n")
        };
        assert_eq!(
            expected,
            converter
                .convert(format!("[{label}]: {url}\n\n{text}[{label}]"))
                .unwrap()
                .to_string()
        );
    }
}
