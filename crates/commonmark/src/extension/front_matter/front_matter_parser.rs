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
    /// Matches exactly what `/\A---[ \t]*\R(?:.*?\R)??---[ \t]*(?:\R|\z)/s` would
    /// if `\R` excluded `\x85` (see `newline_length_at()`), without the
    /// backtrack limit that regex hits at about 1MB. As in Jekyll, spaces and
    /// tabs may follow either `---`, and there may be nothing between the two.
    fn find_front_matter(content: &str) -> Option<&str> {
        let bytes = content.as_bytes();
        if !bytes.starts_with(b"---") {
            return None;
        }

        let opening_end = 3 + Self::blank_length_at(bytes, 3);
        let opening_length = Self::newline_length_at(bytes, opening_end);
        let body_start = opening_end + opening_length;
        if opening_length == 0 || body_start >= bytes.len() {
            return None;
        }

        let mut from = body_start;
        while let Some(pos) = find(bytes, b"---", from) {
            from = pos + 1;
            // The closing `---` must start a line
            if Self::newline_length_at(bytes, pos - 1) == 0 {
                continue;
            }

            let closing_end = pos + 3 + Self::blank_length_at(bytes, pos + 3);
            let closing_newline = Self::newline_length_at(bytes, closing_end);
            if closing_newline > 0 || closing_end == bytes.len() {
                return content.get(..closing_end + closing_newline);
            }
        }

        None
    }

    /// `strspn($content, " \t", $offset)`.
    fn blank_length_at(content: &[u8], offset: usize) -> usize {
        content
            .iter()
            .skip(offset)
            .take_while(|b| matches!(b, b' ' | b'\t'))
            .count()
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
        // Strip any leading UTF-8 BOM, as MarkdownInput does, so that it
        // doesn't hide the front matter
        let markdown_content = markdown_content
            .strip_prefix('\u{FEFF}')
            .unwrap_or(markdown_content);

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
        let Ok(trimmed) = preg::replace("/---[ \\t]*+\\R?$/", "", &front_matter[last_line..])
        else {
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
