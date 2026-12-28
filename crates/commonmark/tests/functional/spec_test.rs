//! Upstream: league/commonmark tests/functional/SpecTest.php tests/functional/AbstractSpecTestCase.php

use php2rs_league_commonmark::util::spec_reader;

use crate::support::{common_mark_converter, convert, data_path};

/// `testSpecExample()` over every example of a spec file: the examples
/// that fail, with what they gave.
pub fn failures(file: &str) -> Vec<String> {
    let converter = common_mark_converter("[]");
    let examples = spec_reader::read_file(&data_path(file)).unwrap();
    assert_ne!(examples.len(), 0);

    examples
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
        .collect()
}

/// `SpecTest::testSpecExample` (commonmark.js 0.31.1 `test/spec.txt`).
#[test]
fn testSpecExample() {
    assert_eq!(
        failures("spec/commonmark.js-spec.txt"),
        Vec::<String>::new()
    );
}
