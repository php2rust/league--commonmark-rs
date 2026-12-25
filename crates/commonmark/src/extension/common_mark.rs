//! `CommonMarkCoreExtension`: the CommonMark core syntax.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/CommonMarkCoreExtension.php

#![expect(
    clippy::disallowed_types,
    reason = "parsers and renderers are shared like PHP objects by the environment"
)]

pub mod delimiter;
pub mod node;
pub mod parser;
pub mod renderer;

use std::rc::Rc;

use php2rs_compatibility_tools::value::{PhpArray, Value};

use self::delimiter::EmphasisDelimiterProcessor;
use self::node::block::html_block::HTML_BLOCK;
use self::node::block::{
    BLOCK_QUOTE, FENCED_CODE, HEADING, INDENTED_CODE, LIST_BLOCK, LIST_ITEM, THEMATIC_BREAK,
};
use self::node::inline::{CODE, EMPHASIS, HTML_INLINE, IMAGE, LINK, STRONG};
use self::parser::block::block_quote::BlockQuoteStartParser;
use self::parser::block::fenced_code::FencedCodeStartParser;
use self::parser::block::heading::HeadingStartParser;
use self::parser::block::html_block::HtmlBlockStartParser;
use self::parser::block::indented_code::IndentedCodeStartParser;
use self::parser::block::list::ListBlockStartParser;
use self::parser::block::thematic_break::ThematicBreakStartParser;
use self::parser::inline::autolink::AutolinkParser;
use self::parser::inline::backtick::BacktickParser;
use self::parser::inline::brackets::{BangParser, CloseBracketParser, OpenBracketParser};
use self::parser::inline::entity::EntityParser;
use self::parser::inline::escapable::EscapableParser;
use self::parser::inline::html_inline::HtmlInlineParser;
use self::renderer::block::{
    BlockQuoteRenderer, FencedCodeRenderer, HeadingRenderer, HtmlBlockRenderer,
    IndentedCodeRenderer, ListBlockRenderer, ListItemRenderer, ThematicBreakRenderer,
};
use self::renderer::inline::{
    CodeRenderer, EmphasisRenderer, HtmlInlineRenderer, ImageRenderer, LinkRenderer, StrongRenderer,
};
use crate::config::{Configuration, Expect};
use crate::environment::{Environment, ExtensionInterface};
use crate::exception::Result;
use crate::node::block::{DOCUMENT, PARAGRAPH};
use crate::node::inline::{NEWLINE, TEXT};
use crate::parser::inline::newline_parser::NewlineParser;
use crate::renderer::block::{DocumentRenderer, ParagraphRenderer};
use crate::renderer::inline::{NewlineRenderer, TextRenderer};

/// `CommonMarkCoreExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct CommonMarkCoreExtension;

impl ExtensionInterface for CommonMarkCoreExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        let markers = PhpArray::list(["*", "+", "-"].map(Value::from));
        builder.add_schema(
            "commonmark",
            Expect::structure([
                ("use_asterisk", Expect::bool().default(true)),
                ("use_underscore", Expect::bool().default(true)),
                ("enable_strong", Expect::bool().default(true)),
                ("enable_em", Expect::bool().default(true)),
                (
                    "unordered_list_markers",
                    Expect::list_of(Expect::string())
                        .min(1.0)
                        .default(markers)
                        .merge_defaults(false),
                ),
            ]),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        environment
            .add_block_start_parser(Rc::new(BlockQuoteStartParser), 70)?
            .add_block_start_parser(Rc::new(HeadingStartParser), 60)?
            .add_block_start_parser(Rc::new(FencedCodeStartParser), 50)?
            .add_block_start_parser(Rc::new(HtmlBlockStartParser), 40)?
            .add_block_start_parser(Rc::new(ThematicBreakStartParser), 20)?
            .add_block_start_parser(Rc::new(ListBlockStartParser::default()), 10)?
            .add_block_start_parser(Rc::new(IndentedCodeStartParser), -100)?
            .add_inline_parser(Rc::new(NewlineParser), 200)?
            .add_inline_parser(Rc::new(BacktickParser::default()), 150)?
            .add_inline_parser(Rc::new(EscapableParser), 80)?
            .add_inline_parser(Rc::new(EntityParser), 70)?
            .add_inline_parser(Rc::new(AutolinkParser), 50)?
            .add_inline_parser(Rc::new(HtmlInlineParser::default()), 40)?
            .add_inline_parser(Rc::new(CloseBracketParser::default()), 30)?
            .add_inline_parser(Rc::new(OpenBracketParser), 20)?
            .add_inline_parser(Rc::new(BangParser), 10)?
            .add_renderer(BLOCK_QUOTE, Rc::new(BlockQuoteRenderer), 0)?
            .add_renderer(DOCUMENT, Rc::new(DocumentRenderer), 0)?
            .add_renderer(FENCED_CODE, Rc::new(FencedCodeRenderer), 0)?
            .add_renderer(HEADING, Rc::new(HeadingRenderer), 0)?
            .add_renderer(HTML_BLOCK, Rc::new(HtmlBlockRenderer::default()), 0)?
            .add_renderer(INDENTED_CODE, Rc::new(IndentedCodeRenderer), 0)?
            .add_renderer(LIST_BLOCK, Rc::new(ListBlockRenderer), 0)?
            .add_renderer(LIST_ITEM, Rc::new(ListItemRenderer), 0)?
            .add_renderer(PARAGRAPH, Rc::new(ParagraphRenderer), 0)?
            .add_renderer(THEMATIC_BREAK, Rc::new(ThematicBreakRenderer), 0)?
            .add_renderer(CODE, Rc::new(CodeRenderer), 0)?
            .add_renderer(EMPHASIS, Rc::new(EmphasisRenderer), 0)?
            .add_renderer(HTML_INLINE, Rc::new(HtmlInlineRenderer::default()), 0)?
            .add_renderer(IMAGE, Rc::new(ImageRenderer::default()), 0)?
            .add_renderer(LINK, Rc::new(LinkRenderer::default()), 0)?
            .add_renderer(NEWLINE, Rc::new(NewlineRenderer::default()), 0)?
            .add_renderer(STRONG, Rc::new(StrongRenderer), 0)?
            .add_renderer(TEXT, Rc::new(TextRenderer), 0)?;

        let configuration = environment.get_configuration();
        if configuration.get("commonmark/use_asterisk")?.is_truthy() {
            environment.add_delimiter_processor(Rc::new(EmphasisDelimiterProcessor::new("*")))?;
        }

        if configuration.get("commonmark/use_underscore")?.is_truthy() {
            environment.add_delimiter_processor(Rc::new(EmphasisDelimiterProcessor::new("_")))?;
        }

        Ok(())
    }
}
