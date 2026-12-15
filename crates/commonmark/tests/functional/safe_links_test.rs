//! Upstream: league/commonmark tests/functional/SafeLinksTest.php

use crate::support::{common_mark_converter, convert, read_data, trim};

fn check(config: &str, expected_file: &str) {
    let input = read_data("functional/safe_links/input.md");
    let expected_output = read_data(&format!("functional/safe_links/{expected_file}"));

    let converter = common_mark_converter(config);
    let actual_output = convert(&converter, &input);

    assert_eq!(trim(&expected_output), trim(&actual_output));
}

#[test]
fn testDefaultConfig() {
    check("[]", "unsafe_output.html");
}

#[test]
fn testSafeConfig() {
    check(r#"{"allow_unsafe_links": false}"#, "safe_output.html");
}
