//! `Cursor`: a position in one line of input, counted in characters, with
//! the column (tabs expand to the next multiple of 4).
//!
//! Upstream: league/commonmark src/Parser/Cursor.php src/Parser/CursorState.php

use std::str;

use crate::exception::{Error, Result};
use crate::util::{mb, preg};

/// `Cursor::INDENT_LEVEL`.
pub const INDENT_LEVEL: i64 = 4;

/// `CursorState`: what `saveState()` keeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CursorState {
    current_position: i64,
    previous_position: i64,
    next_non_space_cache: Option<i64>,
    indent: i64,
    column: i64,
    partially_consumed_tab: bool,
}

/// `Cursor`.
#[derive(Debug, Clone)]
pub struct Cursor {
    line: String,
    /// The byte offset of each character, then the line's length.
    offsets: Vec<usize>,
    length: i64,
    current_position: i64,
    column: i64,
    indent: i64,
    previous_position: i64,
    next_non_space_cache: Option<i64>,
    partially_consumed_tab: bool,
    last_tab_position: Option<i64>,
}

fn to_i64(n: usize) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

impl Cursor {
    /// `new Cursor($line)`.
    pub fn new(line: &str) -> Self {
        let mut offsets: Vec<usize> = line.char_indices().map(|(i, _)| i).collect();
        let length = to_i64(offsets.len());
        offsets.push(line.len());
        let last_tab_position = line
            .rfind('\t')
            .map(|byte| to_i64(line[..byte].chars().count()));
        Self {
            line: line.to_owned(),
            offsets,
            length,
            current_position: 0,
            column: 0,
            indent: 0,
            previous_position: 0,
            next_non_space_cache: None,
            partially_consumed_tab: false,
            last_tab_position,
        }
    }

    /// `new Cursor($line)` for bytes.
    ///
    /// # Errors
    ///
    /// `UnexpectedEncodingException` when the line is not UTF-8.
    pub fn from_bytes(line: &[u8]) -> Result<Self> {
        str::from_utf8(line).map(Self::new).map_err(|_| {
            Error::UnexpectedEncoding(
                "Unexpected encoding - UTF-8 or ASCII was expected".to_owned(),
            )
        })
    }

    /// The byte offset of character `index` (clamped to the line).
    fn byte_offset(&self, index: i64) -> usize {
        usize::try_from(index)
            .ok()
            .and_then(|i| self.offsets.get(i).copied())
            .unwrap_or(if index < 0 { 0 } else { self.line.len() })
    }

    fn char_at(&self, index: i64) -> Option<&str> {
        if index < 0 || index >= self.length {
            return None;
        }
        self.line
            .get(self.byte_offset(index)..self.byte_offset(index + 1))
    }

    fn byte(&self, offset: usize) -> Option<u8> {
        self.line.as_bytes().get(offset).copied()
    }

    /// `strspn($line, ' ', $offset)`.
    fn spaces_at(&self, offset: usize) -> i64 {
        to_i64(
            self.line
                .as_bytes()
                .get(offset..)
                .map_or(0, |rest| rest.iter().take_while(|&&b| b == b' ').count()),
        )
    }

    /// `getNextNonSpacePosition()`: the position of the next character that
    /// is not a space or tab (the line's length when there is none).
    pub fn get_next_non_space_position(&mut self) -> i64 {
        if let Some(cache) = self.next_non_space_cache {
            return cache;
        }

        if self.current_position >= self.length {
            return self.length;
        }

        let mut cols = self.column;

        let mut byte_offset = self.byte_offset(self.current_position);

        if self
            .last_tab_position
            .is_none_or(|tab| self.current_position > tab)
        {
            self.indent = self.spaces_at(byte_offset);
            let position = self.current_position + self.indent;
            self.next_non_space_cache = Some(position);
            return position;
        }

        let mut i = self.current_position;
        while i < self.length {
            match self.byte(byte_offset) {
                Some(b' ') => cols += 1,
                Some(b'\t') => cols += 4 - (cols % 4),
                _ => break,
            }
            i += 1;
            byte_offset += 1;
        }

        self.indent = cols - self.column;

        self.next_non_space_cache = Some(i);
        i
    }

    /// `getNextNonSpaceCharacter()`.
    pub fn get_next_non_space_character(&mut self) -> Option<&str> {
        let index = self.get_next_non_space_position();
        self.char_at(index)
    }

    /// `getIndent()`: the columns of spaces and tabs from the position.
    pub fn get_indent(&mut self) -> i64 {
        if self.next_non_space_cache.is_none() {
            self.get_next_non_space_position();
        }

        self.indent
    }

    /// `isIndented()`: an indent of 4 or more.
    pub fn is_indented(&mut self) -> bool {
        if self.next_non_space_cache.is_none() {
            self.get_next_non_space_position();
        }

        self.indent >= INDENT_LEVEL
    }

