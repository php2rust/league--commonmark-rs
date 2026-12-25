//! Fenced code blocks.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Block/FencedCodeParser.php src/Extension/CommonMark/Parser/Block/FencedCodeStartParser.php

use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::block::FencedCode;
use crate::node::Node;
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use crate::parser::{Cursor, MarkdownParserState};
use crate::util::{mb, regex_helper};

/// `FencedCodeParser`.
#[derive(Debug)]
pub struct FencedCodeParser {
    block: Node,
    fence_length: i64,
    fence_char: String,
    fence_offset: i64,
    strings: Vec<String>,
}

impl FencedCodeParser {
    /// `new FencedCodeParser($fenceLength, $fenceChar, $fenceOffset)`.
    pub fn new(fence_length: i64, fence_char: &str, fence_offset: i64) -> Self {
        Self {
            block: Node::new(FencedCode::new(fence_length, fence_char, fence_offset)),
            fence_length,
            fence_char: fence_char.to_owned(),
            fence_offset,
            strings: Vec::new(),
        }
    }
}

impl BlockContinueParserInterface for FencedCodeParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn try_continue_without_cursor(&mut self, line: &str) -> bool {
        // An indented fence strips up to its offset from each line, which
        // needs the cursor's column tracking. Only lines containing the fence
        // character could close the block.
        if self.fence_offset != 0 || line.contains(self.fence_char.as_str()) {
            return false;
        }

        self.strings.push(line.to_owned());
        true
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        // Check for closing code fence
        if !cursor.is_indented()
            && cursor.get_next_non_space_character() == Some(self.fence_char.as_str())
        {
            let position = usize::try_from(cursor.get_next_non_space_position()).unwrap_or(0);
            let matched = regex_helper::match_first(
                "/^(?:`{3,}|~{3,})(?=[ \\t]*$)/",
                cursor.get_line(),
                position,
            )?;
            if let Some(matched) = matched
                && i64::try_from(matched[0].len()).unwrap_or(i64::MAX) >= self.fence_length
            {
                // closing fence - we're at end of line, so we can finalize
                // now
                return Ok(Some(BlockContinue::finished()));
            }
        }

        // Skip optional spaces of fence offset, counting columns instead of
        // characters so that tabs are only partially consumed when needed
        let mut fence_offset = self.fence_offset;
        while fence_offset > 0 && cursor.advance_by_space_or_tab() {
            fence_offset -= 1;
        }

        Ok(Some(BlockContinue::at(cursor)))
    }

    fn add_line(&mut self, line: &str) -> Result<()> {
        self.strings.push(line.to_owned());
        Ok(())
    }

    fn close_block(&mut self) -> Result<()> {
        // first line becomes info string
        let first_line = self.strings.first().map_or("", String::as_str);
        let info = regex_helper::unescape(mb::trim(first_line))?;

        let literal = if self.strings.len() == 1 {
            String::new()
        } else {
            format!("{}\n", self.strings.get(1..).unwrap_or_default().join("\n"))
        };

        if let Some(mut code) = self.block.downcast_mut::<FencedCode>() {
            code.info = Some(info);
            code.literal = literal;
        }
        Ok(())
    }
}

/// `FencedCodeStartParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct FencedCodeStartParser;

impl Aware for FencedCodeStartParser {}

impl BlockStartParserInterface for FencedCodeStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        _parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if cursor.is_indented() || !matches!(cursor.get_next_non_space_character(), Some("`" | "~"))
        {
            return Ok(BlockStart::none());
        }

        let indent = cursor.get_indent();
        // The lookahead is possessive so a long info string can't hit PCRE's
        // backtrack limit. (the regex port would still hit its limit on the
        // lookahead `(?![^`]*+`)`, so that check is made on the rest of the
        // line instead: the quantifiers are possessive, so a failed
        // lookahead fails the whole match.)
        let state = cursor.save_state();
        let Some(fence) = cursor.match_in_place("/\\G[ \\t]*+(?:`{3,}+|~{3,}+)/")? else {
            return Ok(BlockStart::none());
        };
        if fence.ends_with('`') && cursor.get_remainder().contains('`') {
            cursor.restore_state(state);

            return Ok(BlockStart::none());
        }

        // fenced code block
        let fence = fence.trim_start_matches([' ', '\t']);
        let length = i64::try_from(fence.len()).unwrap_or(i64::MAX);

        Ok(Some(
            BlockStart::of(vec![shared(FencedCodeParser::new(
                length,
                &fence[..1],
                indent,
            ))])
            .at(cursor),
        ))
    }
}
