//! `EmojiExtension`: shortcodes such as `:heart:` become emoji.
//!
//! The provider of the emoji is an [`EmojiProviderInterface`]. As the
//! `emoji/provider` option (a PHP value) it is an [`EmojiProviderObject`],
//! and a PHP callable is an [`EmojiCallable`].
//!
//! Upstream: league/commonmark src/Extension/Emoji/EmojiExtension.php src/Extension/Emoji/EmojiParser.php src/Extension/Emoji/EmojiRenderer.php src/Extension/Emoji/Node/Emoji.php

#![expect(
    clippy::disallowed_types,
    reason = "the parser and the renderer are shared like PHP objects by the environment"
)]

mod provider;

use std::rc::Rc;

use php2rs_compatibility_tools::value::Value;

pub use self::provider::{
    CallbackEmojiProvider, EMOJI_PROVIDER_INTERFACE, EmojiCallable, EmojiProviderInterface,
    EmojiProviderObject, GitHubEmojiProvider,
};
use crate::config::{AnyOfItem, Configuration, Expect};
use crate::environment::{Aware, Environment, ExtensionInterface};
use crate::exception::{Error, Result};
use crate::node::inline::{ABSTRACT_STRING_CONTAINER, Text};
use crate::node::{ABSTRACT_INLINE, Node, NodeValue, STRING_CONTAINER_INTERFACE};
use crate::parser::InlineParserContext;
use crate::parser::inline::{InlineParserInterface, InlineParserMatch};
use crate::renderer::{
    ChildNodeRendererInterface, NodeRendererInterface, XmlNodeRendererInterface,
};
use crate::util::html_element::{Closing, Html, HtmlElement, attributes_from_array};
use crate::util::html5_entity_decoder::Html5EntityDecoder;
use crate::util::{preg, regex_helper, xml};

/// `League\CommonMark\Extension\Emoji\Node\Emoji`.
pub const EMOJI: &str = "League\\CommonMark\\Extension\\Emoji\\Node\\Emoji";

/// `EmojiExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmojiExtension;

impl ExtensionInterface for EmojiExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        builder.add_schema(
            "emoji",
            Expect::structure([(
                "provider",
                Expect::any_of(vec![
                    AnyOfItem::Schema(Expect::r#type(EMOJI_PROVIDER_INTERFACE)),
                    // `is_callable()`: the names of PHP functions are unknown here
                    AnyOfItem::Schema(Expect::r#type("callable").assert(
                        |provider| matches!(provider, Value::Object(_)),
                        Some("The provider must be callable"),
                    )),
                    AnyOfItem::Value(Value::Null),
                ]),
            )]),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        let provider: Box<dyn EmojiProviderInterface> =
            match environment.get_configuration().get("emoji/provider")? {
                Value::Object(provider) => Box::new(provider::ObjectProvider::new(provider)),
                _ => Box::new(GitHubEmojiProvider),
            };

        environment
            .add_inline_parser(Rc::new(EmojiParser::new(provider)), 45)?
            .add_renderer(EMOJI, Rc::new(EmojiRenderer), 0)?;
        Ok(())
    }
}

/// `Emoji`: an `AbstractStringContainer` with the emoji's characters, or with
/// the shortcode of a custom emoji.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emoji {
    literal: String,
    shortcode: Option<String>,
    has_unicode: bool,
}

impl Emoji {
    /// `new Emoji($shortcode, $unicode)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` without a shortcode and Unicode characters.
    pub fn new(shortcode: Option<&str>, unicode: Option<&str>) -> Result<Self> {
        let literal = match (shortcode, unicode) {
            (_, Some(unicode)) => unicode.to_owned(),
            (Some(shortcode), None) => format!(":{shortcode}:"),
            (None, None) => {
                return Err(Error::InvalidArgument(
                    "An emoji must have a shortcode or Unicode characters".to_owned(),
                ));
            }
        };

        Ok(Self {
            literal,
            shortcode: shortcode.map(str::to_owned),
            has_unicode: unicode.is_some(),
        })
    }

    /// `new Emoji($shortcode, $unicode)` as a node.
    ///
    /// # Errors
    ///
    /// As [`Self::new`].
    pub fn node(shortcode: Option<&str>, unicode: Option<&str>) -> Result<Node> {
        Ok(Node::new(Self::new(shortcode, unicode)?))
    }

    /// `getShortcode()`: the provider's shortcode without surrounding colons,
    /// or `None` if none is known.
    pub fn get_shortcode(&self) -> Option<&str> {
        self.shortcode.as_deref()
    }

    /// `getUnicode()`: the Unicode characters, or `None` for a custom emoji.
    pub fn get_unicode(&self) -> Option<&str> {
        self.has_unicode.then_some(self.literal.as_str())
    }
}

