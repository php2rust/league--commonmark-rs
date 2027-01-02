//! `SmartPunctExtension`: curly quotes, en and em dashes and ellipses.
//!
//! Upstream: league/commonmark src/Extension/SmartPunct/SmartPunctExtension.php src/Extension/SmartPunct/Quote.php src/Extension/SmartPunct/QuoteParser.php src/Extension/SmartPunct/QuoteProcessor.php src/Extension/SmartPunct/DashParser.php src/Extension/SmartPunct/EllipsesParser.php src/Extension/SmartPunct/EscapedEllipsesParser.php src/Extension/SmartPunct/ReplaceUnpairedQuotesListener.php

#![expect(
    clippy::disallowed_types,
    reason = "parsers, processors and listeners are shared like PHP objects by the environment"
)]

use std::rc::Rc;

use php2rs_compatibility_tools::value::Value;

use crate::config::{Configuration, Expect};
use crate::delimiter::Delimiter;
use crate::delimiter::processor::DelimiterProcessorInterface;
use crate::environment::{Aware, Environment, ExtensionInterface};
use crate::event::{DOCUMENT_PARSED_EVENT, DocumentParsedEvent};
use crate::exception::Result;
use crate::node::block::{DOCUMENT, PARAGRAPH};
use crate::node::inline::{ABSTRACT_STRING_CONTAINER, TEXT, Text};
use crate::node::query::Query;
use crate::node::{
    ABSTRACT_INLINE, Node, NodeValue, STRING_CONTAINER_INTERFACE, adjacent_text_merger,
};
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::parser::inline_parser_context::InlineParserContext;
use crate::renderer::block::{DocumentRenderer, ParagraphRenderer};
use crate::renderer::inline::TextRenderer;
use crate::renderer::string_option;
use crate::util::regex_helper;

/// `League\CommonMark\Extension\SmartPunct\Quote`.
pub const QUOTE: &str = "League\\CommonMark\\Extension\\SmartPunct\\Quote";

/// `Quote::DOUBLE_QUOTE`.
pub const DOUBLE_QUOTE: &str = "\"";
/// `Quote::DOUBLE_QUOTE_OPENER`.
pub const DOUBLE_QUOTE_OPENER: &str = "\u{201c}";
/// `Quote::DOUBLE_QUOTE_CLOSER`.
pub const DOUBLE_QUOTE_CLOSER: &str = "\u{201d}";
/// `Quote::SINGLE_QUOTE`.
pub const SINGLE_QUOTE: &str = "'";
/// `Quote::SINGLE_QUOTE_OPENER`.
pub const SINGLE_QUOTE_OPENER: &str = "\u{2018}";
/// `Quote::SINGLE_QUOTE_CLOSER`.
pub const SINGLE_QUOTE_CLOSER: &str = "\u{2019}";

/// `SmartPunctExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct SmartPunctExtension;

impl ExtensionInterface for SmartPunctExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        builder.add_schema(
            "smartpunct",
            Expect::structure([
                (
                    "double_quote_opener",
                    Expect::string().default(DOUBLE_QUOTE_OPENER),
                ),
                (
                    "double_quote_closer",
                    Expect::string().default(DOUBLE_QUOTE_CLOSER),
                ),
                (
                    "single_quote_opener",
                    Expect::string().default(SINGLE_QUOTE_OPENER),
                ),
                (
                    "single_quote_closer",
                    Expect::string().default(SINGLE_QUOTE_CLOSER),
                ),
            ]),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        let configuration = environment.get_configuration();
        let option = |key: &str| string_option(&configuration, key);

        let unpaired_quotes = ReplaceUnpairedQuotesListener::new(
            &option("smartpunct/double_quote_opener")?,
            &option("smartpunct/double_quote_closer")?,
        );

        environment
            .add_inline_parser(Rc::new(QuoteParser), 10)?
            .add_inline_parser(Rc::new(DashParser), 0)?
            .add_inline_parser(Rc::new(EllipsesParser), 0)?
            .add_inline_parser(Rc::new(EscapedEllipsesParser), 0)?
            .add_delimiter_processor(Rc::new(QuoteProcessor::create_double_quote_processor(
                &option("smartpunct/double_quote_opener")?,
                &option("smartpunct/double_quote_closer")?,
            )))?
            .add_delimiter_processor(Rc::new(QuoteProcessor::create_single_quote_processor(
                &option("smartpunct/single_quote_opener")?,
                &option("smartpunct/single_quote_closer")?,
            )))?
            .add_event_listener(
                DOCUMENT_PARSED_EVENT,
                Rc::new(move |event| {
                    event
                        .downcast_mut::<DocumentParsedEvent>()
                        .map_or(Ok(()), |event| unpaired_quotes.invoke(event))
                }),
                0,
            )?
            .add_renderer(DOCUMENT, Rc::new(DocumentRenderer), 0)?
            .add_renderer(PARAGRAPH, Rc::new(ParagraphRenderer), 0)?
            .add_renderer(TEXT, Rc::new(TextRenderer), 0)?;
        Ok(())
    }
}

