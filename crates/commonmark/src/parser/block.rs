//! Block parsing: the parsers that start blocks and the parsers that
//! continue them.
//!
//! Upstream: league/commonmark src/Parser/Block/BlockStart.php src/Parser/Block/BlockContinue.php src/Parser/Block/BlockStartParserInterface.php src/Parser/Block/BlockContinueParserInterface.php src/Parser/Block/BlockContinueParserWithInlinesInterface.php src/Parser/Block/BlockContinueParserWithFastPathInterface.php src/Parser/Block/AbstractBlockContinueParser.php

#![expect(
    clippy::disallowed_types,
    reason = "block parsers are shared like PHP objects by the parser, its state and block starts"
)]

pub mod document_block_parser;
pub mod paragraph_parser;
pub mod skip_lines_starting_with_letters_parser;

use std::any::Any;
use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

pub use self::document_block_parser::DocumentBlockParser;
pub use self::paragraph_parser::ParagraphParser;
use super::cursor::{Cursor, CursorState};
use super::inline_parser_engine::InlineParserEngine;
use super::markdown_parser::MarkdownParserState;
use crate::environment::Aware;
use crate::exception::Result;
use crate::node::Node;

/// `BlockContinueParserInterface` (with the optional
/// `BlockContinueParserWithInlinesInterface` and
/// `BlockContinueParserWithFastPathInterface`). The defaults are
/// `AbstractBlockContinueParser`'s.
pub trait BlockContinueParserInterface: AsAnyParser + fmt::Debug {
    /// `getBlock()`.
    fn get_block(&self) -> Node;

    /// `isContainer()`.
    fn is_container(&self) -> bool {
        false
    }

    /// `canHaveLazyContinuationLines()`.
    fn can_have_lazy_continuation_lines(&self) -> bool {
        false
    }

    /// `canContain($childBlock)`.
    fn can_contain(&self, child_block: &Node) -> bool {
        let _ = child_block;
        false
    }

    /// `tryContinue($cursor, $activeBlockParser)`. The active block
    /// parser may be this parser, which is then borrowed.
    ///
    /// # Errors
    ///
    /// When a pattern cannot be matched.
    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>>;

    /// `addLine($line)`.
    ///
    /// # Errors
    ///
    /// When a pattern cannot be matched.
    fn add_line(&mut self, line: &str) -> Result<()> {
        let _ = line;
        Ok(())
    }

    /// `tryContinueWithoutCursor($line)` of a
    /// `BlockContinueParserWithFastPathInterface`: adds the full line to the
    /// block and returns true, or changes nothing and returns false.
    ///
    /// The `MarkdownParser` only calls this when this parser's block is the
    /// only open block besides the document. Accepting a line must have the
    /// same effect as `try_continue()` with a result that is not finalizing,
    /// followed by `add_line()` with the rest of the line. It also skips the
    /// block start parsers, so it is for leaf blocks without lazy
    /// continuation lines only.
    fn try_continue_without_cursor(&mut self, line: &str) -> bool {
        let _ = line;
        false
    }

    /// `closeBlock()`.
    ///
    /// # Errors
    ///
    /// When the block cannot be finished.
    fn close_block(&mut self) -> Result<()> {
        Ok(())
    }

    /// Whether it is a `BlockContinueParserWithInlinesInterface`.
    fn has_inlines(&self) -> bool {
        false
    }

    /// `parseInlines($inlineParser)` of a
    /// `BlockContinueParserWithInlinesInterface`.
    ///
    /// # Errors
    ///
    /// When an inline parser fails.
    fn parse_inlines(&mut self, inline_parser: &mut InlineParserEngine) -> Result<()> {
        let _ = inline_parser;
        Ok(())
    }
}

