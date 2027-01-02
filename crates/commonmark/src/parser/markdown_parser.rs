//! `MarkdownParser`: turns Markdown into a document tree, line by line,
//! then runs the inline parsers over the closed blocks.
//!
//! Upstream: league/commonmark src/Parser/MarkdownParser.php src/Parser/MarkdownParserInterface.php src/Parser/MarkdownParserState.php src/Parser/MarkdownParserStateInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "block parsers and the reference map are shared like PHP objects"
)]

use std::cell::RefCell;
use std::rc::Rc;

use php2rs_compatibility_tools::value::ops;

use super::block::{
    BlockStart, DocumentBlockParser, ParagraphParser, SharedBlockContinueParser, shared,
};
use super::{Cursor, InlineParserEngine};
use crate::environment::EnvironmentRef;
use crate::event::{DocumentParsedEvent, DocumentPreParsedEvent};
use crate::exception::{Error, Result};
use crate::input::MarkdownInput;
use crate::node::Node;
use crate::node::block::Paragraph;
use crate::reference::{MemoryLimitedReferenceMap, Reference, ReferenceMap, SharedReferenceMap};

/// `MarkdownParser`.
#[derive(Debug)]
pub struct MarkdownParser {
    environment: EnvironmentRef,
    max_nesting_level: i64,
    reference_map: SharedReferenceMap,
    line_number: i64,
    cursor: Cursor,
    active_block_parsers: Vec<SharedBlockContinueParser>,
    closed_block_parsers: Vec<SharedBlockContinueParser>,
}

impl MarkdownParser {
    /// `new MarkdownParser($environment)`.
    pub fn new(environment: EnvironmentRef) -> Self {
        Self {
            environment,
            max_nesting_level: i64::MAX,
            reference_map: Rc::new(RefCell::new(ReferenceMap::default())),
            line_number: 0,
            cursor: Cursor::new(""),
            active_block_parsers: Vec::new(),
            closed_block_parsers: Vec::new(),
        }
    }

    fn initialize(&mut self) -> Result<()> {
        self.reference_map = Rc::new(RefCell::new(ReferenceMap::default()));
        self.line_number = 0;
        self.active_block_parsers = Vec::new();
        self.closed_block_parsers = Vec::new();

        self.max_nesting_level = ops::to_int(
            &self
                .environment
                .get_configuration()
                .get("max_nesting_level")?,
        );
        Ok(())
    }

    /// `parse($input)`: the `Document` node.
    ///
    /// # Errors
    ///
    /// `UnexpectedEncodingException` for input that is not UTF-8, or the
    /// error of a parser or an event listener.
    pub fn parse(&mut self, input: &[u8]) -> Result<Node> {
        self.initialize()?;

        let document_parser = shared(DocumentBlockParser::new(self.reference_map.clone()));
        let document = document_parser.borrow().get_block();
        self.activate_block_parser(document_parser);

        let mut pre_parsed_event =
            DocumentPreParsedEvent::new(document.clone(), MarkdownInput::new(input, 0)?);
        self.environment.dispatch(&mut pre_parsed_event)?;
        let markdown_input = pre_parsed_event.into_markdown();

        let mut parsed_size = 0;
        for (line_number, line) in markdown_input.get_lines() {
            self.line_number = line_number;
            self.parse_line(line)?;
            parsed_size += line.len() + 1;
        }

        // finalizeAndProcess
        self.close_block_parsers(self.active_block_parsers.len(), self.line_number)?;
        // A listener may have replaced the input with a longer one, whose
        // content doesn't have to match its lines. The size of those is
        // approximate: one byte per line ending, and none after the last line.
        let input_size = input.len().max(parsed_size.saturating_sub(1));
        self.process_inlines(i64::try_from(input_size).unwrap_or(i64::MAX))?;

        self.environment
            .dispatch(&mut DocumentParsedEvent::new(document.clone()))?;

        Ok(document)
    }

