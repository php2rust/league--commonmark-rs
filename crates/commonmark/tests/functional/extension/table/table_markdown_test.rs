//! Upstream: league/commonmark tests/functional/Extension/Table/TableMarkdownTest.php

use commonmark::converter::MarkdownConverter;
use commonmark::environment::Environment;
use commonmark::extension::common_mark::CommonMarkCoreExtension;
use commonmark::extension::table::{Table, TableExtension};
use commonmark::parser::markdown_parser::MarkdownParser;
use commonmark::share;
use php_value::PhpArray;

use super::{local_data, strip_front_matter};
use crate::support::{convert, json_array};

/// `createConverter($config)`.
fn create_converter(config: &PhpArray) -> MarkdownConverter {
    let environment = Environment::new(config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(TableExtension)).unwrap();
    MarkdownConverter::new(environment)
}

/// The YAML front matter of the fixtures, as JSON (only `wrapped.md` has
/// one).
fn front_matter(test_name: &str) -> &'static str {
    match test_name {
        "wrapped" => {
            r#"{"table": {"wrap": {"enabled": true, "attributes": {"class": "table-responsive"}}}}"#
        }
        _ => "[]",
    }
}

/// `testWithLocalData()` for each `*.md` of the `md` directory.
#[test]
fn testWithLocalData() {
    let tests = local_data("functional/extension/table/md", ".html");
    assert_eq!(tests.len(), 24);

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

#[test]
fn testStartEndLinesProperlySet() {
    let markdown = "
## Tabelle

| Datum | Programm | Ort |
| --- | --- | --- |
| 22. Mai | Anreise | Eichberg |
| 23. Mai | Programm | Eichberg |";

    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(TableExtension)).unwrap();

    let mut parser = MarkdownParser::new(environment);
    let doc = parser.parse(markdown.as_bytes()).unwrap();

    let table = doc.last_child().unwrap();
    assert!(table.is::<Table>());
    assert_eq!(table.start_line(), Some(4));
    assert_eq!(table.end_line(), Some(7));
}
