//! Upstream: league/commonmark tests/functional/Extension/CommonMark/CommonMarkXmlTest.php

use std::fs;

use commonmark::environment::Environment;
use commonmark::extension::common_mark::CommonMarkCoreExtension;
use commonmark::share;
use commonmark::xml::MarkdownToXmlConverter;
use php_value::PhpArray;

use crate::support::data_path;

/// `createConverter($config)`.
fn create_converter(config: &PhpArray) -> MarkdownToXmlConverter {
    let environment = Environment::new(config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    MarkdownToXmlConverter::new(environment)
}

/// `testWithLocalData()` for each `*.md` of the `xml` directory (none of
/// them has front matter, so the config is `[]`).
#[test]
fn testWithLocalData() {
    let dir = data_path("functional/extension/common_mark/xml");
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|entry| {
            let name = entry.unwrap().file_name().into_string().unwrap();
            name.strip_suffix(".md").map(str::to_owned)
        })
        .collect();
    names.sort();
    assert_eq!(names.len(), 12);

    let failures: Vec<String> = names
        .iter()
        .filter_map(|test_name| {
            let markdown = fs::read_to_string(dir.join(format!("{test_name}.md"))).unwrap();
            let xml = fs::read_to_string(dir.join(format!("{test_name}.xml"))).unwrap();
            let actual_result = create_converter(&PhpArray::new())
                .convert(&markdown)
                .unwrap()
                .to_string();
            (actual_result != xml).then(|| {
                format!(
                    "Unexpected result for \"{test_name}\" test\n=== markdown ===============\n{markdown}\n=== expected ===============\n{xml}\n=== got ====================\n{actual_result}"
                )
            })
        })
        .collect();

    assert_eq!(failures, Vec::<String>::new());
}