/// `Quote`: an `AbstractStringContainer`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Quote {
    /// `$literal`.
    pub literal: String,
}

impl Quote {
    /// `new Quote($contents)`.
    pub fn node(contents: impl Into<String>) -> Node {
        Node::new(Self {
            literal: contents.into(),
        })
    }
}

impl NodeValue for Quote {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("literal", Value::from(self.literal.as_str()))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[QUOTE, ABSTRACT_STRING_CONTAINER, ABSTRACT_INLINE]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[STRING_CONTAINER_INTERFACE]
    }

    fn literal(&self) -> Option<&str> {
        Some(&self.literal)
    }

    fn set_literal(&mut self, literal: String) {
        self.literal = literal;
    }
}

/// `QuoteParser::DOUBLE_QUOTES` (deprecated upstream, unused).
pub const DOUBLE_QUOTES: [&str; 3] = [DOUBLE_QUOTE, DOUBLE_QUOTE_OPENER, DOUBLE_QUOTE_CLOSER];
/// `QuoteParser::SINGLE_QUOTES` (deprecated upstream, unused).
pub const SINGLE_QUOTES: [&str; 3] = [SINGLE_QUOTE, SINGLE_QUOTE_OPENER, SINGLE_QUOTE_CLOSER];

/// `QuoteParser`: puts each straight quote on the delimiter stack.
#[derive(Debug, Default, Clone, Copy)]
pub struct QuoteParser;

impl QuoteParser {
    fn determine_flanking(char_before: &str, char_after: &str) -> Result<(bool, bool)> {
        let after_is_whitespace = regex_helper::matches(r"/\pZ|\s/u", char_after)?;
        let after_is_punctuation =
            regex_helper::matches(regex_helper::REGEX_PUNCTUATION, char_after)?;
        let before_is_whitespace = regex_helper::matches(r"/\pZ|\s/u", char_before)?;
        let before_is_punctuation =
            regex_helper::matches(regex_helper::REGEX_PUNCTUATION, char_before)?;

        let left_flanking = !after_is_whitespace
            && (!after_is_punctuation || before_is_whitespace || before_is_punctuation);

        let right_flanking = !before_is_whitespace
            && (!before_is_punctuation || after_is_whitespace || after_is_punctuation);

        Ok((left_flanking, right_flanking))
    }
}

impl Aware for QuoteParser {}

impl InlineParserInterface for QuoteParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::one_of(&[SINGLE_QUOTE, DOUBLE_QUOTE])
    }

    /// Normalizes any quote characters found and manually adds them to the
    /// delimiter stack
    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let char = inline_context.get_full_match().to_owned();
        let cursor = inline_context.get_cursor();

        let char_before = cursor.peek(-1).unwrap_or("\n").to_owned();

        cursor.advance();

        let char_after = cursor.get_current_character().unwrap_or("\n").to_owned();
        let position = cursor.get_position();

        let (left_flanking, right_flanking) = Self::determine_flanking(&char_before, &char_after)?;
        // As in cmark, a quote right after `(` or `[` can open a quotation
        // even if punctuation follows, as in `("*Foo*")`.
        let after_bracket = matches!(char_before.as_str(), "(" | "[");
        // As in cmark, a single quote right after `]` or `)` can't open a
        // quotation, as in `[Foo](/url)'s`. Double quotes still can: they're
        // never apostrophes.
        let is_apostrophe = char == "'" && matches!(char_before.as_str(), "]" | ")");
        let can_open = left_flanking && (!right_flanking || after_bracket) && !is_apostrophe;
        let can_close = right_flanking;

        // Kept so an unpaired double quote can still be turned into the
        // right opening or closing quote
        let node = Quote::node(char.as_str());
        node.data_mut().set("delim", Value::Bool(true))?;
        node.data_mut().set("can_close", Value::Bool(can_close))?;
        inline_context.get_container().append_child(&node)?;

        // Add entry to stack to this opener
        // Like other delimiters and brackets, the index is the position
        // after the delimiter
        inline_context.get_delimiter_stack().push(Delimiter::new(
            char,
            1,
            node,
            can_open,
            can_close,
            Some(position),
        ));

        Ok(true)
    }
}

