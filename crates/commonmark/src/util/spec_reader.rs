//! `SpecReader`: the examples of a CommonMark spec file.
//!
//! Upstream: league/commonmark src/Util/SpecReader.php

use std::fs;
use std::path::Path;

use super::{mb, preg};
use crate::exception::{Error, Result};

/// One example of a spec file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpecExample {
    /// `input`: the Markdown.
    pub input: String,
    /// `output`: the expected HTML.
    pub output: String,
    /// `type`: `example` or `example <extension>`.
    pub r#type: String,
    /// `section`: the heading the example is under.
    pub section: String,
    /// `number`: the example's number, from 0.
    pub number: i64,
}

/// `SpecReader::read($data)`: the examples, each with its key
/// (`"<section> #<number>"`).
///
/// # Errors
///
/// When a pattern cannot be matched.
pub fn read(data: &str) -> Result<Vec<(String, SpecExample)>> {
    // Normalize newlines for platform independence
    let data = preg::replace("/\\r\\n?/", "\n", data)?;
    let data = preg::replace("/<!-- END TESTS -->.*$/", "", &data)?;
    let matches = preg::match_all(
        "/^`{32} (example ?\\w*)\\n([\\s\\S]*?)^\\.\\n([\\s\\S]*?)^`{32}$|^#{1,6} *(.*)$/m",
        &data,
    )?;

    let mut current_section = "Example".to_owned();
    let mut example_number = 0;
    let mut examples = Vec::new();

    for groups in matches {
        let group = |i: usize| {
            groups
                .get(i)
                .copied()
                .flatten()
                .and_then(|(s, e)| data.get(s..e))
        };
        if let Some(section) = group(4) {
            section.clone_into(&mut current_section);
            continue;
        }

        let key = mb::trim(&format!("{current_section} #{example_number}")).to_owned();
        examples.push((
            key,
            SpecExample {
                input: group(2).unwrap_or("").replace('→', "\t"),
                output: group(3).unwrap_or("").replace('→', "\t"),
                r#type: group(1).unwrap_or("").to_owned(),
                section: current_section.clone(),
                number: example_number,
            },
        ));
        example_number += 1;
    }

    Ok(examples)
}

/// `SpecReader::readFile($filename)`.
///
/// # Errors
///
/// `IOException` if the file cannot be loaded.
pub fn read_file(filename: &Path) -> Result<Vec<(String, SpecExample)>> {
    let data = fs::read_to_string(filename)
        .map_err(|_| Error::Io(format!("Failed to load spec from {}", filename.display())))?;

    read(&data)
}
