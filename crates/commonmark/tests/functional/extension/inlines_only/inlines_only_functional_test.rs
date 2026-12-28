//! Upstream: league/commonmark tests/functional/Extension/InlinesOnly/InlinesOnlyFunctionalTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::inlines_only::InlinesOnlyExtension;
use php2rs_league_commonmark::share;

use crate::support::{convert, json_array, read_data, trim};

/// `setUp()`.
fn converter() -> MarkdownConverter {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(InlinesOnlyExtension))
        .unwrap();
    MarkdownConverter::new(environment)
}

#[test]
fn testExample() {
    // dataProvider()
    let markdown = read_data("functional/extension/inlines_only/inlines.md");
    let html = read_data("functional/extension/inlines_only/inlines.html");

    let actual_result = convert(&converter(), &markdown);

    assert_eq!(
        html, actual_result,
        "Unexpected result\n=== markdown ===============\n{markdown}\n=== expected ===============\n{html}\n=== got ====================\n{actual_result}"
    );
}

/// `InlinesOnlyExtension` reuses the shared 'commonmark' config schema, so the
/// option must be accepted even though it renders no lists.
///
/// See <https://github.com/thephpleague/commonmark/issues/1015>.
#[test]
fn testUnorderedListMarkersConfigIsAccepted() {
    let environment = Environment::new(&json_array(
        r#"{"commonmark": {"unordered_list_markers": ["*"]}}"#,
    ))
    .unwrap();
    environment
        .add_extension(share(InlinesOnlyExtension))
        .unwrap();
    let converter = MarkdownConverter::new(environment.clone());

    assert_eq!(
        environment
            .get_configuration()
            .get("commonmark/unordered_list_markers")
            .unwrap(),
        Value::Array(PhpArray::list([Value::from("*")]))
    );
    assert_eq!(trim(&convert(&converter, "*foo*")), "<em>foo</em>");
}
