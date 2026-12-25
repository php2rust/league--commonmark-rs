//! Upstream: league/commonmark tests/unit/Parser/Inline/FakeInlineParser.php

use std::cell::RefCell;

use php2rs_league_commonmark::environment::Aware;
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::parser::inline::{InlineParserInterface, InlineParserMatch};
use php2rs_league_commonmark::parser::inline_parser_context::InlineParserContext;

/// `FakeInlineParser`: records each full match and turns it into text.
#[derive(Debug)]
pub struct FakeInlineParser {
    matches: RefCell<Vec<String>>,
    start: InlineParserMatch,
}

impl FakeInlineParser {
    /// `new FakeInlineParser($start)`.
    pub const fn new(start: InlineParserMatch) -> Self {
        Self {
            matches: RefCell::new(Vec::new()),
            start,
        }
    }

    /// `getMatches()`.
    pub fn get_matches(&self) -> Vec<String> {
        self.matches.borrow().clone()
    }
}

impl Aware for FakeInlineParser {}

impl InlineParserInterface for FakeInlineParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        self.start.clone()
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let m = inline_context.get_full_match().to_owned();
        self.matches.borrow_mut().push(m.clone());

        let length = i64::try_from(m.chars().count()).unwrap_or(i64::MAX);
        inline_context.get_cursor().advance_by(length, false);
        inline_context
            .get_container()
            .append_child(&Text::node(m))?;

        Ok(true)
    }
}
