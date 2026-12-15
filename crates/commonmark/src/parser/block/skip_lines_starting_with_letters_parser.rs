//! `SkipLinesStartingWithLettersParser`: no block starts with a letter.
//!
//! Upstream: league/commonmark src/Parser/Block/SkipLinesStartingWithLettersParser.php

use super::{BlockStart, BlockStartParserInterface};
use crate::environment::Aware;
use crate::exception::Result;
use crate::parser::{Cursor, MarkdownParserState};
use crate::util::regex_helper;

/// `SkipLinesStartingWithLettersParser`.
#[derive(Debug, Clone, Copy, Default)]
pub struct SkipLinesStartingWithLettersParser;

impl Aware for SkipLinesStartingWithLettersParser {}

impl BlockStartParserInterface for SkipLinesStartingWithLettersParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        _parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if !cursor.is_indented() && regex_helper::is_letter(cursor.get_next_non_space_character()) {
            cursor.advance_to_next_non_space_or_tab();
            return Ok(Some(BlockStart::abort()));
        }
        Ok(BlockStart::none())
    }
}
