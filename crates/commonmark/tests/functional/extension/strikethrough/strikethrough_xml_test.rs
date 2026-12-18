//! Upstream: league/commonmark tests/functional/Extension/Strikethrough/StrikethroughXmlTest.php

use commonmark::environment::Environment;
use commonmark::extension::common_mark::CommonMarkCoreExtension;
use commonmark::extension::strikethrough::StrikethroughExtension;
use commonmark::share;
use commonmark::xml::MarkdownToXmlConverter;
use php_value::PhpArray;

use crate::functional::extension::table::local_data;

/// `createConverter($config)`.
fn create_converter(config: &PhpArray) -> MarkdownToXmlConverter {
    let environment = Environment::new(config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(StrikethroughExtension))
        .unwrap();
    MarkdownToXmlConverter::new(environment)
}

/// `testWithLocalData()` for each `*.md` of the `xml` directory (none has
/// front matter).
#[test]
fn testWithLocalData() {
    let tests = local_data("functional/extension/strikethrough/xml", ".xml");
    assert_eq!(tests.len(), 1);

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
