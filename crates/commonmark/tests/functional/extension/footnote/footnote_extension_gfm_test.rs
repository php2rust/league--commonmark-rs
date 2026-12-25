//! Upstream: league/commonmark tests/functional/Extension/Footnote/FootnoteExtensionGFMTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::footnote::FootnoteExtension;
use php2rs_league_commonmark::extension::github_flavored_markdown::GithubFlavoredMarkdownExtension;
use php2rs_league_commonmark::share;

use super::super::table::{local_data, strip_front_matter};
use crate::support::{convert, json_array};

/// `createConverter($config)`.
fn create_converter(config: &PhpArray) -> MarkdownConverter {
    let environment = Environment::new(config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(GithubFlavoredMarkdownExtension))
        .unwrap();
    environment.add_extension(share(FootnoteExtension)).unwrap();
    MarkdownConverter::new(environment)
}

/// The YAML front matter of the fixtures, as JSON (only
/// `anonymous-repeated-label-not-unique.md` has one).
fn front_matter(test_name: &str) -> &'static str {
    match test_name {
        "anonymous-repeated-label-not-unique" => r#"{"slug_normalizer": {"unique": false}}"#,
        _ => "[]",
    }
}

/// `testWithLocalData()` for each `*.md` of the `md` directory.
#[test]
fn testWithLocalData() {
    let tests = local_data("functional/extension/footnote/md", ".html");
    assert_eq!(tests.len(), 27);

    let failures: Vec<String> = tests
        .iter()
        .filter_map(|(test_name, input, html)| {
            let (has_front_matter, markdown) = strip_front_matter(input);
            assert_eq!(has_front_matter, front_matter(test_name) != "[]");
            let converter = create_converter(&json_array(front_matter(test_name)));
            let actual_result = convert(&converter, markdown);
            (&actual_result != html).then(|| {
                format!(
                    "Unexpected result for \"{test_name}\" test\n=== markdown ===============\n{markdown}\n=== expected ===============\n{html}\n=== got ====================\n{actual_result}"
                )
            })
        })
        .collect();

    assert_eq!(failures, Vec::<String>::new());
}
