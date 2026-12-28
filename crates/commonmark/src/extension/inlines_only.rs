//! `InlinesOnlyExtension`: only the CommonMark inlines, rendered without
//! block markup.
//!
//! Upstream: league/commonmark src/Extension/InlinesOnly/InlinesOnlyExtension.php src/Extension/InlinesOnly/ChildRenderer.php

#![expect(
    clippy::disallowed_types,
    reason = "parsers and renderers are shared like PHP objects by the environment"
)]

use std::rc::Rc;

use php2rs_compatibility_tools::value::{PhpArray, Value};

use crate::config::{Configuration, Expect};
use crate::environment::{Aware, Environment, ExtensionInterface};
use crate::exception::Result;
use crate::extension::common_mark::delimiter::EmphasisDelimiterProcessor;
use crate::extension::common_mark::node::inline::{
    CODE, EMPHASIS, HTML_INLINE, IMAGE, LINK, STRONG,
};
use crate::extension::common_mark::parser::inline::autolink::AutolinkParser;
use crate::extension::common_mark::parser::inline::backtick::BacktickParser;
use crate::extension::common_mark::parser::inline::brackets::{
    BangParser, CloseBracketParser, OpenBracketParser,
};
use crate::extension::common_mark::parser::inline::entity::EntityParser;
use crate::extension::common_mark::parser::inline::escapable::EscapableParser;
use crate::extension::common_mark::parser::inline::html_inline::HtmlInlineParser;
use crate::extension::common_mark::renderer::inline::{
    CodeRenderer, EmphasisRenderer, HtmlInlineRenderer, ImageRenderer, LinkRenderer, StrongRenderer,
};
use crate::node::Node;
use crate::node::block::{DOCUMENT, Document, PARAGRAPH};
use crate::node::inline::{NEWLINE, TEXT};
use crate::parser::inline::newline_parser::NewlineParser;
use crate::renderer::inline::{NewlineRenderer, TextRenderer};
use crate::renderer::{ChildNodeRendererInterface, NodeRendererInterface, SharedNodeRenderer};
use crate::util::html_element::Html;

/// `InlinesOnlyExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct InlinesOnlyExtension;

impl ExtensionInterface for InlinesOnlyExtension {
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
        let child_renderer: SharedNodeRenderer = Rc::new(ChildRenderer);

        environment
            .add_inline_parser(Rc::new(NewlineParser), 200)?
            .add_inline_parser(Rc::new(BacktickParser::default()), 150)?
            .add_inline_parser(Rc::new(EscapableParser), 80)?
            .add_inline_parser(Rc::new(EntityParser), 70)?
            .add_inline_parser(Rc::new(AutolinkParser), 50)?
            .add_inline_parser(Rc::new(HtmlInlineParser::default()), 40)?
            .add_inline_parser(Rc::new(CloseBracketParser::default()), 30)?
            .add_inline_parser(Rc::new(OpenBracketParser), 20)?
            .add_inline_parser(Rc::new(BangParser), 10)?
            .add_renderer(DOCUMENT, Rc::clone(&child_renderer), 0)?
            .add_renderer(PARAGRAPH, child_renderer, 0)?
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

/// `ChildRenderer`: simply renders child elements as-is, adding newlines
/// as needed.
#[derive(Debug, Default, Clone, Copy)]
pub struct ChildRenderer;

impl Aware for ChildRenderer {}

impl NodeRendererInterface for ChildRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        let mut out = child_renderer.render_nodes(&node.children())?;
        if !node.is::<Document>() {
            out.push_str(&child_renderer.get_block_separator()?);
        }

        Ok(Some(out.into()))
    }
}
