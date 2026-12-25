//! Upstream: league/commonmark tests/functional/LocalDataTest.php tests/functional/AbstractLocalDataTestCase.php

use std::fs;

use crate::support::{common_mark_converter, convert, data_path};

/// `testWithLocalData()` for each `*.md` of `tests/functional/data` (none
/// of them has front matter, so the config is `[]`).
#[test]
fn testWithLocalData() {
    let dir = data_path("functional");
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|entry| {
            let name = entry.unwrap().file_name().into_string().unwrap();
            name.strip_suffix(".md").map(str::to_owned)
        })
        .collect();
    names.sort();
    assert_eq!(names.len(), 16);

    let converter = common_mark_converter("[]");
    let failures: Vec<String> = names
        .iter()
        .filter_map(|test_name| {
            let markdown = fs::read_to_string(dir.join(format!("{test_name}.md"))).unwrap();
            let html = fs::read_to_string(dir.join(format!("{test_name}.html"))).unwrap();
            let actual_result = convert(&converter, &markdown);
            (actual_result != html).then(|| {
                format!("Unexpected result for \"{test_name}\" test\n=== expected ===\n{html}\n=== got ===\n{actual_result}")
            })
        })
        .collect();

    assert_eq!(failures, Vec::<String>::new());
}
