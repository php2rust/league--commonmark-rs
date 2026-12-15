//! Backslash escapes and hard breaks.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Inline/EscapableParser.php

use crate::environment::Aware;
use crate::exception::Result;
use crate::node::inline::{HARDBREAK, Newline, Text};
use crate::parser::InlineParserContext;
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::util::regex_helper;

/// `EscapableParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct EscapableParser;

impl Aware for EscapableParser {}

impl InlineParserInterface for EscapableParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::string("\\")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let cursor = inline_context.get_cursor();
        let next_char = cursor.peek(1).map(str::to_owned);

        if next_char.as_deref() == Some("\n") {
            cursor.advance_by(2, false);
            inline_context
                .get_container()
                .append_child(&Newline::node(HARDBREAK))?;

            return Ok(true);
        }

        if let Some(next_char) = next_char.filter(|c| regex_helper::is_escapable(c)) {
            cursor.advance_by(2, false);
            inline_context
                .get_container()
                .append_child(&Text::node(next_char))?;

            return Ok(true);
        }

        cursor.advance_by(1, false);
        inline_context
            .get_container()
            .append_child(&Text::node("\\"))?;

        Ok(true)
    }
}
