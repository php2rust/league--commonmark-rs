//! The footnote parsers: definitions (blocks), references and anonymous
//! (inline) footnotes.
//!
//! Upstream: league/commonmark src/Extension/Footnote/Parser/AnonymousFootnoteRefParser.php src/Extension/Footnote/Parser/FootnoteParser.php src/Extension/Footnote/Parser/FootnoteRefParser.php src/Extension/Footnote/Parser/FootnoteStartParser.php

use std::cell::RefCell;

use php2rs_compatibility_tools::value::{Object, PhpArray, Value, ops};

use super::node::{Footnote, FootnoteRef};
use crate::config::ReadOnlyConfiguration;
use crate::environment::{Aware, WeakEnvironment};
use crate::exception::Result;
use crate::node::Node;
use crate::normalizer::NormalizerObject;
use crate::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use crate::parser::cursor::INDENT_LEVEL;
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::parser::{Cursor, InlineParserContext, MarkdownParserState};
use crate::reference::Reference;
use crate::renderer::ConfigurationSlot;
use crate::util::preg;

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
        // The note may contain bracket pairs, such as links or citations;
        // otherwise it ends at the first "]". Looking for pairs stops at the
        // next "^[" so that many unclosed notes aren't each scanned to the
        // end.
        InlineParserMatch::regex(r"\^\[((?:[^\[\]^]++|\^(?!\[)|\[[^\[\]]*+\])++|[^\]]+)\]")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let length = inline_context.get_full_match_length();
        inline_context.get_cursor().advance_by(length, false);

        let label = inline_context
            .get_sub_matches()
            .first()
            .cloned()
            .unwrap_or_default();
        let reference = self.create_reference(&label)?;
        inline_context
            .get_container()
            .append_child(&FootnoteRef::node(reference, Some(label)))?;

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
        let length = inline_context.get_full_match_length();
        inline_context.get_cursor().advance_by(length, false);

        let label = inline_context
            .get_sub_matches()
            .first()
            .cloned()
            .unwrap_or_default();
        inline_context
            .get_container()
            .append_child(&FootnoteRef::node(self.create_reference(&label)?, None))?;

        Ok(true)
    }
}

/// `FootnoteStartParser::REGEX_DEFINITION`.
const REGEX_DEFINITION: &str = "/^\\[\\^([^\\s^\\]]+)\\]\\:\\s?/";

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
        if cursor.is_indented()
            || parser_state
                .get_last_matched_block_parser()
                .borrow()
                .can_have_lazy_continuation_lines()
        {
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
