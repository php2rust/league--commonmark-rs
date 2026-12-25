//! Thematic breaks.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Block/ThematicBreakParser.php src/Extension/CommonMark/Parser/Block/ThematicBreakStartParser.php

use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::block::ThematicBreak;
use crate::node::Node;
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use crate::parser::{Cursor, MarkdownParserState};

/// `ThematicBreakParser`.
#[derive(Debug)]
pub struct ThematicBreakParser {
    block: Node,
}

impl Default for ThematicBreakParser {
    fn default() -> Self {
        Self::new()
    }
}

impl ThematicBreakParser {
    /// `new ThematicBreakParser()`.
    pub fn new() -> Self {
        Self {
            block: ThematicBreak::node(),
        }
    }
}

impl BlockContinueParserInterface for ThematicBreakParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn try_continue(
        &mut self,
        _cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        // a horizontal rule can never container > 1 line, so fail to match
        Ok(BlockContinue::none())
    }
}

/// `ThematicBreakStartParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ThematicBreakStartParser;

impl Aware for ThematicBreakStartParser {}

impl BlockStartParserInterface for ThematicBreakStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        _parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if cursor.is_indented() {
            return Ok(BlockStart::none());
        }

        let marker = match cursor.get_next_non_space_character() {
            Some("*") => b'*',
            Some("-") => b'-',
            Some("_") => b'_',
            _ => return Ok(BlockStart::none()),
        };

        // No regex here: a line of markers can be long enough to hit PCRE's
        // limits
        let rest = cursor
            .get_line()
            .get(cursor.get_byte_position()..)
            .unwrap_or("");
        if !rest.bytes().all(|b| b == marker || b == b' ' || b == b'\t')
            || rest.bytes().filter(|&b| b == marker).count() < 3
        {
            return Ok(BlockStart::none());
        }

        // Advance to the end of the string, consuming the entire line (of the
        // thematic break)
        cursor.advance_to_end();

        Ok(Some(
            BlockStart::of(vec![shared(ThematicBreakParser::new())]).at(cursor),
        ))
    }
}
