//! Upstream: league/commonmark tests/functional/MaxDelimitersPerLineTest.php

use rstest::rstest;

use crate::support::{common_mark_converter, convert, trim};

#[rstest]
#[case::_0("*a* **b *c* b**", 6, "<p><em>a</em> **b <em>c</em> b**</p>")]
#[case::_1(
    "*a* **b *c* b**",
    8,
    "<p><em>a</em> <strong>b <em>c</em> b</strong></p>"
)]
#[case::_2("*a* **b *c **d** c* b**", 0, "<p>*a* **b *c **d** c* b**</p>")]
#[case::_3("*a* **b *c **d** c* b**", 1, "<p>*a* **b *c **d** c* b**</p>")]
#[case::_4("*a* **b *c **d** c* b**", 2, "<p><em>a</em> **b *c **d** c* b**</p>")]
#[case::_5("*a* **b *c **d** c* b**", 3, "<p><em>a</em> **b *c **d** c* b**</p>")]
#[case::_6("*a* **b *c **d** c* b**", 8, "<p><em>a</em> **b *c **d** c* b**</p>")]
#[case::_7(
    "*a* **b *c **d** c* b**",
    9,
    "<p><em>a</em> **b *c <strong>d</strong> c* b**</p>"
)]
#[case::_8(
    "*a* **b *c **d** c* b**",
    10,
    "<p><em>a</em> **b <em>c <strong>d</strong> c</em> b**</p>"
)]
#[case::_9(
    "*a* **b *c **d** c* b**",
    11,
    "<p><em>a</em> **b <em>c <strong>d</strong> c</em> b**</p>"
)]
#[case::_10(
    "*a* **b *c **d** c* b**",
    12,
    "<p><em>a</em> <strong>b <em>c <strong>d</strong> c</em> b</strong></p>"
)]
#[case::_11(
    "*a* **b *c **d** c* b**",
    100,
    "<p><em>a</em> <strong>b <em>c <strong>d</strong> c</em> b</strong></p>"
)]
#[case::_14("__________x__________ *a*", 12, "<p>__________x__________ *a*</p>")]
#[case::_15(
    "[text](https://example.com)",
    0,
    "<p><a href=\"https://example.com\">text</a></p>"
)]
#[case::_16(
    "![alt](https://example.com/x.png)",
    0,
    "<p><img src=\"https://example.com/x.png\" alt=\"alt\" /></p>"
)]
fn testIt(#[case] input: &str, #[case] max_delims_per_line: i64, #[case] expected_output: &str) {
    let converter = common_mark_converter(&format!(
        r#"{{"max_delimiters_per_line": {max_delims_per_line}}}"#
    ));

    assert_eq!(expected_output, trim(&convert(&converter, input)));
}

/// Cases 12 and 13: long runs can't be used to produce deeply-nested
/// emphasis beyond the limit.
#[rstest]
#[case::_12(399, false)]
#[case::_13(400, true)]
fn testIt_long_runs(#[case] max_delims_per_line: i64, #[case] nested: bool) {
    let run = "_".repeat(200);
    let input = format!("{run}.{run}");
    let expected_output = if nested {
        format!(
            "<p>{}.{}</p>",
            "<strong>".repeat(100),
            "</strong>".repeat(100)
        )
    } else {
        format!("<p>{run}.{run}</p>")
    };
    let converter = common_mark_converter(&format!(
        r#"{{"max_delimiters_per_line": {max_delims_per_line}}}"#
    ));

    assert_eq!(expected_output, trim(&convert(&converter, &input)));
}
