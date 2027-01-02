//! The footnote parsers: definitions (blocks), references and anonymous
//! (inline) footnotes.
//!
//! Upstream: league/commonmark src/Extension/Footnote/Parser/AnonymousFootnoteRefParser.php src/Extension/Footnote/Parser/FootnoteBangParser.php src/Extension/Footnote/Parser/FootnoteParser.php src/Extension/Footnote/Parser/FootnoteRefParser.php src/Extension/Footnote/Parser/FootnoteStartParser.php

use std::cell::RefCell;

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, ops};

use super::bracket_scanner::{Bracket, BracketScanner};
use super::node::{Footnote, FootnoteRef};
use crate::config::ReadOnlyConfiguration;
use crate::environment::{Aware, WeakEnvironment};
use crate::exception::Result;
use crate::node::Node;
use crate::node::inline::Text;
use crate::normalizer::NormalizerObject;
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    ParagraphParser, SharedBlockContinueParser, shared,
};
use crate::parser::cursor::INDENT_LEVEL;
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::parser::{Cursor, InlineParserContext, MarkdownParserState};
use crate::reference::Reference;
use crate::renderer::ConfigurationSlot;
use crate::util::{link_parser_helper, preg};

/// `$this->config->get('footnote/footnote_id_prefix')` as a string.
fn footnote_id_prefix(config: &ConfigurationSlot, class: &str) -> Result<String> {
    let value = config.get(class, "footnote/footnote_id_prefix")?;
    Ok(ops::to_string(&value).map_or_default(|s| s.to_string_lossy().into_owned()))
}

/// `AnonymousFootnoteRefParser`: `^[text]`.
#[derive(Debug, Default)]
pub struct AnonymousFootnoteRefParser {
    environment: RefCell<WeakEnvironment>,
    config: ConfigurationSlot,
    slug_normalizer: RefCell<Option<Object>>,
    brackets: BracketScanner,
}

const ANONYMOUS_FOOTNOTE_REF_PARSER: &str =
    "League\\CommonMark\\Extension\\Footnote\\Parser\\AnonymousFootnoteRefParser";

impl Aware for AnonymousFootnoteRefParser {
    fn set_environment(&self, environment: &WeakEnvironment) {
        environment.clone_into(&mut self.environment.borrow_mut());
    }

    // setEnvironment() reads the configuration and the slug normalizer; the
    // environment arrives first, then its configuration.
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        let environment = self.environment.borrow().upgrade();
        if let Some(environment) = environment {
            self.config.set(&environment.get_configuration());
            *self.slug_normalizer.borrow_mut() = Some(environment.get_slug_normalizer()?);
        } else {
            self.config.set(configuration);
        }
        Ok(())
    }
}

impl AnonymousFootnoteRefParser {
    /// `findEnd($inlineContext)`: the position of the `]` which ends the note
    /// starting at the cursor.
    ///
    /// The note may contain bracket pairs, such as links or citations;
    /// otherwise it ends at the first `]`. Looking for pairs stops at the next
    /// `^[`, so that text is not searched again for each unclosed note.
    fn find_end(&self, inline_context: &mut InlineParserContext) -> Result<Option<i64>> {
        let mut first_closer = None;
        let mut is_pairing = true;
        let mut is_in_pair = false;

        while is_pairing || first_closer.is_none() {
            let Some(bracket) = self.brackets.next(inline_context)? else {
                break;
            };

            if bracket == Bracket::Close {
                let closer = inline_context.get_cursor().get_position() - 1;
                if is_pairing && !is_in_pair {
                    return Ok(Some(closer));
                }

                first_closer = first_closer.or(Some(closer));
                is_in_pair = false;
                self.brackets.skip_link_destination(inline_context)?;
            } else if bracket == Bracket::OpenNote || is_in_pair {
                is_pairing = false;
            } else {
                is_in_pair = true;
            }
        }

        Ok(first_closer)
    }

