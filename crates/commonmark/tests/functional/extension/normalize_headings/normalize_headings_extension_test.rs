//! Upstream: league/commonmark tests/functional/Extension/NormalizeHeadings/NormalizeHeadingsExtensionTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::heading_permalink::HeadingPermalinkExtension;
use php2rs_league_commonmark::extension::normalize_headings::NormalizeHeadingsExtension;
use php2rs_league_commonmark::extension::table_of_contents::TableOfContentsExtension;
use php2rs_league_commonmark::share;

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
fn testRunsBeforeTableOfContentsAndHeadingPermalinks() {
    let environment = Environment::new(&json_array(
        r#"{
            "normalize_headings": {"min_level": 2, "max_level": 2},
            "table_of_contents": {"min_heading_level": 2, "max_heading_level": 2},
            "heading_permalink": {"min_heading_level": 2, "max_heading_level": 2}
        }"#,
    ))
    .unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(NormalizeHeadingsExtension))
        .unwrap();
    environment
        .add_extension(share(HeadingPermalinkExtension))
        .unwrap();
    environment
        .add_extension(share(TableOfContentsExtension))
        .unwrap();

    let converter = MarkdownConverter::new(environment);

    let input = "# Clamped Heading";
    let expected = "<ul class=\"table-of-contents\">
<li><a href=\"#content-clamped-heading\">Clamped Heading</a></li>
</ul>
<h2><a id=\"content-clamped-heading\" href=\"#content-clamped-heading\" class=\"heading-permalink\" aria-hidden=\"true\" tabindex=\"-1\" title=\"Permalink\">¶</a>Clamped Heading</h2>";

    assert_eq!(
        expected,
        converter.convert(input).unwrap().to_string().trim()
    );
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
