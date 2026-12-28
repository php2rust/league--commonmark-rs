//! Autolinks (`<https://...>`, `<user@example.com>`).
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Parser/Inline/AutolinkParser.php

use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::inline::Link;
use crate::parser::InlineParserContext;
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::util::url_encoder;

const EMAIL_REGEX: &str = r"<([a-zA-Z0-9.!#$%&'*+\/=?^_`{|}~-]++@[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?(?:\.[a-zA-Z0-9](?:[a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?)*+)>";
const OTHER_LINK_REGEX: &str = r"<([A-Za-z][A-Za-z0-9.+-]{1,31}:[^<>\x00-\x20]*)>";

/// `AutolinkParser::REGEX`.
pub fn regex() -> String {
    format!("{EMAIL_REGEX}|{OTHER_LINK_REGEX}")
}

/// `AutolinkParser`.
#[derive(Debug, Default, Clone, Copy)]
pub struct AutolinkParser;

impl Aware for AutolinkParser {}

impl InlineParserInterface for AutolinkParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::regex(&regex())
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let length = inline_context.get_full_match_length();
        inline_context.get_cursor().advance_by(length, false);
        let matches = inline_context.get_matches().to_vec();
        let group = |i: usize| matches.get(i).map_or("", String::as_str);

        if !group(1).is_empty() {
            let link = Link::node(
                format!("mailto:{}", url_encoder::unescape_and_encode(group(1))),
                Some(group(1)),
                None,
            )?;
            inline_context.get_container().append_child(&link)?;

            return Ok(true);
        }

        if !group(2).is_empty() {
            let link = Link::node(
                url_encoder::unescape_and_encode(group(2)),
                Some(group(2)),
                None,
            )?;
            inline_context.get_container().append_child(&link)?;

            return Ok(true);
        }

        Ok(false) // This should never happen
    }
}