    fn create_reference(&self, label: &str) -> Result<Reference> {
        let mut context = PhpArray::new();
        context.insert("length", Value::Int(20));
        let normalizer = self.slug_normalizer.borrow().clone();
        let ref_label = normalizer
            .as_ref()
            .and_then(|normalizer| normalizer.downcast_ref::<NormalizerObject>())
            .and_then(|normalizer| normalizer.with(|n| n.normalize(label, &context)))
            .unwrap_or_default();

        Ok(Reference::new(
            &ref_label,
            &format!(
                "#{}{ref_label}",
                footnote_id_prefix(&self.config, ANONYMOUS_FOOTNOTE_REF_PARSER)?
            ),
            label,
        ))
    }
}

impl InlineParserInterface for AnonymousFootnoteRefParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::regex(r"\^\[(?!\])")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let length = inline_context.get_full_match_length();
        let cursor = inline_context.get_cursor();
        let previous_state = cursor.save_state();
        cursor.advance_by(length, false);

        let start = cursor.get_position();
        let end = self.find_end(inline_context)?;
        let cursor = inline_context.get_cursor();
        cursor.restore_state(previous_state);

        let Some(end) = end else {
            return Ok(false);
        };

        let label = cursor.get_substring(start, Some(end - start));
        cursor.advance_by(end + 1 - cursor.get_position(), false);

        let reference = self.create_reference(&label)?;
        inline_context
            .get_container()
            .append_child(&FootnoteRef::node(reference, Some(label)))?;

        Ok(true)
    }
}

/// `FootnoteBangParser`: treats the `!` before a footnote reference as text,
/// unless it starts an image.
#[derive(Debug, Default, Clone, Copy)]
pub struct FootnoteBangParser;

impl Aware for FootnoteBangParser {}

impl FootnoteBangParser {
    fn is_image(inline_context: &mut InlineParserContext) -> Result<bool> {
        let mut label = inline_context
            .get_sub_matches()
            .first()
            .cloned()
            .unwrap_or_default();
        let length = inline_context.get_full_match_length();
        let cursor = inline_context.get_cursor();
        let previous_state = cursor.save_state();
        cursor.advance_by(length, false);

        let mut is_image = link_parser_helper::parse_inline_link(cursor)?.is_some();
        if !is_image {
            let start = cursor.get_position() + 1;
            let length = link_parser_helper::parse_link_label(cursor)? - 2;
            if length > 0 {
                label = cursor.get_substring(start, Some(length));
            }

            is_image = inline_context.get_reference_map().borrow().contains(&label);
        }

        inline_context.get_cursor().restore_state(previous_state);

        Ok(is_image)
    }
}

impl InlineParserInterface for FootnoteBangParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        // Labels with these other characters could end at a different bracket
        // than the first one
        InlineParserMatch::regex(r"!\[(\^[^\s\[\]\\`<{]++)\]")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        if Self::is_image(inline_context)? {
            return Ok(false);
        }

        inline_context.get_cursor().advance_by(1, false);
        inline_context
            .get_container()
            .append_child(&Text::node("!"))?;

        Ok(true)
    }
}

/// `FootnoteParser`: continues a footnote definition.
#[derive(Debug)]
pub struct FootnoteParser {
    block: Node,
}

impl FootnoteParser {
    /// `new FootnoteParser($reference)`.
    pub fn new(reference: Reference) -> Self {
        Self {
            block: Footnote::node(reference),
        }
    }
}

impl BlockContinueParserInterface for FootnoteParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        if cursor.is_blank() {
            return Ok(Some(BlockContinue::at(cursor)));
        }

        if cursor.is_indented() {
            cursor.advance_by(INDENT_LEVEL, true);

            return Ok(Some(BlockContinue::at(cursor)));
        }

        Ok(BlockContinue::none())
    }

    fn close_block(&mut self) -> Result<()> {
        // Leave out trailing blank lines, as looseness checks compare the line
        // numbers of neighboring blocks
        let end_line = match self.block.last_child() {
            Some(last_child) if last_child.is_block() => last_child.end_line(),
            _ => self.block.start_line(),
        };
        self.block.set_end_line(end_line);
        Ok(())
    }

    fn is_container(&self) -> bool {
        true
    }

    fn can_contain(&self, _child_block: &Node) -> bool {
        true
    }
}