/// `QuoteProcessor`: a pair of straight quotes becomes curly quotes.
#[derive(Debug, Clone)]
pub struct QuoteProcessor {
    normalized: String,
    opener: String,
    closer: String,
}

impl QuoteProcessor {
    fn new(char: &str, opener: &str, closer: &str) -> Self {
        Self {
            normalized: char.to_owned(),
            opener: opener.to_owned(),
            closer: closer.to_owned(),
        }
    }

    /// `QuoteProcessor::createDoubleQuoteProcessor($opener, $closer)`
    /// (`Quote::DOUBLE_QUOTE_OPENER` and `Quote::DOUBLE_QUOTE_CLOSER` by
    /// default).
    pub fn create_double_quote_processor(opener: &str, closer: &str) -> Self {
        Self::new(DOUBLE_QUOTE, opener, closer)
    }

    /// `QuoteProcessor::createSingleQuoteProcessor($opener, $closer)`
    /// (`Quote::SINGLE_QUOTE_OPENER` and `Quote::SINGLE_QUOTE_CLOSER` by
    /// default).
    pub fn create_single_quote_processor(opener: &str, closer: &str) -> Self {
        Self::new(SINGLE_QUOTE, opener, closer)
    }
}

impl Aware for QuoteProcessor {}

impl DelimiterProcessorInterface for QuoteProcessor {
    fn get_opening_character(&self) -> String {
        self.normalized.clone()
    }

    fn get_closing_character(&self) -> String {
        self.normalized.clone()
    }

    fn get_min_length(&self) -> i64 {
        1
    }

    fn get_delimiter_use(&self, _opener: &Delimiter, _closer: &Delimiter) -> Result<i64> {
        Ok(1)
    }

    fn process(&self, opener: &Node, closer: &Node, _delimiter_use: i64) -> Result<()> {
        let paired = |character: &str| -> Result<Node> {
            let quote = Quote::node(character);
            quote.data_mut().set("paired", Value::Bool(true))?;
            Ok(quote)
        };
        opener.insert_after(&paired(&self.opener)?)?;
        closer.insert_before(&paired(&self.closer)?)
    }

    fn is_non_wrapping(&self) -> bool {
        true
    }
}

const EN_DASH: &str = "\u{2013}";
const EM_DASH: &str = "\u{2014}";

/// `DashParser`: runs of hyphens become en and em dashes.
#[derive(Debug, Default, Clone, Copy)]
pub struct DashParser;

impl Aware for DashParser {}

impl InlineParserInterface for DashParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        // Stop at the start of each run, and also right after a hyphen
        // escaped by one or three backslashes: the escape consumes the first
        // hyphen of its run, and the rest of that run can still form a dash
        InlineParserMatch::regex(r"(?<!-)-(?=-)|(?<=(?<!\\)\\-|(?<!\\)\\\\\\-)-(?=-)")
    }

    #[expect(clippy::similar_names, reason = "PHP's $emCount and $enCount")]
    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let Some(dashes) = inline_context.get_cursor().match_in_place(r"/\G-{2,}/")? else {
            return Ok(false);
        };

        let count = dashes.len();

        let (em_count, en_count) = if count % 3 == 0 {
            // If divisible by 3, use all em dashes
            (count / 3, 0)
        } else if count % 2 == 0 {
            // If divisible by 2, use all en dashes
            (0, count / 2)
        } else if count % 3 == 2 {
            // If 2 extra dashes, use en dash for last 2; em dashes for rest
            ((count - 2) / 3, 1)
        } else {
            // Use en dashes for last 4 hyphens; em dashes for rest
            ((count - 4) / 3, 2)
        };

        inline_context.get_container().append_child(&Text::node(
            EM_DASH.repeat(em_count) + &EN_DASH.repeat(en_count),
        ))?;

        Ok(true)
    }
}

