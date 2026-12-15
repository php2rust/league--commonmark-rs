//! Code spans.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Inline/BacktickParser.php

use std::cell::RefCell;
use std::collections::HashMap;

use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::inline::Code;
use crate::node::inline::Text;
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::parser::{Cursor, InlineParserContext};

const MAX_BACKTICKS: usize = 1000;

/// What the parser knows of the backticks in the line it last scanned.
#[derive(Debug, Default)]
struct Scan {
    last_cursor: Option<u64>,
    last_cursor_scanned: bool,
    seen_backticks: HashMap<usize, i64>,
}

/// `BacktickParser`.
#[derive(Debug, Default)]
pub struct BacktickParser {
    scan: RefCell<Scan>,
}

impl Aware for BacktickParser {}

impl InlineParserInterface for BacktickParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        // Stop at the start of each run, and also right after a backtick
        // escaped by one or three backslashes: the escape consumes the first
        // backtick of its run, and the rest of that run can still open a code
        // span
        InlineParserMatch::regex(r"(?<!`)`|(?<=(?<!\\)\\`|(?<!\\)\\\\\\`)`")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let cursor_id = inline_context.get_cursor_id();
        let cursor = inline_context.get_cursor();
        let Some(ticks) = cursor.match_in_place("/\\G`+/")? else {
            return Ok(false);
        };

        let current_position = cursor.get_position();
        let previous_state = cursor.save_state();

        if self.find_matching_ticks(ticks.len(), cursor, cursor_id)? {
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
        cursor.restore_state(previous_state);
        inline_context
            .get_container()
            .append_child(&Text::node(ticks))?;

        Ok(true)
    }
}

impl BacktickParser {
    fn find_matching_ticks(
        &self,
        open_tick_length: usize,
        cursor: &mut Cursor,
        cursor_id: u64,
    ) -> Result<bool> {
        let mut scan = self.scan.borrow_mut();

        // Reset the seenBackticks cache if this is a new cursor
        if scan.last_cursor != Some(cursor_id) {
            scan.seen_backticks.clear();
            scan.last_cursor = Some(cursor_id);
            scan.last_cursor_scanned = false;
        }

        if open_tick_length > MAX_BACKTICKS {
            return Ok(false);
        }

        // Return if we already know there's no closer
        if scan.last_cursor_scanned
            && scan
                .seen_backticks
                .get(&open_tick_length)
                .copied()
                .unwrap_or(0)
                <= cursor.get_position()
        {
            return Ok(false);
        }

        while let Some(ticks) = cursor
            .match_in_place(&format!("/`{{1,{MAX_BACKTICKS}}}/"))?
            .filter(|t| !t.is_empty())
        {
            let num_ticks = ticks.len();

            // Did we find the closer?
            if num_ticks == open_tick_length {
                return Ok(true);
            }

            // Store position of closer
            if num_ticks <= MAX_BACKTICKS {
                let position = cursor.get_position() - i64::try_from(num_ticks).unwrap_or(i64::MAX);
                scan.seen_backticks.insert(num_ticks, position);
            }
        }

        // Got through whole input without finding closer
        scan.last_cursor_scanned = true;

        Ok(false)
    }
}
