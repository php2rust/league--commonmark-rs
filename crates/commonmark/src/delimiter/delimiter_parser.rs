//! `DelimiterParser`: the inline parser for the characters of the
//! registered delimiter processors.
//!
//! Upstream: league/commonmark src/Delimiter/DelimiterParser.php

use super::processor::SharedDelimiterProcessor;
use super::{Delimiter, DelimiterProcessorCollection, DelimiterProcessorInterface};
use crate::environment::Aware;
use crate::exception::Result;
use crate::node::inline::Text;
use crate::parser::Cursor;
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

    /// `getCharPastTransparentRuns()`: the first character, starting at the
    /// given offset, that is not part of a transparent delimiter run.
    ///
    /// This also stops at `character` itself, so that no text is scanned more
    /// than once per delimiter character.
    fn get_char_past_transparent_runs(
        &self,
        cursor: &Cursor,
        offset: i64,
        direction: i64,
        character: &str,
    ) -> String {
        let mut offset = offset;
        while let Some(char) = cursor.peek(offset) {
            if char == character {
                return char.to_owned();
            }
            let Some(processor) = self.collection.get_delimiter_processor(char) else {
                return char.to_owned();
            };

            let mut length = 0;
            while cursor.peek(offset) == Some(char) {
                offset += direction;
                length += 1;
            }

            if !Self::is_transparent(&processor, length) {
                return char.to_owned();
            }
        }

        "\n".to_owned()
    }

    fn is_transparent(processor: &SharedDelimiterProcessor, length: i64) -> bool {
        // One character can have several processors, and the run's length
        // decides which of them is used
        let processor = processor.as_staggered().map_or_else(
            || Some(processor.clone()),
            |staggered| staggered.get_processor_for_length(length),
        );

        processor.is_some_and(|p| p.is_transparent() && length >= p.get_min_length())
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

        // Delimiters can also open or close as if the transparent ones next to
        // them were not there
        let before_transparent =
            self.get_char_past_transparent_runs(cursor, -num_delims - 1, -1, &character);
        let after_transparent = self.get_char_past_transparent_runs(cursor, 0, 1, &character);

        let (mut can_open, mut can_close) = Self::determine_can_open_or_close(
            &char_before,
            &char_after,
            &character,
            processor.as_ref(),
        )?;
        if before_transparent != char_before || after_transparent != char_after {
            let (can_open_around, can_close_around) = Self::determine_can_open_or_close(
                &before_transparent,
                &after_transparent,
                &character,
                processor.as_ref(),
            )?;
            can_open |= can_open_around;
            can_close |= can_close_around;
        }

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
