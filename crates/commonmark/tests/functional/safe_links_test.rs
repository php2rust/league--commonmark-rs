//! Upstream: league/commonmark tests/functional/SafeLinksTest.php

use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::attributes::AttributesExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::share;
use rstest::rstest;

use crate::support::{common_mark_converter, convert, json_array, read_data, trim};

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

#[rstest]
#[case::tab_within_scheme("java\tscript:alert(1)")]
#[case::line_feed_within_scheme("java\nscript:alert(1)")]
#[case::carriage_return_within_scheme("java\rscript:alert(1)")]
#[case::leading_control_character("\x01javascript:alert(1)")]
fn testObfuscatedUnsafeSchemesInAttributes(#[case] url: &str) {
    let environment = Environment::new(&json_array(r#"{"allow_unsafe_links": false}"#)).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(AttributesExtension))
        .unwrap();

    let converter = MarkdownConverter::new(environment);
    let actual_output = convert(
        &converter,
        &format!("[click me](javascript:alert(1)){{href=\"{url}\"}}"),
    );

    assert_eq!(trim(&actual_output), "<p><a>click me</a></p>");
}