    /// `getCharacter($index)`: the character at `index` (the position by
    /// default).
    pub fn get_character(&self, index: Option<i64>) -> Option<&str> {
        self.char_at(index.unwrap_or(self.current_position))
    }

    /// `getCurrentCharacter()`.
    pub fn get_current_character(&self) -> Option<&str> {
        self.char_at(self.current_position)
    }

    /// `peek($offset)`.
    pub fn peek(&self, offset: i64) -> Option<&str> {
        self.char_at(self.current_position + offset)
    }

    /// `isBlank()`: only spaces and tabs remain.
    pub fn is_blank(&mut self) -> bool {
        self.next_non_space_cache == Some(self.length)
            || self.get_next_non_space_position() == self.length
    }

    /// `advance()`.
    pub fn advance(&mut self) {
        self.advance_by(1, false);
    }

    /// `advanceBy($characters, $advanceByColumns)`.
    pub fn advance_by(&mut self, characters: i64, advance_by_columns: bool) {
        let mut characters = characters;
        self.previous_position = self.current_position;
        self.next_non_space_cache = None;

        if self.current_position >= self.length || characters == 0 {
            return;
        }

        // Optimization to avoid tab handling logic if we have no tabs
        if self
            .last_tab_position
            .is_none_or(|tab| self.current_position > tab)
        {
            let length = characters.min(self.length - self.current_position);
            self.partially_consumed_tab = false;
            self.current_position += length;
            self.column += length;

            return;
        }

        let mut byte = self.byte_offset(self.current_position);
        let line_bytes = self.line.len();

        if characters < 0 {
            // Preserve the previous substr() boundary for negative lengths.
            // Such an advance processes at most the first character of the
            // slice.
            let slice_length =
                to_i64(self.byte_offset(self.current_position + characters)) - to_i64(byte);
            if slice_length == 0 || to_i64(line_bytes) + slice_length <= to_i64(byte) {
                return;
            }
        }

        while byte < line_bytes {
            let Some(character) = self.byte(byte) else {
                break;
            };
            if character == b'\t' {
                let chars_to_tab = 4 - (self.column % 4);
                if advance_by_columns && chars_to_tab > characters {
                    self.partially_consumed_tab = true;
                    self.column += characters;

                    break;
                }

                self.column += chars_to_tab;
                characters -= if advance_by_columns { chars_to_tab } else { 1 };
            } else {
                self.column += 1;
                characters -= 1;
            }

            self.partially_consumed_tab = false;
            self.current_position += 1;

            byte += match character {
                0..0x80 => 1,
                0x80..0xe0 => 2,
                0xe0..0xf0 => 3,
                _ => 4,
            };

            if characters <= 0 {
                break;
            }
        }
    }

    /// `advanceBySpaceOrTab()`: advances one column over a space or tab.
    pub fn advance_by_space_or_tab(&mut self) -> bool {
        if matches!(self.get_current_character(), Some(" " | "\t")) {
            self.advance_by(1, true);

            return true;
        }

        false
    }

    /// `advanceToNextNonSpaceOrTab()`: the number of characters advanced.
    pub fn advance_to_next_non_space_or_tab(&mut self) -> i64 {
        let new_position = self
            .next_non_space_cache
            .unwrap_or_else(|| self.get_next_non_space_position());
        if new_position == self.current_position {
            return 0;
        }

        self.advance_by(new_position - self.current_position, false);
        self.partially_consumed_tab = false;

        // We've just advanced to where that non-space is, so any subsequent
        // calls to find the next one will always return the current position.
        self.next_non_space_cache = Some(self.current_position);
        self.indent = 0;

        self.current_position - self.previous_position
    }

    /// `advanceToNextNonSpaceOrNewline()`: over spaces and at most one
    /// newline; the number of characters advanced.
    pub fn advance_to_next_non_space_or_newline(&mut self) -> i64 {
        // Optimization: Avoid the regex if we know there are no spaces or
        // newlines
        if !matches!(self.get_current_character(), Some(" " | "\n")) {
            self.previous_position = self.current_position;

            return 0;
        }

        let byte_offset = self.byte_offset(self.current_position);

        let mut increment = self.spaces_at(byte_offset);
        let after = byte_offset + usize::try_from(increment).unwrap_or(0);
        if self.byte(after) == Some(b'\n') {
            increment += 1;
            increment += self.spaces_at(after + 1);
        }

        self.advance_by(increment, false);

        self.current_position - self.previous_position
    }

    /// `advanceToEnd()`: the number of characters advanced.
    pub const fn advance_to_end(&mut self) -> i64 {
        self.previous_position = self.current_position;
        self.next_non_space_cache = None;

        self.current_position = self.length;

        self.current_position - self.previous_position
    }

