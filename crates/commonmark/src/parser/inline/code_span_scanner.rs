//! `CodeSpanScanner`: finds where code spans end.
//!
//! Upstream: league/commonmark src/Parser/Inline/CodeSpanScanner.php

use std::cell::RefCell;
use std::collections::HashMap;

use crate::parser::Cursor;

/// `CodeSpanScanner::MAX_BACKTICKS`: max bound for backtick code span
/// delimiters.
const MAX_BACKTICKS: usize = 1000;

/// The backtick runs of the line it last looked at.
#[derive(Debug, Default)]
struct Runs {
    cursor: Option<u64>,
    /// Backtick count => ascending positions of the runs of exactly that
    /// length.
    by_length: HashMap<usize, Vec<i64>>,
}

/// `CodeSpanScanner`.
///
/// The backtick runs of a line are only looked for once, so that any number
/// of searches in any order stays fast.
#[derive(Debug, Default)]
pub struct CodeSpanScanner {
    runs: RefCell<Runs>,
}

impl CodeSpanScanner {
    /// `advancePastCloser($openTickLength, $cursor)`: moves the cursor from
    /// just after an opening backtick run to just after the run that closes
    /// it. When nothing closes it, the cursor is not moved, and the result is
    /// `false`.
    ///
    /// `cursor_id` is the one of the context the cursor is from.
    pub fn advance_past_closer(
        &self,
        open_tick_length: usize,
        cursor: &mut Cursor,
        cursor_id: u64,
    ) -> bool {
        let mut runs = self.runs.borrow_mut();
        if runs.cursor != Some(cursor_id) {
            runs.cursor = Some(cursor_id);
            runs.by_length = find_runs(cursor.get_line());
        }

        let position = cursor.get_position();
        let closer = runs.by_length.get(&open_tick_length).and_then(|runs| {
            let first = runs.partition_point(|&run| run < position);
            runs.get(first)
        });
        let Some(closer) = closer else {
            return false;
        };

        let length = i64::try_from(open_tick_length).unwrap_or(i64::MAX);
        cursor.advance_by(closer + length - position, false);

        true
    }
}

fn find_runs(line: &str) -> HashMap<usize, Vec<i64>> {
    let mut runs: HashMap<usize, Vec<i64>> = HashMap::new();
    let mut position = 0;
    let mut rest = line;
    while let Some(byte) = rest.find('`') {
        let run = &rest[byte..];
        let after = run.trim_start_matches('`');
        let length = run.len() - after.len();
        position += rest[..byte].chars().count();
        if length <= MAX_BACKTICKS {
            runs.entry(length)
                .or_default()
                .push(i64::try_from(position).unwrap_or(i64::MAX));
        }

        position += length;
        rest = after;
    }

    runs
}
