//! Code spans.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Inline/BacktickParser.php

use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::inline::Code;
use crate::node::inline::Text;
use crate::parser::inline::code_span_scanner::CodeSpanScanner;
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::parser::{Cursor, InlineParserContext};

/// `BacktickParser`.
#[derive(Debug, Default)]
pub struct BacktickParser {
    scanner: CodeSpanScanner,
}

impl Aware for BacktickParser {}

impl InlineParserInterface for BacktickParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        // Stop at the start of each run, and also just after a first backtick
        // which might be escaped
        InlineParserMatch::regex(r"(?<!`)`|(?<=\\`)`")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let cursor_id = inline_context.get_cursor_id();
        let cursor = inline_context.get_cursor();
        if !can_open_at(cursor) {
            return Ok(false);
        }

        let Some(ticks) = cursor.match_in_place("/\\G`+/")? else {
            return Ok(false);
        };

        let current_position = cursor.get_position();

        if self
            .scanner
            .advance_past_closer(ticks.len(), cursor, cursor_id)
        {
            let ticks_length = i64::try_from(ticks.len()).unwrap_or(i64::MAX);
            let code = cursor.get_substring(
                current_position,
                Some(cursor.get_position() - current_position - ticks_length),
            );

            let mut c = code.replace('\n', " ");

            if c.starts_with(' ') && c.ends_with(' ') && !c.bytes().all(|b| b == b' ') {
                c.pop();
                c.remove(0);
            }

            inline_context
                .get_container()
                .append_child(&Code::node(c))?;

            return Ok(true);
        }

        // If we got here, we didn't match a closing backtick sequence
        inline_context
            .get_container()
            .append_child(&Text::node(ticks))?;

        Ok(true)
    }
}

/// `canOpenAt($cursor)`: partway through a run, a code span can only open if
/// the backtick before it was escaped.
fn can_open_at(cursor: &Cursor) -> bool {
    let before = cursor.get_previous_text();
    let Some(escape) = before.strip_suffix('`') else {
        return true;
    };

    (escape.len() - escape.trim_end_matches('\\').len()) % 2 == 1
}
