//! `TableOfContentsPlaceholderParser`: a line that is only the
//! configured placeholder.
//!
//! Upstream: league/commonmark src/Extension/TableOfContents/TableOfContentsPlaceholderParser.php

use php2rs_compatibility_tools::regex::preg_quote;
use php2rs_compatibility_tools::value::Value;

use super::node::TableOfContentsPlaceholder;
use crate::config::ReadOnlyConfiguration;
use crate::environment::Aware;
use crate::exception::Result;
use crate::node::Node;
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use crate::parser::{Cursor, MarkdownParserState};
use crate::renderer::ConfigurationSlot;

/// `TableOfContentsPlaceholderParser`.
#[derive(Debug)]
pub struct TableOfContentsPlaceholderParser {
    block: Node,
}

impl Default for TableOfContentsPlaceholderParser {
    fn default() -> Self {
        Self::new()
    }
}

impl TableOfContentsPlaceholderParser {
    /// `new TableOfContentsPlaceholderParser()`.
    pub fn new() -> Self {
        Self {
            block: TableOfContentsPlaceholder::node(),
        }
    }

    /// `TableOfContentsPlaceholderParser::blockStartParser()`.
    pub fn block_start_parser() -> TableOfContentsPlaceholderStartParser {
        TableOfContentsPlaceholderStartParser::default()
    }
}

impl BlockContinueParserInterface for TableOfContentsPlaceholderParser {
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
}

/// The anonymous block start parser of
/// `TableOfContentsPlaceholderParser::blockStartParser()`.
#[derive(Debug, Default)]
pub struct TableOfContentsPlaceholderStartParser {
    config: ConfigurationSlot,
}

const CLASS: &str = "BlockStartParserInterface@anonymous";

impl Aware for TableOfContentsPlaceholderStartParser {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl BlockStartParserInterface for TableOfContentsPlaceholderStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        _parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        let placeholder = self.config.get(CLASS, "table_of_contents/placeholder")?;
        let Value::String(placeholder) = placeholder else {
            return Ok(BlockStart::none());
        };

        // The placeholder must be the only thing on the line. As in a paragraph,
        // up to three spaces may come before it, and any spaces or tabs after it.
        let quoted =
            String::from_utf8_lossy(&preg_quote(placeholder.as_bytes(), Some(b'/'))).into_owned();
        if cursor
            .match_in_place(&format!("/\\G {{0,3}}{quoted}[ \\t]*+$/"))?
            .is_none()
        {
            return Ok(BlockStart::none());
        }

        Ok(Some(
            BlockStart::of(vec![shared(TableOfContentsPlaceholderParser::new())]).at(cursor),
        ))
    }
}