/// `FootnoteRefParser`: `[^label]`.
#[derive(Debug, Default)]
pub struct FootnoteRefParser {
    config: ConfigurationSlot,
    brackets: BracketScanner,
}

const FOOTNOTE_REF_PARSER: &str =
    "League\\CommonMark\\Extension\\Footnote\\Parser\\FootnoteRefParser";

impl Aware for FootnoteRefParser {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl FootnoteRefParser {
    /// `isClosedByBracket($inlineContext)`: the matched `]` does not end the
    /// reference if it is inside something like a code span.
    fn is_closed_by_bracket(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let length = inline_context.get_full_match_length();
        let cursor = inline_context.get_cursor();
        let previous_state = cursor.save_state();
        let end = cursor.get_position() + length;
        cursor.advance_by(2, false);

        let mut is_closed = false;
        while self.brackets.next(inline_context)?.is_some() {
            let position = inline_context.get_cursor().get_position();
            if position >= end {
                is_closed = position == end;
                break;
            }
        }
        inline_context.get_cursor().restore_state(previous_state);

        Ok(is_closed)
    }

    fn create_reference(&self, label: &str) -> Result<Reference> {
        Ok(Reference::new(
            label,
            &format!(
                "#{}{label}",
                footnote_id_prefix(&self.config, FOOTNOTE_REF_PARSER)?
            ),
            label,
        ))
    }
}

impl InlineParserInterface for FootnoteRefParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        // Upstream: `\[\^([^\s\]]++)(?:\]|(*SKIP)(*FAIL))`. The verbs
        // only skip retries at a `[^` inside a label that failed, and such
        // a retry fails as well (its label stops at the same character), so
        // the pattern without them finds the same matches
        InlineParserMatch::regex("\\[\\^([^\\s\\]]++)\\]")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let label = inline_context
            .get_sub_matches()
            .first()
            .cloned()
            .unwrap_or_default();
        if label.contains(['`', '<']) && !self.is_closed_by_bracket(inline_context)? {
            return Ok(false);
        }

        let length = inline_context.get_full_match_length();
        inline_context.get_cursor().advance_by(length, false);
        inline_context
            .get_container()
            .append_child(&FootnoteRef::node(self.create_reference(&label)?, None))?;

        Ok(true)
    }
}

/// `FootnoteStartParser::REGEX_DEFINITION`.
const REGEX_DEFINITION: &str = "/^\\[\\^([^\\s^\\]]+)\\]\\:[ \\t]*+/";

/// `FootnoteStartParser`: `[^label]:` starts a footnote definition.
#[derive(Debug, Default, Clone, Copy)]
pub struct FootnoteStartParser;

impl Aware for FootnoteStartParser {}

impl BlockStartParserInterface for FootnoteStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if cursor.is_indented() {
            return Ok(BlockStart::none());
        }

        // Footnotes can't interrupt a paragraph, but one with only link
        // reference definitions so far has no text to interrupt
        let last_matched = parser_state.get_last_matched_block_parser().borrow();
        let only_references = last_matched.as_any().is::<ParagraphParser>()
            && parser_state.get_paragraph_content().is_none();
        if last_matched.can_have_lazy_continuation_lines() && !only_references {
            return Ok(BlockStart::none());
        }

        cursor.advance_to_next_non_space_or_tab();

        // Cursor positions count characters, not bytes, so let the cursor
        // advance past the match itself
        let Some(matched) = cursor.match_regex(REGEX_DEFINITION)? else {
            return Ok(BlockStart::none());
        };
        let Some(label) = preg::captures(REGEX_DEFINITION, &matched)?
            .and_then(|matches| matches.get(1).cloned().flatten())
        else {
            return Ok(BlockStart::none());
        };

        let reference = Reference::new(&label, &label, &label);
        let footnote_parser = FootnoteParser::new(reference);

        Ok(Some(
            BlockStart::of(vec![shared(footnote_parser)]).at(cursor),
        ))
    }
}
