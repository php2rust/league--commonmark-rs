//! HTML blocks.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Block/HtmlBlockParser.php src/Extension/CommonMark/Parser/Block/HtmlBlockStartParser.php

use std::mem;

use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::block::HtmlBlock;
use crate::extension::common_mark::node::block::html_block::{
    TYPE_5_CDATA, TYPE_6_BLOCK_ELEMENT, TYPE_7_MISC_ELEMENT,
};
use crate::node::Node;
use crate::node::block::Paragraph;
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use crate::parser::{Cursor, MarkdownParserState};
use crate::util::{preg, regex_helper};

/// `HtmlBlockParser`.
#[derive(Debug)]
pub struct HtmlBlockParser {
    block: Node,
    block_type: i64,
    content: String,
    finished: bool,
}

impl HtmlBlockParser {
    /// `new HtmlBlockParser($blockType)`.
    pub fn new(block_type: i64) -> Self {
        Self {
            block: Node::new(HtmlBlock::new(block_type)),
            block_type,
            content: String::new(),
            finished: false,
        }
    }
}

impl BlockContinueParserInterface for HtmlBlockParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        if self.finished {
            return Ok(BlockContinue::none());
        }

        if cursor.is_blank()
            && matches!(self.block_type, TYPE_6_BLOCK_ELEMENT | TYPE_7_MISC_ELEMENT)
        {
            return Ok(BlockContinue::none());
        }

        Ok(Some(BlockContinue::at(cursor)))
    }

    fn add_line(&mut self, line: &str) -> Result<()> {
        if !self.content.is_empty() {
            self.content.push('\n');
        }

        self.content.push_str(line);

        // Check for end condition
        if self.block_type <= TYPE_5_CDATA
            && preg::is_match(
                regex_helper::get_html_block_close_regex(self.block_type)?,
                line,
            )?
        {
            self.finished = true;
        }
        Ok(())
    }

    fn close_block(&mut self) -> Result<()> {
        if let Some(mut block) = self.block.downcast_mut::<HtmlBlock>() {
            block.literal = mem::take(&mut self.content);
        }
        self.content.clear();
        Ok(())
    }
}

/// `HtmlBlockStartParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct HtmlBlockStartParser;

impl Aware for HtmlBlockStartParser {}

impl BlockStartParserInterface for HtmlBlockStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if cursor.is_indented() || cursor.get_next_non_space_character() != Some("<") {
            return Ok(BlockStart::none());
        }

        let mut tmp_cursor = cursor.clone();
        tmp_cursor.advance_to_next_non_space_or_tab();
        let line = tmp_cursor.get_remainder();

        for block_type in 1..=7 {
            let matched = regex_helper::match_at(
                regex_helper::get_html_block_open_regex(block_type)?,
                &line,
                0,
            )?;

            if matched.is_some() && (block_type < 7 || Self::is_type7_block_allowed(parser_state)) {
                return Ok(Some(
                    BlockStart::of(vec![shared(HtmlBlockParser::new(block_type))]).at(cursor),
                ));
            }
        }

        Ok(BlockStart::none())
    }
}

impl HtmlBlockStartParser {
    fn is_type7_block_allowed(parser_state: &MarkdownParserState) -> bool {
        // Type 7 blocks can't interrupt paragraphs
        if parser_state
            .get_last_matched_block_parser()
            .borrow()
            .get_block()
            .is::<Paragraph>()
        {
            return false;
        }

        // Even lazy ones. Other blocks that accept lazy continuation lines,
        // such as tables, are not paragraphs, so they can be interrupted.
        !parser_state
            .get_active_block_parser()
            .borrow()
            .get_block()
            .is::<Paragraph>()
    }
}