/// The `Any` view of a block parser, for `instanceof` (implemented for
/// every block parser).
pub trait AsAnyParser {
    /// As `Any`, for downcasting.
    fn as_any(&self) -> &dyn Any;
    /// As `Any`, for downcasting.
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

impl<T: Any> AsAnyParser for T {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// A block parser shared by the parser and its state.
pub type SharedBlockContinueParser = Rc<RefCell<dyn BlockContinueParserInterface>>;

/// Shares `parser`.
pub fn shared(parser: impl BlockContinueParserInterface + 'static) -> SharedBlockContinueParser {
    Rc::new(RefCell::new(parser))
}

/// `BlockStartParserInterface`.
pub trait BlockStartParserInterface: AsAnyParser + Aware + fmt::Debug {
    /// `tryStart($cursor, $parserState)`.
    ///
    /// # Errors
    ///
    /// When a pattern cannot be matched.
    fn try_start(
        &self,
        cursor: &mut Cursor,
        parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>>;
}

/// A block start parser as the environment keeps it.
pub type SharedBlockStartParser = Rc<dyn BlockStartParserInterface>;

/// `BlockStart`: the block parsers a line starts.
#[derive(Debug, Default)]
#[expect(
    clippy::struct_excessive_bools,
    reason = "the fields of PHP's BlockStart"
)]
pub struct BlockStart {
    block_parsers: Vec<SharedBlockContinueParser>,
    cursor_state: Option<CursorState>,
    replace_active_block_parser: bool,
    is_aborting: bool,
    line_offsets: Vec<Option<i64>>,
}

impl BlockStart {
    /// `getBlockParsers()`.
    pub fn get_block_parsers(&self) -> &[SharedBlockContinueParser] {
        &self.block_parsers
    }

    /// `getCursorState()`.
    pub const fn get_cursor_state(&self) -> Option<CursorState> {
        self.cursor_state
    }

    /// `isReplaceActiveBlockParser()`.
    pub const fn is_replace_active_block_parser(&self) -> bool {
        self.replace_active_block_parser
    }

    /// `isAborting()`.
    pub const fn is_aborting(&self) -> bool {
        self.is_aborting
    }

    /// `at($cursor)`.
    #[must_use]
    pub const fn at(mut self, cursor: &Cursor) -> Self {
        self.cursor_state = Some(cursor.save_state());
        self
    }

    /// `replaceActiveBlockParser()`.
    #[must_use]
    pub const fn replace_active_block_parser(mut self) -> Self {
        self.replace_active_block_parser = true;
        self
    }

    /// `withLineOffsets(...$lineOffsets)`: how many lines before the current
    /// one each new block starts, in the same order as the parsers.
    ///
    /// This is for block starts that split up the paragraph they replace.
    /// Without an offset, a block starts where the replaced block did, or on
    /// the current line if nothing is replaced.
    #[must_use]
    pub fn with_line_offsets(mut self, line_offsets: Vec<Option<i64>>) -> Self {
        self.line_offsets = line_offsets;
        self
    }

    /// `getLineOffsets()`.
    pub fn get_line_offsets(&self) -> &[Option<i64>] {
        &self.line_offsets
    }

    /// `BlockStart::none()`.
    pub const fn none() -> Option<Self> {
        None
    }

    /// `BlockStart::of(...$blockParsers)`.
    pub fn of(block_parsers: Vec<SharedBlockContinueParser>) -> Self {
        Self {
            block_parsers,
            ..Self::default()
        }
    }

    /// `BlockStart::abort()`.
    pub fn abort() -> Self {
        Self {
            is_aborting: true,
            ..Self::default()
        }
    }
}

/// `BlockContinue`: how a block continues on a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BlockContinue {
    cursor_state: Option<CursorState>,
    finalize: bool,
}

impl BlockContinue {
    /// `getCursorState()`.
    pub const fn get_cursor_state(&self) -> Option<CursorState> {
        self.cursor_state
    }

    /// `isFinalize()`.
    pub const fn is_finalize(&self) -> bool {
        self.finalize
    }

    /// `BlockContinue::none()`.
    pub const fn none() -> Option<Self> {
        None
    }

    /// `BlockContinue::at($cursor)`.
    pub const fn at(cursor: &Cursor) -> Self {
        Self {
            cursor_state: Some(cursor.save_state()),
            finalize: false,
        }
    }

    /// `BlockContinue::finished()`.
    pub const fn finished() -> Self {
        Self {
            cursor_state: None,
            finalize: true,
        }
    }
}
