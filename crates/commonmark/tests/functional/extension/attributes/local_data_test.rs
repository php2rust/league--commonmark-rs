//! Upstream: league/commonmark tests/functional/Extension/Attributes/LocalDataTest.php
//!
//! Upstream's environment has the `GithubFlavoredMarkdownExtension`, which
//! is not ported yet; of its extensions the fixtures only use tables, so
//! the `TableExtension` stands in for it.

use commonmark::converter::MarkdownConverter;
use commonmark::environment::Environment;
use commonmark::extension::attributes::AttributesExtension;
use commonmark::extension::common_mark::CommonMarkCoreExtension;
use commonmark::extension::table::TableExtension;
use commonmark::share;

use crate::functional::extension::table::{local_data, strip_front_matter};
use crate::support::{convert, json_array};

/// The front matter of each fixture, as JSON.
fn front_matter(test_name: &str) -> &'static str {
    match test_name {
        "allowlist" => r#"{"attributes": {"allow": ["id", "class", "align"]}}"#,
        "allowlist_without_class" => r#"{"attributes": {"allow": ["id"]}}"#,
        "unsafe_links_allowed" => r#"{"allow_unsafe_links": true}"#,
        "unsafe_links_blocked" => r#"{"allow_unsafe_links": false}"#,
        _ => "{}",
    }
}

#[test]
fn testWithLocalData() {
    let mut failed = Vec::new();
    for (test_name, input, html) in local_data("functional/extension/attributes", ".html") {
        let environment = Environment::new(&json_array(front_matter(&test_name))).unwrap();
        environment
            .add_extension(share(CommonMarkCoreExtension))
            .unwrap();
        environment.add_extension(share(TableExtension)).unwrap();
        environment
            .add_extension(share(AttributesExtension))
            .unwrap();
        let converter = MarkdownConverter::new(environment);
        let (_, markdown) = strip_front_matter(&input);
        let actual_result = convert(&converter, markdown);
        if actual_result != html {
            failed.push(format!(
                "Unexpected result for \"{test_name}\" test\n=== markdown ===============\n{markdown}\n=== expected ===============\n{html}\n=== got ====================\n{actual_result}"
            ));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}
