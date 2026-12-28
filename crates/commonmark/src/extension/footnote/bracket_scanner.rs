//! `BracketScanner`: finds the brackets that could end a footnote, skipping
//! any inside code spans, autolinks and HTML tags, all of which bind more
//! tightly than brackets.
//!
//! Upstream: league/commonmark src/Extension/Footnote/Parser/BracketScanner.php

use std::cell::RefCell;
use std::collections::HashMap;

use crate::exception::Result;
use crate::extension::common_mark::parser::inline::autolink;
use crate::extension::common_mark::parser::inline::html_inline::HtmlInlineParser;
use crate::parser::inline::code_span_scanner::CodeSpanScanner;
use crate::parser::{Cursor, InlineParserContext};
use crate::util::link_parser_helper;

/// `BracketScanner::MAX_REREADS`: how many times over a line may be read
/// again before giving up on it.
///
/// Text is normally read once, as the main parser carries on from where a
/// footnote ends or the next one starts. It can disagree about what gets
/// skipped here, though, such as when `<!--` is in an attribute list, and then
/// every footnote on the line could be followed by a search to its end.
const MAX_REREADS: i64 = 4;

/// What a scanner stops at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bracket {
    /// `[`.
    Open,
    /// `]`.
    Close,
    /// `^[`.
    OpenNote,
}

/// What the scanner knows of the line it works on.
#[derive(Debug, Default)]
struct LineState {
    cursor: Option<u64>,
    read_to: i64,
    rereads_left: i64,
    /// Where the cursor ended up after each attempt to skip something, by
    /// starting position.
    skips: HashMap<i64, i64>,
}

impl LineState {
    fn count_rereads(&mut self, from: i64, to: i64) {
        self.rereads_left -= (to.min(self.read_to) - from).max(0);
        self.read_to = self.read_to.max(to);
    }

    /// `trySkipping($cursor, $attempt)`: makes each attempt only once, as one
    /// that fails may have read far ahead without moving the cursor. The
    /// result is whether the cursor was moved.
    fn try_skipping(
        &mut self,
        cursor: &mut Cursor,
        attempt: impl FnOnce(&mut Cursor) -> Result<()>,
    ) -> Result<bool> {
        let start = cursor.get_position();
        if let Some(end) = self.skips.get(&start) {
            cursor.advance_by(end - start, false);
        } else {
            attempt(cursor)?;
            self.skips.insert(start, cursor.get_position());
        }

        Ok(cursor.get_position() > start)
    }
}

/// `BracketScanner`.
#[derive(Debug, Default)]
pub struct BracketScanner {
    state: RefCell<LineState>,
    code_spans: CodeSpanScanner,
    html_parser: HtmlInlineParser,
}

impl BracketScanner {
    /// `next($inlineContext)`: moves the cursor past the next bracket. There
    /// is none if there are none left or the line was read too many times.
    pub fn next(&self, inline_context: &mut InlineParserContext) -> Result<Option<Bracket>> {
        let cursor_id = inline_context.get_cursor_id();
        let cursor = inline_context.get_cursor();
        let mut state = self.state.borrow_mut();
        if state.cursor != Some(cursor_id) {
            *state = LineState {
                cursor: Some(cursor_id),
                rereads_left: MAX_REREADS
                    * i64::try_from(cursor.get_line().len()).unwrap_or(i64::MAX / MAX_REREADS),
                ..LineState::default()
            };
        }

        if state.rereads_left < 0 {
            return Ok(None);
        }

        let start = cursor.get_position();
        let bracket = loop {
            if cursor.get_current_character() == Some("<")
                && state.try_skipping(cursor, |cursor| {
                    self.skip_autolink_or_html(cursor, cursor_id)
                })?
            {
                continue;
            }

            let token =
                cursor.match_in_place(r"/\G(?:[^`<\\\[\]^]++|\\[`<\\]?+|`++|\^\[|[<\[\]^])/")?;
            match token.as_deref() {
                None => break None,
                Some("[") => break Some(Bracket::Open),
                Some("]") => break Some(Bracket::Close),
                Some("^[") => break Some(Bracket::OpenNote),
                Some(ticks) if ticks.starts_with('`') => {
                    self.code_spans
                        .advance_past_closer(ticks.len(), cursor, cursor_id);
                }
                Some(_) => {}
            }
        };

        state.count_rereads(start, cursor.get_position());

        Ok(bracket)
    }

    /// `skipLinkDestination($inlineContext)`: moves the cursor past the
    /// destination and title of an inline link, if it is just after the
    /// link's text.
    pub fn skip_link_destination(&self, inline_context: &mut InlineParserContext) -> Result<()> {
        let cursor = inline_context.get_cursor();
        if cursor.get_current_character() != Some("(") {
            return Ok(());
        }

        let start = cursor.get_position();
        let mut state = self.state.borrow_mut();
        state.try_skipping(cursor, |cursor| {
            link_parser_helper::parse_inline_link(cursor).map(|_| ())
        })?;
        state.count_rereads(start, cursor.get_position());

        Ok(())
    }

    fn skip_autolink_or_html(&self, cursor: &mut Cursor, cursor_id: u64) -> Result<()> {
        // Upstream starts the pattern with `(*NO_START_OPT)`, for an
        // optimization of PCRE's which php2rust-regex does not have
        if cursor
            .match_in_place(&format!("/\\G(?:{})/i", autolink::regex()))?
            .is_some()
        {
            return Ok(());
        }

        let is_html = cursor.peek(1).is_some_and(|next| {
            next.starts_with(|c: char| c.is_ascii_alphabetic() || matches!(c, '/' | '!' | '?'))
        });
        if is_html {
            self.html_parser.match_html(cursor, cursor_id)?;
        }

        Ok(())
    }
}