    /// `getRemainder()`: the rest of the line, a partially consumed tab
    /// written as the spaces left of it.
    pub fn get_remainder(&self) -> String {
        if self.current_position >= self.length {
            return String::new();
        }

        let mut prefix = String::new();
        let mut position = self.current_position;
        if self.partially_consumed_tab {
            position += 1;
            let chars_to_tab = 4 - (self.column % 4);
            prefix = " ".repeat(usize::try_from(chars_to_tab).unwrap_or(0));
        }

        prefix + self.line.get(self.byte_offset(position)..).unwrap_or("")
    }

    /// `getLine()`.
    pub fn get_line(&self) -> &str {
        &self.line
    }

    /// `isAtEnd()`.
    pub const fn is_at_end(&self) -> bool {
        self.current_position >= self.length
    }

    /// `match($regex)`: matches the remainder and advances past the match.
    ///
    /// # Errors
    ///
    /// A pattern this port cannot compile.
    pub fn match_regex(&mut self, regex: &str) -> Result<Option<String>> {
        let subject = self.get_remainder();

        let Some((matched, byte_offset)) = preg::find(regex, &subject, 0)? else {
            return Ok(None);
        };

        let offset = mb::strlen(subject.get(..byte_offset).unwrap_or(""));
        let match_length = mb::strlen(&matched);

        let mut advance = offset + match_length;

        // The remainder we matched against had any partially-consumed tab
        // expanded into spaces, so those columns must be advanced by column
        // instead of by character.
        if self.partially_consumed_tab {
            let chars_to_tab = 4 - (self.column % 4);
            if advance < chars_to_tab {
                self.advance_by(advance, true);

                return Ok(Some(matched));
            }

            self.advance_by(chars_to_tab, true);
            advance -= chars_to_tab;
        }

        self.advance_by(advance, false);

        Ok(Some(matched))
    }

    /// `matchInPlace($regex)`: matches the line from the position (so `\G`
    /// anchors there) and advances past the match.
    ///
    /// # Errors
    ///
    /// A pattern this port cannot compile.
    pub fn match_in_place(&mut self, regex: &str) -> Result<Option<String>> {
        // A partially-consumed tab means the remainder differs from the
        // underlying line (the leftover tab expands into spaces), so no byte
        // offset can represent the cursor.
        if self.partially_consumed_tab {
            return self.match_regex(regex);
        }

        let byte_position = self.byte_offset(self.current_position);

        let Some((matched, byte_offset)) = preg::find(regex, &self.line, byte_position)? else {
            return Ok(None);
        };

        let offset = mb::strlen(self.line.get(byte_position..byte_offset).unwrap_or(""));
        let match_length = mb::strlen(&matched);

        self.advance_by(offset + match_length, false);

        Ok(Some(matched))
    }

    /// `saveState()`.
    pub const fn save_state(&self) -> CursorState {
        CursorState {
            current_position: self.current_position,
            previous_position: self.previous_position,
            next_non_space_cache: self.next_non_space_cache,
            indent: self.indent,
            column: self.column,
            partially_consumed_tab: self.partially_consumed_tab,
        }
    }

    /// `restoreState($state)`.
    pub const fn restore_state(&mut self, state: CursorState) {
        self.current_position = state.current_position;
        self.previous_position = state.previous_position;
        self.next_non_space_cache = state.next_non_space_cache;
        self.indent = state.indent;
        self.column = state.column;
        self.partially_consumed_tab = state.partially_consumed_tab;
    }

    /// `getPosition()`.
    pub const fn get_position(&self) -> i64 {
        self.current_position
    }

    /// `getBytePosition()`.
    pub fn get_byte_position(&self) -> usize {
        self.byte_offset(self.current_position)
    }

    /// `getPreviousText()`: the text the last advance passed.
    pub fn get_previous_text(&self) -> &str {
        let start = self.byte_offset(self.previous_position);
        let end = self.byte_offset(self.current_position);
        self.line.get(start..end.max(start)).unwrap_or("")
    }

    /// `getSubstring($start, $length)`, in characters.
    pub fn get_substring(&self, start: i64, length: Option<i64>) -> String {
        if start < 0 || length.is_some_and(|l| l < 0) {
            return mb::substr(&self.line, start, length);
        }

        if start >= self.length {
            return String::new();
        }

        let start_byte = self.byte_offset(start);

        let end_byte = length.map_or(self.line.len(), |length| {
            self.byte_offset(start + length.min(self.length - start))
        });
        self.line.get(start_byte..end_byte).unwrap_or("").to_owned()
    }

    /// `getColumn()`.
    pub const fn get_column(&self) -> i64 {
        self.column
    }
}
