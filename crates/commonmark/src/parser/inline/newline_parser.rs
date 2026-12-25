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
        // Check previous inline for trailing spaces
        let mut spaces = 0;
        if let Some(last_inline) = inline_context.get_container().last_child()
            && let Some(mut text) = last_inline.downcast_mut::<Text>()
        {
            let mut keep = text.literal.trim_end_matches(' ').len();
            spaces = text.literal.len() - keep;

            // The text can end with a space from an entity such as `&#32;`
            // followed by the typed ones, but only the typed spaces count
            // towards a hard break and get removed
            let cursor = inline_context.get_cursor();
            let trailing = i64::try_from(spaces).unwrap_or(i64::MAX);
            if spaces > 0 && cursor.peek(-trailing) != Some(" ") {
                let typed = (1..trailing)
                    .take_while(|&back| cursor.peek(-back) == Some(" "))
                    .count();
                if typed > 0 {
                    keep += spaces - typed;
                    spaces = typed;
                }
            }

            text.literal.truncate(keep);
        }

        inline_context.get_cursor().advance_by(1, false);

        let break_type = if spaces >= 2 { HARDBREAK } else { SOFTBREAK };
        inline_context
            .get_container()
            .append_child(&Newline::node(break_type))?;

        Ok(true)
    }
}
