//! `ParagraphParser`: paragraphs, and the link reference definitions at
//! their start.
//!
//! Upstream: league/commonmark src/Parser/Block/ParagraphParser.php

use super::{BlockContinue, BlockContinueParserInterface, SharedBlockContinueParser};
use crate::exception::Result;
use crate::node::Node;
use crate::node::block::Paragraph;
use crate::parser::{Cursor, InlineParserEngine};
use crate::reference::Reference;
use crate::reference::reference_parser::ReferenceParser;

/// `ParagraphParser`.
#[derive(Debug)]
pub struct ParagraphParser {
    block: Node,
    reference_parser: ReferenceParser,
}

impl Default for ParagraphParser {
    fn default() -> Self {
        Self::new()
    }
}

impl ParagraphParser {
    /// `new ParagraphParser()`.
    pub fn new() -> Self {
        Self {
            block: Node::new(Paragraph::default()),
            reference_parser: ReferenceParser::default(),
        }
    }

    /// `getContentString()`.
    pub fn get_content_string(&self) -> String {
        self.reference_parser.get_paragraph_content().to_owned()
    }

    /// `getReferences()`.
    pub fn get_references(&mut self) -> Vec<Reference> {
        self.reference_parser.get_references()
    }
}

impl BlockContinueParserInterface for ParagraphParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn can_have_lazy_continuation_lines(&self) -> bool {
        true
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        if cursor.is_blank() {
            return Ok(BlockContinue::none());
        }
        Ok(Some(BlockContinue::at(cursor)))
    }

    fn add_line(&mut self, line: &str) -> Result<()> {
        self.reference_parser.parse(line)
    }

    fn close_block(&mut self) -> Result<()> {
        let only = self.reference_parser.has_references()
            && self.reference_parser.get_paragraph_content().is_empty();
        if let Some(mut paragraph) = self.block.downcast_mut::<Paragraph>() {
            paragraph.only_contains_link_reference_definitions = only;
        }
        Ok(())
    }

    fn has_inlines(&self) -> bool {
        true
    }

    fn parse_inlines(&mut self, inline_parser: &mut InlineParserEngine) -> Result<()> {
        let content = self.get_content_string();
        if !content.is_empty() {
            inline_parser.parse(&content, &self.block)?;
        }
        Ok(())
    }
}
