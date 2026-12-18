//! Upstream: league/commonmark tests/functional/Extension/NormalizeHeadings/NormalizeHeadingsExtensionTest.php

use commonmark::converter::MarkdownConverter;
use commonmark::environment::Environment;
use commonmark::extension::common_mark::CommonMarkCoreExtension;
use commonmark::extension::normalize_headings::NormalizeHeadingsExtension;
use commonmark::share;
use php_value::PhpArray;

use crate::functional::extension::table::{local_data, strip_front_matter};
use crate::support::json_array;

/// `createConverter($config)`.
fn create_converter(config: &PhpArray) -> MarkdownConverter {
    let environment = Environment::new(config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(NormalizeHeadingsExtension))
        .unwrap();
    MarkdownConverter::new(environment)
}

/// The YAML front matter of the fixtures, as JSON.
fn front_matter(test_name: &str) -> &'static str {
    match test_name {
        "clamps-levels" => r#"{"normalize_headings": {"min_level": 2, "max_level": 4}}"#,
        "clamps-setext-and-atx" => r#"{"normalize_headings": {"min_level": 2, "max_level": 3}}"#,
        "rebases-deep-document-to-min-level" => {
            r#"{"normalize_headings": {"rebase_to_min_level": true}}"#
        }
        "rebases-to-min-level" => {
            r#"{"normalize_headings": {"min_level": 2, "rebase_to_min_level": true}}"#
        }
        _ => "[]",
    }
}

/// `testWithLocalData()` for each `*.md` of the `md` directory.
#[test]
fn testWithLocalData() {
    let tests = local_data("functional/extension/normalize_headings/md", ".html");
    assert_eq!(tests.len(), 6);

    let failures: Vec<String> = tests
        .iter()
        .filter_map(|(test_name, input, html)| {
            let (has_front_matter, markdown) = strip_front_matter(input);
            assert_eq!(has_front_matter, front_matter(test_name) != "[]", "{test_name}");
            let converter = create_converter(&json_array(front_matter(test_name)));
            let actual_result = converter.convert(markdown).unwrap().to_string();
            (&actual_result != html).then(|| {
                format!(
                    "Unexpected result for \"{test_name}\" test\n=== markdown ===============\n{markdown}\n=== expected ===============\n{html}\n=== got ====================\n{actual_result}"
                )
            })
        })
        .collect();

    assert_eq!(failures, Vec::<String>::new());
}

#[test]
fn testThrowsExceptionWhenMinLevelExceedsMaxLevel() {
    let Err(e) = create_converter(&json_array(
        r#"{"normalize_headings": {"min_level": 4, "max_level": 2}}"#,
    ))
    .convert("# This should fail") else {
        panic!("expected an InvalidConfigurationException");
    };
    assert!(
        e.is_instance_of("League\\Config\\Exception\\InvalidConfigurationException"),
        "{e}"
    );
}
