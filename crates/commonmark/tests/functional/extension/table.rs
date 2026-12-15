//! Helpers of the table functional tests (`AbstractLocalDataTestCase`).
//!
//! Upstream: league/commonmark tests/functional/AbstractLocalDataTestCase.php

use std::fs;

use crate::support::data_path;

mod table_markdown_test;
mod table_xml_test;

/// `loadTests($dir, '*', '.md', $outputFormat)`: name, input and expected
/// output of each `*.md` file, sorted by name.
pub fn local_data(dir: &str, output_format: &str) -> Vec<(String, String, String)> {
    let dir = data_path(dir);
    let mut names: Vec<String> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(|entry| {
            let name = entry.unwrap().file_name().into_string().unwrap();
            name.strip_suffix(".md").map(str::to_owned)
        })
        .collect();
    names.sort();
    names
        .into_iter()
        .map(|name| {
            let input = fs::read_to_string(dir.join(format!("{name}.md"))).unwrap();
            let output = fs::read_to_string(dir.join(format!("{name}{output_format}"))).unwrap();
            (name, input, output)
        })
        .collect()
}

/// `FrontMatterParser::parse($input)->getContent()`: the input after a
/// leading `---` block and the line breaks after it, and whether there was
/// one.
pub fn strip_front_matter(input: &str) -> (bool, &str) {
    let Some(rest) = input.strip_prefix("---\n") else {
        return (false, input);
    };
    let Some(end) = rest.find("\n---\n") else {
        return (false, input);
    };
    (
        true,
        rest[end + "\n---\n".len()..].trim_start_matches(['\r', '\n']),
    )
}
