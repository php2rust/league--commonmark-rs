//! Upstream: league/commonmark tests/functional/Extension/TableOfContents/TableOfContentsXmlTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::heading_permalink::HeadingPermalinkExtension;
use php2rs_league_commonmark::extension::table_of_contents::TableOfContentsExtension;
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::xml::MarkdownToXmlConverter;

use super::super::table::{local_data, strip_front_matter};
use super::front_matter;
use crate::support::json_array;

/// `createConverter($config)`.
fn create_converter(config: &PhpArray) -> MarkdownToXmlConverter {
    let environment = Environment::new(config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(HeadingPermalinkExtension))
        .unwrap();
    environment
        .add_extension(share(TableOfContentsExtension))
        .unwrap();
    MarkdownToXmlConverter::new(environment)
}

/// `testWithLocalData()` for each `*.md` of the `xml` directory.
#[test]
fn testWithLocalData() {
    let tests = local_data("functional/extension/table_of_contents/xml", ".xml");
    assert_eq!(tests.len(), 18);

    let failures: Vec<String> = tests
        .iter()
        .filter_map(|(test_name, input, xml)| {
            let (has_front_matter, markdown) = strip_front_matter(input);
            assert_eq!(has_front_matter, front_matter(test_name) != "[]", "{test_name}");
            let actual_result = create_converter(&json_array(front_matter(test_name)))
                .convert(markdown)
                .unwrap()
                .to_string();
            (&actual_result != xml).then(|| {
                format!(
                    "Unexpected result for \"{test_name}\" test\n=== markdown ===============\n{markdown}\n=== expected ===============\n{xml}\n=== got ====================\n{actual_result}"
                )
            })
        })
        .collect();

    assert_eq!(failures, Vec::<String>::new());
}
