//! Upstream: league/commonmark tests/functional/Extension/Table/TableMarkdownTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::table::{Table, TableExtension};
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParser;
use php2rs_league_commonmark::share;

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
    assert_eq!(tests.len(), 26);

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

/// `getBodyRows($html)`: the text of the `<td>` cells of each row that has
/// them.
fn get_body_rows(html: &str) -> Vec<Vec<&str>> {
    html.split("<tr>\n")
        .skip(1)
        .filter_map(|row| row.split_once("</tr>").map(|(row, _)| row))
        .map(|row| {
            row.lines()
                .filter_map(|line| line.strip_prefix("<td>")?.strip_suffix("</td>"))
                .collect::<Vec<_>>()
        })
        .filter(|cells| !cells.is_empty())
        .collect()
}

fn converter_with_limit(max_autocompleted_cells: i64) -> MarkdownConverter {
    create_converter(&json_array(&format!(
        r#"{{"table": {{"max_autocompleted_cells": {max_autocompleted_cells}}}}}"#
    )))
}

#[test]
fn testAutocompletedCellLimitIsSharedByAllTablesInTheDocument() {
    // The first table uses two of the three cells, leaving one for the table inside the block quote
    let html = convert(
        &converter_with_limit(3),
        "a|b|c\n-|-|-\n1\n\n> a|b|c\n> -|-|-\n> 2\n> 3|4|5\n\na|b\n-|-\n6\n7|8\n",
    );

    assert_eq!(
        get_body_rows(&html),
        [
            vec!["1", "", ""],
            vec!["2", ""],
            vec!["3", "4", "5"],
            vec!["6"],
            vec!["7", "8"],
        ]
    );
}

#[test]
fn testAutocompletedCellLimitStartsOverForEachDocument() {
    let converter = converter_with_limit(1);
    let markdown = "a|b\n-|-\n1\n2\n";

    for _ in 0..2 {
        let html = convert(&converter, markdown);
        assert_eq!(get_body_rows(&html), [vec!["1", ""], vec!["2"]]);
    }
}

#[test]
fn testNoCellsAreAutocompletedWhenTheLimitIsZero() {
    let html = convert(&converter_with_limit(0), "a|b\n-|-\n1\n2|3\n");

    assert_eq!(get_body_rows(&html), [vec!["1"], vec!["2", "3"]]);
}
