//! Raw HTML inlines: tags, comments, processing instructions,
//! declarations and CDATA sections.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Inline/HtmlInlineParser.php

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::LazyLock;

use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::inline::HtmlInline;
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::parser::{Cursor, InlineParserContext};
use crate::util::preg;
use crate::util::regex_helper::{PARTIAL_CLOSETAG, PARTIAL_OPENTAG};

/// `TAG_REGEX`. Upstream starts it with `(*NO_START_OPT)`, which only
/// turns off a PCRE start-of-match optimization and does not change what
/// matches; the regex port has no such optimization, so it is left out.
static TAG_REGEX: LazyLock<String> =
    LazyLock::new(|| format!("/\\G(?:{PARTIAL_OPENTAG}|{PARTIAL_CLOSETAG})/"));

/// What the parser knows of the line it works on.
#[derive(Debug, Default)]
struct LineState {
    cursor: Option<u64>,
    tag_regex: String,
    last_terminator: HashMap<&'static str, Option<usize>>,
}

/// `HtmlInlineParser`.
#[derive(Debug, Default)]
pub struct HtmlInlineParser {
    state: RefCell<LineState>,
}

impl Aware for HtmlInlineParser {}

impl InlineParserInterface for HtmlInlineParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        // Only the "<" is matched: preg_match_all() returns non-overlapping
        // matches, so a longer match could hide a tag that starts inside it
        InlineParserMatch::regex("<(?=[A-Za-z\\/!?])").case_sensitive()
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let cursor_id = inline_context.get_cursor_id();
        let Some(inline) = self.match_html(inline_context.get_cursor(), cursor_id)? else {
            return Ok(false);
        };

        inline_context
            .get_container()
            .append_child(&HtmlInline::node(inline))?;

        Ok(true)
    }
}

impl HtmlInlineParser {
    /// The raw HTML at the cursor, which it moves past.
    ///
    /// `cursor_id` is the one of the context the cursor is from.
    ///
    /// # Errors
    ///
    /// When a pattern cannot be matched.
    pub fn match_html(&self, cursor: &mut Cursor, cursor_id: u64) -> Result<Option<String>> {
        let line = cursor.get_line();
        let start = cursor.get_byte_position();

        let mut state = self.state.borrow_mut();
        if state.cursor != Some(cursor_id) {
            state.cursor = Some(cursor_id);
            state.last_terminator.clear();
            // As when the engine ran this regex, \s also matches Unicode
            // whitespace on non-ASCII lines
            state.tag_regex = format!("{}{}", *TAG_REGEX, if line.is_ascii() { "" } else { "u" });
        }

        let bytes = line.as_bytes();
        let next = bytes.get(start + 1).copied();
        let inline = if matches!(next, Some(b'!' | b'?')) {
            Self::match_until_terminator(&mut state, line, start)
        } else {
            preg::match_at(&state.tag_regex, line, start)?
                .and_then(|groups| groups.first().copied().flatten())
                .and_then(|(s, e)| line.get(s..e))
                .map(str::to_owned)
        };
        drop(state);

        if let Some(inline) = &inline {
            cursor.advance_by(
                i64::try_from(inline.chars().count()).unwrap_or(i64::MAX),
                false,
            );
        }

        Ok(inline)
    }

    fn match_until_terminator(state: &mut LineState, line: &str, start: usize) -> Option<String> {
        let rest = line.as_bytes().get(start..)?;
        let (opener_length, terminator) = if rest.starts_with(b"<!--") {
            for empty_comment in ["<!-->", "<!--->"] {
                if rest.starts_with(empty_comment.as_bytes()) {
                    return Some(empty_comment.to_owned());
                }
            }
            (4, "-->")
        } else if rest.get(1) == Some(&b'?') {
            (2, "?>")
        } else if rest.starts_with(b"<![CDATA[") {
            (9, "]]>")
        } else if rest.get(2).is_some_and(u8::is_ascii_alphabetic) {
            // A declaration: "<!" and a letter
            (3, ">")
        } else {
            return None;
        };

        let from = start + opener_length;
        let last = *state
            .last_terminator
            .entry(terminator)
            .or_insert_with(|| line.rfind(terminator));
        if last.is_none_or(|last| last < from) {
            return None;
        }

        let end = line.get(from..)?.find(terminator)? + from;

        line.get(start..end + terminator.len()).map(str::to_owned)
    }
}