    /// Analyze a line of text and update the document appropriately. We
    /// parse markdown text by calling this on each line of input, then
    /// finalizing the document.
    fn parse_line(&mut self, line: &str) -> Result<()> {
        // replace NUL characters for security
        let line = line.replace('\0', "\u{FFFD}");

        // Only a top-level block may skip the cursor; nested blocks need
        // their containers to consume prefixes first.
        if let [_, parser] = self.active_block_parsers.as_slice()
            && parser.borrow_mut().try_continue_without_cursor(&line)
        {
            return Ok(());
        }

        self.cursor = Cursor::new(&line);

        let Some(matches) = self.parse_block_continuation()? else {
            return Ok(());
        };

        let mut unmatched_blocks = self.active_block_parsers.len() - matches;
        let mut block_parser = Rc::clone(&self.active_block_parsers[matches - 1]);
        // Active blocks are nested in each other, so this avoids walking up
        // the tree for every new block
        let mut nesting_level = matches - 1;
        let mut started_new_block = false;

        // Unless last matched container is a code block, try new container
        // starts, adding children to the last matched container:
        let mut try_block_starts = {
            let parser = block_parser.borrow();
            parser.get_block().is::<Paragraph>() || parser.is_container()
        };
        while try_block_starts {
            // this is a little performance optimization
            if self.cursor.is_blank() {
                self.cursor.advance_to_end();
                break;
            }

            if i64::try_from(nesting_level).unwrap_or(i64::MAX) >= self.max_nesting_level {
                break;
            }

            let block_start = self.find_block_start(&block_parser)?;
            let Some(block_start) = block_start.filter(|start| !start.is_aborting()) else {
                self.cursor.advance_to_next_non_space_or_tab();
                break;
            };

            if let Some(state) = block_start.get_cursor_state() {
                self.cursor.restore_state(state);
            }

            started_new_block = true;

            // We're starting a new block. If we have any previous blocks that
            // need to be closed, we need to do it now.
            if unmatched_blocks > 0 {
                self.close_block_parsers(unmatched_blocks, self.line_number - 1)?;
                unmatched_blocks = 0;
            }

            let old_block_line_start = if block_start.is_replace_active_block_parser() {
                self.prepare_active_block_parser_for_replacement()?
            } else {
                None
            };

            let line_offsets = block_start.get_line_offsets();
            for (i, new_block_parser) in block_start.get_block_parsers().iter().enumerate() {
                let start_line = line_offsets
                    .get(i)
                    .copied()
                    .flatten()
                    .map_or(old_block_line_start, |offset| {
                        Some(self.line_number - offset)
                    });
                block_parser = self.add_child(Rc::clone(new_block_parser), start_line)?;
                try_block_starts = new_block_parser.borrow().is_container();
            }

            nesting_level = self.active_block_parsers.len() - 1;
        }

        // What remains at the offset is a text line. Add the text to the
        // appropriate block.

        // First check for a lazy paragraph continuation:
        if !started_new_block
            && !self.cursor.is_blank()
            && self
                .get_active_block_parser()?
                .borrow()
                .can_have_lazy_continuation_lines()
        {
            let remainder = self.cursor.get_remainder();
            self.get_active_block_parser()?
                .borrow_mut()
                .add_line(&remainder)?;
        } else {
            // finalize any blocks not matched
            if unmatched_blocks > 0 {
                self.close_block_parsers(unmatched_blocks, self.line_number - 1)?;
            }

            if !block_parser.borrow().is_container() {
                let remainder = self.cursor.get_remainder();
                self.get_active_block_parser()?
                    .borrow_mut()
                    .add_line(&remainder)?;
            } else if !self.cursor.is_blank() {
                self.add_child(shared(ParagraphParser::new()), None)?;
                let remainder = self.cursor.get_remainder();
                self.get_active_block_parser()?
                    .borrow_mut()
                    .add_line(&remainder)?;
            }
        }
        Ok(())
    }

    fn parse_block_continuation(&mut self) -> Result<Option<usize>> {
        // For each containing block, try to parse the associated line start.
        // The document will always match, so we can skip the first block
        // parser and start at 1 matches
        let mut matches = 1;
        let mut i = 1;
        while i < self.active_block_parsers.len() {
            let block_parser = Rc::clone(&self.active_block_parsers[i]);
            let active = self.get_active_block_parser()?;
            let mut cursor = self.cursor.clone();
            let block_continue = block_parser
                .borrow_mut()
                .try_continue(&mut cursor, &active)?;
            let Some(block_continue) = block_continue else {
                break;
            };

            if block_continue.is_finalize() {
                self.close_block_parsers(self.active_block_parsers.len() - i, self.line_number)?;

                return Ok(None);
            }

            if let Some(state) = block_continue.get_cursor_state() {
                self.cursor.restore_state(state);
            }

            matches += 1;
            i += 1;
        }

        Ok(Some(matches))
    }

