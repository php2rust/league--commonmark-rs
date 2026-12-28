//! Upstream: league/commonmark tests/functional/Extension/Footnote/FootnoteExtensionXmlTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::footnote::FootnoteExtension;
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::xml::MarkdownToXmlConverter;

use super::super::table::local_data;

/// `createConverter($config)`.
fn create_converter(config: &PhpArray) -> MarkdownToXmlConverter {
    let environment = Environment::new(config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(FootnoteExtension)).unwrap();
    MarkdownToXmlConverter::new(environment)
}

/// `testWithLocalData()` for each `*.md` of the `xml` directory (none has
/// front matter).
#[test]
fn testWithLocalData() {
    let tests = local_data("functional/extension/footnote/xml", ".xml");
    assert_eq!(tests.len(), 11);

    let failures: Vec<String> = tests
        .iter()
        .filter_map(|(test_name, markdown, xml)| {
            let actual_result = create_converter(&PhpArray::new())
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
