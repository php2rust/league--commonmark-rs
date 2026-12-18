//! Upstream: league/commonmark tests/functional/Extension/Footnote/FootnoteSpecTest.php

use commonmark::converter::MarkdownConverter;
use commonmark::environment::Environment;
use commonmark::extension::common_mark::CommonMarkCoreExtension;
use commonmark::extension::footnote::FootnoteExtension;
use commonmark::share;
use commonmark::util::spec_reader;
use php_value::PhpArray;

use crate::support::{convert, data_path};

/// `testSpecExample()` over every example of `spec.txt`.
#[test]
fn testSpecExample() {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(FootnoteExtension)).unwrap();
    let converter = MarkdownConverter::new(environment);

    let examples =
        spec_reader::read_file(&data_path("functional/extension/footnote/spec.txt")).unwrap();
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
