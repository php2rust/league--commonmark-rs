//! Indented code blocks.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Block/IndentedCodeParser.php src/Extension/CommonMark/Parser/Block/IndentedCodeStartParser.php

use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::block::IndentedCode;
use crate::node::Node;
use crate::node::block::Paragraph;
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use crate::parser::cursor::INDENT_LEVEL;
use crate::parser::{Cursor, MarkdownParserState};

/// `IndentedCodeParser`.
#[derive(Debug)]
pub struct IndentedCodeParser {
    block: Node,
    strings: Vec<String>,
}

impl Default for IndentedCodeParser {
    fn default() -> Self {
        Self::new()
    }
}

impl IndentedCodeParser {
    /// `new IndentedCodeParser()`.
    pub fn new() -> Self {
        Self {
            block: Node::new(IndentedCode::default()),
            strings: Vec::new(),
        }
    }
}

impl BlockContinueParserInterface for IndentedCodeParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn try_continue_without_cursor(&mut self, line: &str) -> bool {
        // Anything but four literal spaces (tabs, shorter indents, the line
        // ending the block) goes through the cursor
        let Some(code) = line
            .strip_prefix("    ")
            .or_else(|| line.is_empty().then_some(""))
        else {
            return false;
        };

        self.strings.push(code.to_owned());
        true
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        if cursor.is_indented() {
            cursor.advance_by(INDENT_LEVEL, true);

            return Ok(Some(BlockContinue::at(cursor)));
        }

        if cursor.is_blank() {
            cursor.advance_to_next_non_space_or_tab();

            return Ok(Some(BlockContinue::at(cursor)));
        }

        Ok(BlockContinue::none())
    }

    fn add_line(&mut self, line: &str) -> Result<()> {
        self.strings.push(line.to_owned());
        Ok(())
    }

    fn close_block(&mut self) -> Result<()> {
        let mut lines = self.strings.clone();

        // Note that indented code block cannot be empty, so $lines will
        // always have at least one non-empty element
        while lines
            .last()
            .is_some_and(|line| line.bytes().all(|b| b == b' ' || b == b'\t'))
        {
            lines.pop();
        }

        if let Some(mut code) = self.block.downcast_mut::<IndentedCode>() {
            code.literal = format!("{}\n", lines.join("\n"));
        }
        let count = i64::try_from(lines.len()).unwrap_or(i64::MAX);
        self.block
            .set_end_line(Some(self.block.start_line().unwrap_or(0) + count - 1));
        Ok(())
    }
}

/// `IndentedCodeStartParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct IndentedCodeStartParser;

impl Aware for IndentedCodeStartParser {}

impl BlockStartParserInterface for IndentedCodeStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if !cursor.is_indented() {
            return Ok(BlockStart::none());
        }

        if parser_state
            .get_active_block_parser()
            .borrow()
            .get_block()
            .is::<Paragraph>()
        {
            return Ok(BlockStart::none());
        }

        if cursor.is_blank() {
            return Ok(BlockStart::none());
        }

        cursor.advance_by(INDENT_LEVEL, true);

        Ok(Some(
            BlockStart::of(vec![shared(IndentedCodeParser::new())]).at(cursor),
        ))
    }
}
