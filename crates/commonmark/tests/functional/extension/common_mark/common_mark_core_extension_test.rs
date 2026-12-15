//! Upstream: league/commonmark tests/functional/Extension/CommonMark/CommonMarkCoreExtensionTest.php

use commonmark::converter::CommonMarkConverter;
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
