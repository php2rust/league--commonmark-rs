//! Upstream: league/commonmark tests/functional/Extension/GithubFlavoredMarkdownExtensionTest.php tests/functional/AbstractSpecTestCase.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::GithubFlavoredMarkdownConverter;
use php2rs_league_commonmark::util::spec_reader;

use crate::support::{convert, data_path};

/// `showSpaces($str)`.
fn show_spaces(str: &str) -> String {
    str.replace('\t', "→").replace(' ', "␣")
}

/// `testSpecExample()` over the GFM-specific examples of the GFM spec
/// (github/gfm 0.29.0 `test/spec.txt`).
#[test]
fn testSpecExample() {
    let converter = GithubFlavoredMarkdownConverter::new(&PhpArray::new()).unwrap();

    // dataProvider(): in the GFM spec, standard CommonMark tests are tagged 'example'
    // and we don't want to test those (because we test those against the
    // official CommonMark spec), but we DO want to test the GFM-specific ones
    // which will be tagged something like 'example autolink'
    let tests: Vec<_> = spec_reader::read_file(&data_path("spec/gfm-spec.txt"))
        .unwrap()
        .into_iter()
        .filter(|(_, data)| data.r#type != "example")
        .collect();
    assert_eq!(tests.len(), 24);

    let failures: Vec<String> = tests
        .iter()
        .filter_map(|(title, data)| {
            let actual_result = convert(&converter, &data.input);
            (actual_result != data.output).then(|| {
                format!(
                    "{title}\nUnexpected result:\n=== markdown ===============\n{}\n=== expected ===============\n{}\n=== got ====================\n{}",
                    show_spaces(&data.input),
                    show_spaces(&data.output),
                    show_spaces(&actual_result)
                )
            })
        })
        .collect();

    assert_eq!(failures, Vec::<String>::new());
}
