//! ATX and setext headings.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Block/HeadingParser.php src/Extension/CommonMark/Parser/Block/HeadingStartParser.php

use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::block::Heading;
use crate::node::Node;
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use crate::parser::{Cursor, InlineParserEngine, MarkdownParserState};
use crate::util::{mb, preg, regex_helper};

/// `HeadingParser`.
#[derive(Debug)]
pub struct HeadingParser {
    block: Node,
    content: String,
}

impl HeadingParser {
    /// `new HeadingParser($level, $content)`.
    pub fn new(level: i64, content: impl Into<String>) -> Self {
        Self {
            block: Heading::node(level),
            content: content.into(),
        }
    }
}

impl BlockContinueParserInterface for HeadingParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn try_continue(
        &mut self,
        _cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        Ok(BlockContinue::none())
    }

    fn has_inlines(&self) -> bool {
        true
    }

    fn parse_inlines(&mut self, inline_parser: &mut InlineParserEngine) -> Result<()> {
        inline_parser.parse(&self.content, &self.block)
    }
}

/// `HeadingStartParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct HeadingStartParser;

impl Aware for HeadingStartParser {}

impl BlockStartParserInterface for HeadingStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if cursor.is_indented()
            || !matches!(cursor.get_next_non_space_character(), Some("#" | "-" | "="))
        {
            return Ok(BlockStart::none());
        }

        cursor.advance_to_next_non_space_or_tab();

        if let Some(atx_heading) = Self::get_atx_header(cursor)? {
            return Ok(Some(BlockStart::of(vec![shared(atx_heading)]).at(cursor)));
        }

        let setext_heading_level = Self::get_setext_heading_level(cursor)?;
        if setext_heading_level > 0
            && let Some(content) = parser_state.get_paragraph_content()
        {
            cursor.advance_to_end();

            return Ok(Some(
                BlockStart::of(vec![shared(HeadingParser::new(
                    setext_heading_level,
                    content,
                ))])
                .at(cursor)
                .replace_active_block_parser(),
            ));
        }

        Ok(BlockStart::none())
    }
}

impl HeadingStartParser {
    fn get_atx_header(cursor: &mut Cursor) -> Result<Option<HeadingParser>> {
        let Some(matched) =
            regex_helper::match_first("/^#{1,6}(?:[ \\t]+|$)/", &cursor.get_remainder(), 0)?
        else {
            return Ok(None);
        };

        cursor.advance_to_next_non_space_or_tab();
        cursor.advance_by(i64::try_from(matched[0].len()).unwrap_or(i64::MAX), false);

        let level = i64::try_from(mb::trim(&matched[0]).len()).unwrap_or(0);
        let str = cursor.get_remainder();
        let str = preg::replace("/^[ \\t]*#+[ \\t]*$/", "", &str)?;
        let str = preg::replace("/(?<![ \\t])[ \\t]++#++[ \\t]*+$/", "", &str)?;

        Ok(Some(HeadingParser::new(level, str)))
    }

    fn get_setext_heading_level(cursor: &Cursor) -> Result<i64> {
        let Some(matched) =
            regex_helper::match_first("/^(?:=+|-+)[ \\t]*$/", &cursor.get_remainder(), 0)?
        else {
            return Ok(0);
        };

        Ok(if matched[0].starts_with('=') { 1 } else { 2 })
    }
}