    fn find_block_start(
        &self,
        last_matched_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockStart>> {
        let matched_block_parser = MarkdownParserState::new(
            self.get_active_block_parser()?,
            Rc::clone(last_matched_block_parser),
        );

        for block_start_parser in self.environment.get_block_start_parsers()? {
            let mut cursor = self.cursor.clone();
            if let Some(result) =
                block_start_parser.try_start(&mut cursor, &matched_block_parser)?
            {
                return Ok(Some(result));
            }
        }

        Ok(None)
    }

    fn close_block_parsers(&mut self, count: usize, end_line_number: i64) -> Result<()> {
        for _ in 0..count {
            let block_parser = self.deactivate_block_parser()?;
            self.finalize(&block_parser, end_line_number)?;

            if block_parser.borrow().has_inlines() {
                // Remember for inline parsing
                self.closed_block_parsers.push(block_parser);
            }
        }
        Ok(())
    }

    /// Finalize a block. Close it and do any necessary postprocessing,
    /// e.g. creating `string_content` from strings, setting the 'tight' or
    /// 'loose' status of a list, and parsing the beginnings of paragraphs
    /// for reference definitions.
    fn finalize(
        &self,
        block_parser: &SharedBlockContinueParser,
        end_line_number: i64,
    ) -> Result<()> {
        self.update_reference_map_from(block_parser);

        let mut parser = block_parser.borrow_mut();
        parser.get_block().set_end_line(Some(end_line_number));
        parser.close_block()
    }

    /// Walk through a block & children recursively, parsing string content
    /// into inline content where appropriate.
    fn process_inlines(&self, input_size: i64) -> Result<()> {
        let limited: SharedReferenceMap = Rc::new(RefCell::new(MemoryLimitedReferenceMap::new(
            self.reference_map.clone(),
            input_size,
        )));
        let mut p = InlineParserEngine::new(Rc::clone(&self.environment), limited)?;

        for block_parser in &self.closed_block_parsers {
            block_parser.borrow_mut().parse_inlines(&mut p)?;
        }
        Ok(())
    }

    /// Add block of type tag as a child of the tip. If the tip can't accept
    /// children, close and finalize it and try its parent, and so on til we
    /// find a block that can accept children.
    fn add_child(
        &mut self,
        block_parser: SharedBlockContinueParser,
        start_line_number: Option<i64>,
    ) -> Result<SharedBlockContinueParser> {
        let block = block_parser.borrow().get_block();
        let start_line = start_line_number.unwrap_or(self.line_number);
        block.set_start_line(Some(start_line));

        while !self.get_active_block_parser()?.borrow().can_contain(&block) {
            self.close_block_parsers(1, start_line - 1)?;
        }

        self.get_active_block_parser()?
            .borrow()
            .get_block()
            .append_child(&block)?;
        self.activate_block_parser(Rc::clone(&block_parser));

        Ok(block_parser)
    }

    fn activate_block_parser(&mut self, block_parser: SharedBlockContinueParser) {
        self.active_block_parsers.push(block_parser);
    }

    fn deactivate_block_parser(&mut self) -> Result<SharedBlockContinueParser> {
        self.active_block_parsers.pop().ok_or_else(|| {
            Error::ParserLogic("The last block parser should not be deactivated".to_owned())
        })
    }

    /// The line number where the old block started.
    fn prepare_active_block_parser_for_replacement(&mut self) -> Result<Option<i64>> {
        // Note that we don't want to parse inlines or finalize this block,
        // as it's getting replaced.
        let old = self.deactivate_block_parser()?;

        self.update_reference_map_from(&old);

        let block = old.borrow().get_block();
        block.detach();

        Ok(block.start_line())
    }

    /// The references of a `ParagraphParser`.
    fn update_reference_map_from(&self, block_parser: &SharedBlockContinueParser) {
        let references = {
            let mut parser = block_parser.borrow_mut();
            let any = parser.as_any_mut();
            match any.downcast_mut::<ParagraphParser>() {
                Some(paragraph) => paragraph.get_references(),
                None => return,
            }
        };
        self.update_reference_map(references);
    }

    fn update_reference_map(&self, references: Vec<Reference>) {
        let mut map = self.reference_map.borrow_mut();
        for reference in references {
            if !map.contains(reference.get_label()) {
                map.add(reference);
            }
        }
    }

    /// `getActiveBlockParser()`.
    ///
    /// # Errors
    ///
    /// `ParserLogicException` when no block parser is active.
    pub fn get_active_block_parser(&self) -> Result<SharedBlockContinueParser> {
        self.active_block_parsers
            .last()
            .cloned()
            .ok_or_else(|| Error::ParserLogic("No active block parsers are available".to_owned()))
    }
}

/// `MarkdownParserState`: what a block start parser may know of the
/// parser.
#[derive(Debug)]
pub struct MarkdownParserState {
    active_block_parser: SharedBlockContinueParser,
    last_matched_block_parser: SharedBlockContinueParser,
}

impl MarkdownParserState {
    /// `new MarkdownParserState($activeBlockParser, $lastMatchedBlockParser)`.
    pub const fn new(
        active_block_parser: SharedBlockContinueParser,
        last_matched_block_parser: SharedBlockContinueParser,
    ) -> Self {
        Self {
            active_block_parser,
            last_matched_block_parser,
        }
    }

    /// `getActiveBlockParser()`.
    pub const fn get_active_block_parser(&self) -> &SharedBlockContinueParser {
        &self.active_block_parser
    }

    /// `getLastMatchedBlockParser()`.
    pub const fn get_last_matched_block_parser(&self) -> &SharedBlockContinueParser {
        &self.last_matched_block_parser
    }

    /// `getParagraphContent()`.
    pub fn get_paragraph_content(&self) -> Option<String> {
        let parser = self.last_matched_block_parser.borrow();
        let paragraph_parser = parser.as_any().downcast_ref::<ParagraphParser>()?;
        let content = paragraph_parser.get_content_string();

        (!content.is_empty()).then_some(content)
    }
}