/// `EllipsesParser`: `...` and `. . .` become an ellipsis.
#[derive(Debug, Default, Clone, Copy)]
pub struct EllipsesParser;

impl Aware for EllipsesParser {}

impl InlineParserInterface for EllipsesParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::one_of(&["...", ". . ."])
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let length = inline_context.get_full_match_length();
        inline_context.get_cursor().advance_by(length, false);
        inline_context
            .get_container()
            .append_child(&Text::node("\u{2026}"))?;

        Ok(true)
    }
}

/// `EscapedEllipsesParser` (internal upstream): converts ellipses in a run
/// of periods and spaces that starts with an escaped period.
///
/// `EllipsesParser` scans such a run from the escaped period itself, but
/// an escape consumes that period, so the ellipses that should then be
/// found are the ones a scan starting at the next period would find.
/// This parser provides those, without changing where `EllipsesParser`
/// (or any other parser) stops.
#[derive(Debug, Default, Clone, Copy)]
pub struct EscapedEllipsesParser;

impl Aware for EscapedEllipsesParser {}

impl InlineParserInterface for EscapedEllipsesParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        // A period after one or three backslashes starts the run; \G then
        // continues it from the end of the previous match, which in this
        // parser's own scan can only be an ellipsis from the same run
        InlineParserMatch::regex(
            r"(?<=(?<!\\)\\|(?<!\\)\\\\\\)\.[. ]*?\K(?:\.\.\.|\. \. \.)|\G(?<=[. ])[. ]*?\K(?:\.\.\.|\. \. \.)",
        )
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        if inline_context
            .get_cursor()
            .match_in_place(r"/\G(?:\.\.\.|\. \. \.)/")?
            .is_none()
        {
            return Ok(false);
        }

        inline_context
            .get_container()
            .append_child(&Text::node("\u{2026}"))?;

        Ok(true)
    }
}

/// `ReplaceUnpairedQuotesListener`: converts all [`Quote`] nodes into `Text`
/// nodes, giving the ones that were missing pairs their final characters.
#[derive(Debug, Clone)]
pub struct ReplaceUnpairedQuotesListener {
    double_quote_opener: String,
    double_quote_closer: String,
}

impl Default for ReplaceUnpairedQuotesListener {
    fn default() -> Self {
        Self::new(DOUBLE_QUOTE_OPENER, DOUBLE_QUOTE_CLOSER)
    }
}

impl ReplaceUnpairedQuotesListener {
    /// `new ReplaceUnpairedQuotesListener($doubleQuoteOpener,
    /// $doubleQuoteCloser)`.
    pub fn new(double_quote_opener: &str, double_quote_closer: &str) -> Self {
        Self {
            double_quote_opener: double_quote_opener.to_owned(),
            double_quote_closer: double_quote_closer.to_owned(),
        }
    }

    /// `__invoke($event)`.
    ///
    /// # Errors
    ///
    /// When the tree cannot be changed.
    pub fn invoke(&self, event: &DocumentParsedEvent) -> Result<()> {
        let query = Query::new().r#where(vec![Query::r#type(QUOTE)]);
        for quote in query.find_all(event.get_document(), None) {
            let mut literal = quote.literal().unwrap_or_default();
            // Paired quotes already have the configured characters, which can be
            // straight quotes too
            let paired = quote.data().get_or("paired", Value::Bool(false))?;
            if !paired.is_truthy() && literal == SINGLE_QUOTE {
                // Usually an apostrophe, which stays the same whatever the
                // configured quotes are
                SINGLE_QUOTE_CLOSER.clone_into(&mut literal);
            } else if !paired.is_truthy() && literal == DOUBLE_QUOTE {
                let can_close = quote.data().get_or("can_close", Value::Bool(false))?;
                if can_close.is_truthy() {
                    &self.double_quote_closer
                } else {
                    &self.double_quote_opener
                }
                .clone_into(&mut literal);
            }

            let new = Text::node(literal);
            quote.replace_with(&new)?;
            adjacent_text_merger::merge_with_directly_adjacent_nodes(&new);
        }
        Ok(())
    }
}
