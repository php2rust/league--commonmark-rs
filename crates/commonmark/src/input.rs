//! `MarkdownInput`: the Markdown source, split into lines.
//!
//! Upstream: league/commonmark src/Input/MarkdownInput.php src/Input/MarkdownInputInterface.php

use crate::exception::{Error, Result};

/// `MarkdownInput`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MarkdownInput {
    content: String,
    line_offset: i64,
}

impl MarkdownInput {
    /// `new MarkdownInput($content, $lineOffset)`.
    ///
    /// # Errors
    ///
    /// `UnexpectedEncodingException` when the content is not UTF-8.
    pub fn new(content: &[u8], line_offset: i64) -> Result<Self> {
        let content = String::from_utf8(content.to_vec()).map_err(|_| {
            Error::UnexpectedEncoding(
                "Unexpected encoding - UTF-8 or ASCII was expected".to_owned(),
            )
        })?;
        // Strip any leading UTF-8 BOM
        let content = content
            .strip_prefix('\u{feff}')
            .map_or_else(|| content.clone(), str::to_owned);
        Ok(Self {
            content,
            line_offset,
        })
    }

    /// `new MarkdownInput($content)` of a string.
    pub fn from_text(content: &str) -> Self {
        Self {
            content: content
                .strip_prefix('\u{feff}')
                .unwrap_or(content)
                .to_owned(),
            line_offset: 0,
        }
    }

    /// `getContent()`.
    pub fn get_content(&self) -> &str {
        &self.content
    }

    /// `getLines()`: the lines, keyed by line number.
    pub fn get_lines(&self) -> Vec<(i64, &str)> {
        let mut lines = Vec::new();
        let mut rest = self.content.as_str();
        // preg_split('/\r\n|\n|\r/', ...)
        loop {
            if let Some(at) = rest.find(['\r', '\n']) {
                lines.push(&rest[..at]);
                let skip = if rest[at..].starts_with("\r\n") { 2 } else { 1 };
                rest = &rest[at + skip..];
            } else {
                lines.push(rest);
                break;
            }
        }
        // Remove any newline which appears at the very end of the string.
        if lines.last() == Some(&"") {
            lines.pop();
        }
        lines
            .into_iter()
            .zip(1..)
            .map(|(line, i)| (self.line_offset + i, line))
            .collect()
    }

    /// `getLineCount()`.
    pub fn get_line_count(&self) -> usize {
        self.get_lines().len()
    }
}
