//! Upstream: league/commonmark tests/functional/HtmlInputTest.php

use crate::support::{common_mark_converter, convert, read_data, trim};

fn check(config: &str, expected_file: &str) {
    let input = read_data("functional/html_input/input.md");
    let expected_output = read_data(&format!("functional/html_input/{expected_file}"));

    let converter = common_mark_converter(config);
    let actual_output = convert(&converter, &input);

    assert_eq!(trim(&expected_output), trim(&actual_output));
}

#[test]
fn testDefaultConfig() {
    check("[]", "unsafe_output.html");
}

#[test]
fn testAllowHtmlInputConfig() {
    check(r#"{"html_input": "allow"}"#, "unsafe_output.html");
}

#[test]
fn testEscapeHtmlInputConfig() {
    check(r#"{"html_input": "escape"}"#, "escaped_output.html");
}

#[test]
fn testStripHtmlInputConfig() {
    check(r#"{"html_input": "strip"}"#, "safe_output.html");
}
