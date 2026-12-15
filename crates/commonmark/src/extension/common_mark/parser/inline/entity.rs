//! Entity and numeric character references.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Inline/EntityParser.php

use crate::environment::Aware;
use crate::exception::Result;
use crate::node::inline::Text;
use crate::parser::InlineParserContext;
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::util::html5_entity_decoder::Html5EntityDecoder;
use crate::util::regex_helper::PARTIAL_ENTITY;

/// `EntityParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct EntityParser;

impl Aware for EntityParser {}

impl InlineParserInterface for EntityParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::regex(PARTIAL_ENTITY)
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let entity = inline_context.get_full_match().to_owned();
        let length = inline_context.get_full_match_length();
        inline_context.get_cursor().advance_by(length, false);
        inline_context
            .get_container()
            .append_child(&Text::node(Html5EntityDecoder::decode(&entity)))?;

        Ok(true)
    }
}
