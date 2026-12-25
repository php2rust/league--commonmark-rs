//! `FrontMatterParser`: finds a leading `---` block and parses it.
//!
//! Upstream: league/commonmark src/Extension/FrontMatter/FrontMatterParser.php

#![expect(
    clippy::disallowed_types,
    reason = "the data parser is shared like a PHP object"
)]

use std::fmt;
use std::rc::Rc;

use php2rs_compatibility_tools::value::Value;

use super::FrontMatterParserInterface;
use super::data::FrontMatterDataParserInterface;
use super::input::MarkdownInputWithFrontMatter;
use crate::exception::Result;
use crate::parser::Cursor;
use crate::util::{mb, preg};

/// `FrontMatterParser`.
#[derive(Clone)]
pub struct FrontMatterParser {
    front_matter_parser: Rc<dyn FrontMatterDataParserInterface>,
}

impl fmt::Debug for FrontMatterParser {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FrontMatterParser")
            .field("front_matter_parser", &self.front_matter_parser)
            .finish()
    }
}

impl FrontMatterParser {
    /// `new FrontMatterParser($frontMatterParser)`.
    pub fn new(front_matter_parser: Rc<dyn FrontMatterDataParserInterface>) -> Self {
        Self {
            front_matter_parser,
        }
    }

    /// `findFrontMatter($content)`: the leading `---` block, including its
    /// closing `---` line, or `None` if there isn't one.
    ///
    /// Matches exactly what `/\A---\R.*?\R---(?:\R|\z)/s` would if `\R`
    /// excluded `\x85` (see `newline_length_at()`), without the backtrack
    /// limit that regex hits at about 1MB.
    fn find_front_matter(content: &str) -> Option<&str> {
        let bytes = content.as_bytes();
        let mut body_start = Self::newline_length_at(bytes, 3);
        if body_start == 0 || !bytes.starts_with(b"---") {
            return None;
        }

        body_start += 3;
        if body_start >= bytes.len() {
            return None;
        }

        let mut from = body_start + 1;
        while let Some(pos) = find(bytes, b"---", from) {
            from = pos + 1;
            // The closing `---` must start a line, and that line break
            // can't be the one ending the opening `---`
            if Self::newline_length_at(bytes, pos - 1) == 0 {
                continue;
            }

            let closing_newline = Self::newline_length_at(bytes, pos + 3);
            if closing_newline > 0 || pos + 3 == bytes.len() {
                return content.get(..pos + 3 + closing_newline);
            }
        }

        None
    }

    /// `newlineLengthAt($content, $offset)`: the length in bytes of
    /// the newline at the given offset (0 if none).
    ///
    /// Newlines are whatever PCRE's `\R` matches, except for `\x85`: in
    /// UTF-8 that's only ever part of a longer character.
    fn newline_length_at(content: &[u8], offset: usize) -> usize {
        match content.get(offset) {
            Some(b'\r') => {
                if content.get(offset + 1) == Some(&b'\n') {
                    2
                } else {
                    1
                }
            }
            Some(b'\n' | 0x0b | 0x0c) => 1,
            _ => 0,
        }
    }
}

impl FrontMatterParser {
    /// `preg_match_all('/(?!\x85)\R/', $content)`, counted without the regex:
    /// on a large front matter the regex hits the backtracking limit of
    /// the regex port, which PCRE does not.
    fn count_newlines(content: &[u8]) -> usize {
        let mut count = 0;
        let mut offset = 0;
        while offset < content.len() {
            match Self::newline_length_at(content, offset) {
                0 => offset += 1,
                length => {
                    count += 1;
                    offset += length;
                }
            }
        }
        count
    }
}

/// `strpos($haystack, $needle, $offset)`.
fn find(haystack: &[u8], needle: &[u8], offset: usize) -> Option<usize> {
    haystack
        .get(offset..)?
        .windows(needle.len())
        .position(|window| window == needle)
        .map(|pos| pos + offset)
}

impl FrontMatterParserInterface for FrontMatterParser {
    fn parse(&self, markdown_content: &str) -> Result<MarkdownInputWithFrontMatter> {
        let mut cursor = Cursor::new(markdown_content);

        // Locate the front matter
        let Some(front_matter) = Self::find_front_matter(markdown_content) else {
            return MarkdownInputWithFrontMatter::new(markdown_content, 0, Value::Null);
        };

        cursor.advance_by(mb::strlen(front_matter), false);

        // Trim the last line (ending ---s and newline, if any); the regex can only
        // match in that line, so it runs on that line alone (on the whole
        // front matter it would hit the regex limits of large ones)
        let last_line = front_matter.rfind("---").unwrap_or_default();
        let Ok(trimmed) = preg::replace("/---\\R?$/", "", &front_matter[last_line..]) else {
            return MarkdownInputWithFrontMatter::new(markdown_content, 0, Value::Null);
        };
        let front_matter = format!("{}{trimmed}", &front_matter[..last_line]);

        // Parse the resulting YAML data
        let data = self.front_matter_parser.parse(&front_matter)?;

        // Advance through any remaining newlines which separated the front
        // matter from the Markdown text
        let trailing_newlines = cursor.match_in_place("/\\G\\R+/")?.unwrap_or_default();

        // Calculate how many lines the Markdown is offset from the front
        // matter by counting the number of newlines
        // Don't forget to add 1 because we stripped one out when trimming
        // the trailing delims
        let newlines =
            Self::count_newlines(format!("{front_matter}{trailing_newlines}").as_bytes());
        let line_offset = i64::try_from(newlines).unwrap_or(i64::MAX) + 1;

        MarkdownInputWithFrontMatter::new(&cursor.get_remainder(), line_offset, data)
    }
}