impl NodeValue for Emoji {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![
            (
                "shortcode",
                self.shortcode.as_deref().map_or(Value::Null, Value::from),
            ),
            ("hasUnicode", Value::Bool(self.has_unicode)),
            ("literal", Value::from(self.literal.as_str())),
        ]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[EMOJI, ABSTRACT_STRING_CONTAINER, ABSTRACT_INLINE]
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

/// `EmojiParser::PARTIAL_SHORTCODE`.
pub const PARTIAL_SHORTCODE: &str = "[A-Za-z0-9_+-]++";

/// `EmojiParser::WORD_CHARACTER`.
///
/// Chinese and Japanese text can touch a shortcode. Exclude only specific marks
/// so a mark shared with another script, such as a combining dot below, still
/// binds to the word.
const WORD_CHARACTER: &str = r"(?:(?![\p{Han}\p{Hiragana}\p{Katakana}\x{30FC}\x{FF70}\x{FF9E}\x{FF9F}])[\p{L}\p{N}]|(?![\x{20E3}\x{302A}-\x{302D}\x{3099}\x{309A}\x{FE00}-\x{FE0F}\x{E0100}-\x{E01EF}])\p{M})";

/// `EmojiParser`.
#[derive(Debug)]
pub struct EmojiParser {
    provider: Box<dyn EmojiProviderInterface>,
    blocks_shortcode_start: String,
    blocks_shortcode_end: String,
}

impl EmojiParser {
    /// `new EmojiParser($provider)`.
    pub fn new(provider: Box<dyn EmojiProviderInterface>) -> Self {
        Self {
            provider,
            blocks_shortcode_start: format!(r"~(?:{WORD_CHARACTER}|[_:/)\]])$~Du"),
            blocks_shortcode_end: format!("~^{WORD_CHARACTER}~u"),
        }
    }

    /// `blocksShortcodeStart($text)`: only the last character of the text
    /// matters.
    fn blocks_shortcode_start(&self, text: &str) -> Result<bool> {
        text.char_indices()
            .next_back()
            .map_or(Ok(false), |(last, _)| {
                preg::is_match(&self.blocks_shortcode_start, &text[last..])
            })
    }
}

impl Aware for EmojiParser {}

impl InlineParserInterface for EmojiParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        // The lookbehind skips bracketed expressions like "a[:-1:]" and "a[:100:, 0]".
        // The lookahead allows the closing colon to also start the next shortcode, like in "_Note:_:heart:"
        InlineParserMatch::regex(&format!(
            r"(?<![\p{{L&}}\p{{N}}_]\[):(?=({PARTIAL_SHORTCODE}):((?i:{}))?)",
            regex_helper::PARTIAL_ENTITY
        ))
        .case_sensitive()
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        // The shortcode must not directly follow a word, path, or file position, like in "foo.php(12):100:5".
        // This only applies to plain text; it may follow a delimiter or some other inline, like in "_:heart:_".
        if let Some(previous) = inline_context.get_container().last_child()
            && previous.is::<Text>()
            && !previous.data().has("delim")?
            && self.blocks_shortcode_start(&previous.literal().unwrap_or_default())?
        {
            return Ok(false);
        }

        let mut matches = inline_context.get_sub_matches().iter().cloned();
        let shortcode = matches.next().unwrap_or_default();
        let entity = matches.next().filter(|entity| !entity.is_empty());
        let length = i64::try_from(shortcode.len()).unwrap_or(i64::MAX) + 2;
        let following = entity.map_or_else(
            || {
                inline_context
                    .get_cursor()
                    .peek(length)
                    .unwrap_or_default()
                    .to_owned()
            },
            |entity| Html5EntityDecoder::decode(&entity),
        );
        if preg::is_match(&self.blocks_shortcode_end, &following)? {
            return Ok(false);
        }

        let Some(emoji) = self.provider.get_emoji(&shortcode)? else {
            return Ok(false);
        };

        // The provider might return the same instance again, but each node can only be in one place
        let emoji = emoji.deep_clone();

        // Slugs would lose the emoji, so have them use what the author typed instead
        emoji.data_mut().set(
            "heading_permalink/slug_text",
            Value::from(format!(":{shortcode}:")),
        )?;

        inline_context.get_cursor().advance_by(length, false);
        inline_context.get_container().append_child(&emoji)?;

        Ok(true)
    }
}

/// `EmojiRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmojiRenderer;

impl Aware for EmojiRenderer {}

impl NodeRendererInterface for EmojiRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(EMOJI, node)?;

        let contents = xml::escape(&node.literal().unwrap_or_default());
        let attrs = node.attributes();

        // An extra element is only needed when there are attributes to put on it
        Ok(Some(if attrs.is_empty() {
            contents.into()
        } else {
            HtmlElement::new(
                "span",
                attributes_from_array(&attrs),
                contents,
                Closing::Normal,
            )
            .into()
        }))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for EmojiRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("emoji".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        Node::assert_instance_of(EMOJI, node)?;

        let emoji = node.downcast::<Emoji>();
        Ok(emoji
            .as_ref()
            .and_then(|emoji| emoji.get_shortcode())
            .map(|shortcode| ("shortcode".to_owned(), Value::from(shortcode)))
            .into_iter()
            .collect())
    }
}
