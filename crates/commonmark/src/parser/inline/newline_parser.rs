//! `NewlineParser`: hard and soft line breaks.
//!
//! Upstream: league/commonmark src/Parser/Inline/NewlineParser.php

use super::{InlineParserInterface, InlineParserMatch};
use crate::environment::Aware;
use crate::exception::Result;
use crate::node::inline::{HARDBREAK, Newline, SOFTBREAK, Text};
use crate::parser::InlineParserContext;

/// `NewlineParser`.
#[derive(Debug, Clone, Copy, Default)]
pub struct NewlineParser;

impl Aware for NewlineParser {}

impl InlineParserInterface for NewlineParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::regex("\\n")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        inline_context.get_cursor().advance_by(1, false);

        // Check previous inline for trailing spaces
        let mut spaces = 0;
        if let Some(last_inline) = inline_context.get_container().last_child()
            && let Some(mut text) = last_inline.downcast_mut::<Text>()
        {
            let trimmed = text.literal.trim_end_matches(' ').to_owned();
            spaces = text.literal.len() - trimmed.len();
            if spaces > 0 {
                text.literal = trimmed;
            }
        }

        let break_type = if spaces >= 2 { HARDBREAK } else { SOFTBREAK };
        inline_context
            .get_container()
            .append_child(&Newline::node(break_type))?;

        Ok(true)
    }
}
