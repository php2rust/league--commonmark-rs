//! Block quotes.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Block/BlockQuoteParser.php src/Extension/CommonMark/Parser/Block/BlockQuoteStartParser.php

use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::block::BlockQuote;
use crate::node::Node;
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use crate::parser::{Cursor, MarkdownParserState};

/// `BlockQuoteParser`.
#[derive(Debug)]
pub struct BlockQuoteParser {
    block: Node,
}

impl Default for BlockQuoteParser {
    fn default() -> Self {
        Self::new()
    }
}

impl BlockQuoteParser {
    /// `new BlockQuoteParser()`.
    pub fn new() -> Self {
        Self {
            block: BlockQuote::node(),
        }
    }
}

impl BlockContinueParserInterface for BlockQuoteParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn is_container(&self) -> bool {
        true
    }

    fn can_contain(&self, _child_block: &Node) -> bool {
        true
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        if !cursor.is_indented() && cursor.get_next_non_space_character() == Some(">") {
            cursor.advance_to_next_non_space_or_tab();
            cursor.advance_by(1, false);
            cursor.advance_by_space_or_tab();

            return Ok(Some(BlockContinue::at(cursor)));
        }

        Ok(BlockContinue::none())
    }
}

/// `BlockQuoteStartParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct BlockQuoteStartParser;

impl Aware for BlockQuoteStartParser {}

impl BlockStartParserInterface for BlockQuoteStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        _parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if cursor.is_indented() {
            return Ok(BlockStart::none());
        }

        if cursor.get_next_non_space_character() != Some(">") {
            return Ok(BlockStart::none());
        }

        cursor.advance_to_next_non_space_or_tab();
        cursor.advance_by(1, false);
        cursor.advance_by_space_or_tab();

        Ok(Some(
            BlockStart::of(vec![shared(BlockQuoteParser::new())]).at(cursor),
        ))
    }
}
