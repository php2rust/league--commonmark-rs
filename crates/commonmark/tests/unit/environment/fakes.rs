//! Upstream: league/commonmark tests/unit/Environment/FakeInjectableTrait.php tests/unit/Environment/FakeInjectableBlockStartParser.php tests/unit/Environment/FakeInjectableDelimiterProcessor.php tests/unit/Environment/FakeInjectableInlineParser.php tests/unit/Environment/FakeInjectableRenderer.php tests/unit/Environment/FakeBlock1.php tests/unit/Environment/FakeBlock2.php tests/unit/Environment/FakeBlock3.php

use std::cell::Cell;

use php2rs_league_commonmark::config::ReadOnlyConfiguration;
use php2rs_league_commonmark::delimiter::{Delimiter, DelimiterProcessorInterface};
use php2rs_league_commonmark::environment::{Aware, WeakEnvironment};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::node::block::PARAGRAPH;
use php2rs_league_commonmark::node::{ABSTRACT_BLOCK, NODE, Node};
use php2rs_league_commonmark::parser::Cursor;
use php2rs_league_commonmark::parser::block::{BlockStart, BlockStartParserInterface};
use php2rs_league_commonmark::parser::inline::{InlineParserInterface, InlineParserMatch};
use php2rs_league_commonmark::parser::inline_parser_context::InlineParserContext;
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParserState;
use php2rs_league_commonmark::renderer::{ChildNodeRendererInterface, NodeRendererInterface};
use php2rs_league_commonmark::util::html_element::Html;

/// `League\CommonMark\Tests\Unit\Environment\FakeBlock1` (extends
/// `Paragraph`).
pub const FAKE_BLOCK1: &str = "League\\CommonMark\\Tests\\Unit\\Environment\\FakeBlock1";
/// `FakeBlock2` (extends `FakeBlock1`).
pub const FAKE_BLOCK2: &str = "League\\CommonMark\\Tests\\Unit\\Environment\\FakeBlock2";
/// `FakeBlock3` (extends `FakeBlock2`).
pub const FAKE_BLOCK3: &str = "League\\CommonMark\\Tests\\Unit\\Environment\\FakeBlock3";

/// The class chain of `FakeBlock1`, nearest first.
pub const FAKE_BLOCK1_CHAIN: &[&str] = &[FAKE_BLOCK1, PARAGRAPH, ABSTRACT_BLOCK, NODE];
/// The class chain of `FakeBlock3`, nearest first.
pub const FAKE_BLOCK3_CHAIN: &[&str] = &[
    FAKE_BLOCK3,
    FAKE_BLOCK2,
    FAKE_BLOCK1,
    PARAGRAPH,
    ABSTRACT_BLOCK,
    NODE,
];

/// `FakeInjectableTrait`: whether the environment and the configuration
/// were injected.
#[derive(Debug, Default)]
pub struct Injected {
    config_injected: Cell<bool>,
    environment_injected: Cell<bool>,
}

impl Injected {
    /// `bothWereInjected()`.
    pub const fn both_were_injected(&self) -> bool {
        self.config_injected.get() && self.environment_injected.get()
    }

    fn set_configuration(&self) {
        self.config_injected.set(true);
    }

    fn set_environment(&self) {
        self.environment_injected.set(true);
    }
}

macro_rules! injectable {
    ($type:ty) => {
        impl Aware for $type {
            fn set_environment(&self, _environment: &WeakEnvironment) {
                self.0.set_environment();
            }

            fn set_configuration(&self, _configuration: &ReadOnlyConfiguration) -> Result<()> {
                self.0.set_configuration();
                Ok(())
            }
        }

        impl $type {
            /// `bothWereInjected()`.
            pub const fn both_were_injected(&self) -> bool {
                self.0.both_were_injected()
            }
        }
    };
}

/// `FakeInjectableBlockStartParser`.
#[derive(Debug, Default)]
pub struct FakeInjectableBlockStartParser(Injected);
injectable!(FakeInjectableBlockStartParser);

impl BlockStartParserInterface for FakeInjectableBlockStartParser {
    fn try_start(
        &self,
        _cursor: &mut Cursor,
        _parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        Ok(BlockStart::none())
    }
}

/// `FakeInjectableDelimiterProcessor`.
#[derive(Debug, Default)]
pub struct FakeInjectableDelimiterProcessor(Injected);
injectable!(FakeInjectableDelimiterProcessor);

impl DelimiterProcessorInterface for FakeInjectableDelimiterProcessor {
    fn get_opening_character(&self) -> String {
        "x".to_owned()
    }

    fn get_closing_character(&self) -> String {
        "x".to_owned()
    }

    fn get_min_length(&self) -> i64 {
        1
    }

    fn get_delimiter_use(&self, _opener: &Delimiter, _closer: &Delimiter) -> Result<i64> {
        Ok(0)
    }

    fn process(&self, _opener: &Node, _closer: &Node, _delimiter_use: i64) -> Result<()> {
        Ok(())
    }
}

/// `FakeInjectableInlineParser`.
#[derive(Debug, Default)]
pub struct FakeInjectableInlineParser(Injected);
injectable!(FakeInjectableInlineParser);

impl InlineParserInterface for FakeInjectableInlineParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::one_of(&[""])
    }

    fn parse(&self, _inline_context: &mut InlineParserContext) -> Result<bool> {
        Ok(false)
    }
}

/// `FakeInjectableRenderer`.
#[derive(Debug, Default)]
pub struct FakeInjectableRenderer(Injected);
injectable!(FakeInjectableRenderer);

impl NodeRendererInterface for FakeInjectableRenderer {
    fn render(
        &self,
        _node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Ok(Some(Html::Text(String::new())))
    }
}
