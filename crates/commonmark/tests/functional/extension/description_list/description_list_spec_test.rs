//! Upstream: league/commonmark tests/functional/Extension/DescriptionList/DescriptionListSpecTest.php

use php2rs_league_commonmark::util::spec_reader;

use super::description_list_regression_test::converter;
use crate::support::{convert, data_path};

#[test]
fn testSpecExample() {
    let converter = converter();
    let examples =
        spec_reader::read_file(&data_path("functional/extension/description_list/spec.txt"))
            .unwrap();
    assert_ne!(examples.len(), 0);

    let failures: Vec<String> = examples
        .iter()
        .filter_map(|(name, example)| {
            let actual_result = convert(&converter, &example.input);
            (actual_result != example.output).then(|| {
                format!(
                    "{name}\n=== markdown ===\n{}\n=== expected ===\n{}\n=== got ===\n{actual_result}",
                    example.input, example.output
                )
            })
        })
        .collect();

    assert_eq!(failures, Vec::<String>::new());
}
