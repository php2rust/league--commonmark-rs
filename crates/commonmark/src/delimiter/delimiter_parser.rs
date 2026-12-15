//! `DelimiterParser`: the inline parser for the characters of the
//! registered delimiter processors.
//!
//! Upstream: league/commonmark src/Delimiter/DelimiterParser.php

use super::{Delimiter, DelimiterProcessorCollection, DelimiterProcessorInterface};
use crate::environment::Aware;
use crate::exception::Result;
use crate::node::inline::Text;
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::parser::inline_parser_context::InlineParserContext;
use crate::util::regex_helper;

/// `DelimiterParser`.
#[derive(Debug, Clone)]
pub struct DelimiterParser {
    collection: DelimiterProcessorCollection,
}

impl DelimiterParser {
    /// `new DelimiterParser($collection)`.
    pub const fn new(collection: DelimiterProcessorCollection) -> Self {
        Self { collection }
    }

    fn determine_can_open_or_close(
        char_before: &str,
        char_after: &str,
        character: &str,
        delimiter_processor: &dyn DelimiterProcessorInterface,
    ) -> Result<(bool, bool)> {
        let after_is_whitespace =
            regex_helper::matches(regex_helper::REGEX_UNICODE_WHITESPACE_CHAR, char_after)?;
        let after_is_punctuation =
            regex_helper::matches(regex_helper::REGEX_PUNCTUATION, char_after)?;
        let before_is_whitespace =
            regex_helper::matches(regex_helper::REGEX_UNICODE_WHITESPACE_CHAR, char_before)?;
        let before_is_punctuation =
            regex_helper::matches(regex_helper::REGEX_PUNCTUATION, char_before)?;

        let left_flanking = !after_is_whitespace
            && (!after_is_punctuation || before_is_whitespace || before_is_punctuation);
        let right_flanking = !before_is_whitespace
            && (!before_is_punctuation || after_is_whitespace || after_is_punctuation);

        Ok(if character == "_" {
            (
                left_flanking && (!right_flanking || before_is_punctuation),
                right_flanking && (!left_flanking || after_is_punctuation),
            )
        } else {
            (
                left_flanking && character == delimiter_processor.get_opening_character(),
                right_flanking && character == delimiter_processor.get_closing_character(),
            )
        })
    }
}

impl Aware for DelimiterParser {}

impl InlineParserInterface for DelimiterParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        let characters = self.collection.get_delimiter_characters();
        InlineParserMatch::one_of(&characters.iter().map(String::as_str).collect::<Vec<_>>())
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let character = inline_context.get_full_match().to_owned();
        let mut num_delims = 0;
        let Some(processor) = self.collection.get_delimiter_processor(&character) else {
            // Delimiter processor should never be null here
            return Ok(false);
        };

        let cursor = inline_context.get_cursor();
        let char_before = cursor.peek(-1).unwrap_or("\n").to_owned();

        while cursor.peek(num_delims) == Some(character.as_str()) {
            num_delims += 1;
        }

        if num_delims < processor.get_min_length() {
            return Ok(false);
        }

        cursor.advance_by(num_delims, false);

        let char_after = cursor.get_current_character().unwrap_or("\n").to_owned();
        let position = cursor.get_position();

        let (can_open, can_close) = Self::determine_can_open_or_close(
            &char_before,
            &char_after,
            &character,
            processor.as_ref(),
        )?;

        let literal = character.repeat(usize::try_from(num_delims).unwrap_or(0));
        if !(can_open || can_close) {
            inline_context
                .get_container()
                .append_child(&Text::node(literal))?;
            return Ok(true);
        }

        let node = Text::node_with_delim(literal);
        inline_context.get_container().append_child(&node)?;

        // Add entry to stack to this opener
        let delimiter = Delimiter::new(
            character,
            num_delims,
            node,
            can_open,
            can_close,
            Some(position),
        );
        inline_context.get_delimiter_stack().push(delimiter);

        Ok(true)
    }
}
