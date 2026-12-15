//! `InlineParserContext`: what an inline parser works on.
//!
//! Upstream: league/commonmark src/Parser/InlineParserContext.php

use std::cell::Cell;

use super::Cursor;
use crate::delimiter::DelimiterStack;
use crate::node::Node;
use crate::reference::SharedReferenceMap;

/// `InlineParserContext`. The engine sets the matches before it calls
/// each parser (`withMatches()`).
#[derive(Debug)]
pub struct InlineParserContext {
    container: Node,
    reference_map: SharedReferenceMap,
    cursor: Cursor,
    delimiter_stack: DelimiterStack,
    matches: Vec<String>,
    id: u64,
}

thread_local! {
    static NEXT_ID: Cell<u64> = const { Cell::new(0) };
}

impl InlineParserContext {
    /// An id of this context and its cursor, for parsers that keep what
    /// they found in a line (PHP compares the cursor object).
    pub const fn get_cursor_id(&self) -> u64 {
        self.id
    }

    /// `new InlineParserContext($contents, $container, $referenceMap,
    /// $maxDelimitersPerLine)`.
    pub fn new(
        contents: Cursor,
        container: Node,
        reference_map: SharedReferenceMap,
        max_delimiters_per_line: i64,
    ) -> Self {
        Self {
            container,
            reference_map,
            cursor: contents,
            delimiter_stack: DelimiterStack::new(max_delimiters_per_line),
            matches: Vec::new(),
            id: NEXT_ID.with(|next| {
                let id = next.get();
                next.set(id + 1);
                id
            }),
        }
    }

    /// `getContainer()`.
    pub const fn get_container(&self) -> &Node {
        &self.container
    }

    /// `getReferenceMap()`.
    pub fn get_reference_map(&self) -> SharedReferenceMap {
        self.reference_map.clone()
    }

    /// `getCursor()`.
    pub const fn get_cursor(&mut self) -> &mut Cursor {
        &mut self.cursor
    }

    /// `getDelimiterStack()`.
    pub const fn get_delimiter_stack(&mut self) -> &mut DelimiterStack {
        &mut self.delimiter_stack
    }

    /// The cursor and the delimiter stack together.
    pub const fn cursor_and_delimiter_stack(&mut self) -> (&mut Cursor, &mut DelimiterStack) {
        (&mut self.cursor, &mut self.delimiter_stack)
    }

    /// `getFullMatch()`.
    pub fn get_full_match(&self) -> &str {
        self.matches.first().map_or("", String::as_str)
    }

    /// `getFullMatchLength()`: in characters.
    pub fn get_full_match_length(&self) -> i64 {
        i64::try_from(self.get_full_match().chars().count()).unwrap_or(i64::MAX)
    }

    /// `getMatches()`.
    pub fn get_matches(&self) -> &[String] {
        &self.matches
    }

    /// `getSubMatches()`.
    pub fn get_sub_matches(&self) -> &[String] {
        self.matches.get(1..).unwrap_or_default()
    }

    /// `withMatches($matches)`.
    pub fn set_matches(&mut self, matches: Vec<String>) {
        self.matches = matches;
    }
}
