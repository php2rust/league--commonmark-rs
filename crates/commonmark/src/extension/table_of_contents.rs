//! `TableOfContentsExtension`: a table of contents of the headings that
//! have a permalink (the HeadingPermalink extension).
//!
//! Upstream: league/commonmark src/Extension/TableOfContents/TableOfContentsExtension.php

#![expect(
    clippy::disallowed_types,
    reason = "parsers, listeners and renderers are shared like PHP objects by the environment"
)]

pub mod builder;
pub mod generator;
pub mod node;
pub mod normalizer;
pub mod placeholder_parser;
pub mod renderer;

use std::rc::Rc;

use php2rs_compatibility_tools::value::Value;

pub use self::builder::{
    POSITION_BEFORE_HEADINGS, POSITION_PLACEHOLDER, POSITION_TOP, TableOfContentsBuilder,
};
pub use self::generator::{
    NORMALIZE_DISABLED, NORMALIZE_FLAT, NORMALIZE_RELATIVE, TableOfContentsGenerator,
    TableOfContentsGeneratorInterface,
};
pub use self::node::{
    TABLE_OF_CONTENTS, TABLE_OF_CONTENTS_PLACEHOLDER, TABLE_OF_CONTENTS_REFERENCE, TableOfContents,
    TableOfContentsPlaceholder, TableOfContentsReference, TableOfContentsRenderCache,
};
pub use self::placeholder_parser::TableOfContentsPlaceholderParser;
pub use self::renderer::{
    TableOfContentsPlaceholderRenderer, TableOfContentsReferenceRenderer, TableOfContentsRenderer,
};
use crate::config::{AnyOfItem, Configuration, Expect};
use crate::environment::{Environment, ExtensionInterface};
use crate::event::{
    DOCUMENT_PARSED_EVENT, DOCUMENT_PRE_RENDER_EVENT, DocumentParsedEvent, DocumentPreRenderEvent,
};
use crate::exception::Result;
use crate::extension::common_mark::node::block::{TYPE_BULLET, TYPE_ORDERED};
use crate::extension::common_mark::renderer::block::ListBlockRenderer;
use crate::renderer::string_option;
use crate::util::preg;

/// `TableOfContentsExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct TableOfContentsExtension;

impl ExtensionInterface for TableOfContentsExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        builder.add_schema(
            "table_of_contents",
            Expect::structure([
                (
                    "position",
                    Expect::any_of_values([
                        POSITION_BEFORE_HEADINGS,
                        POSITION_PLACEHOLDER,
                        POSITION_TOP,
                    ])
                    .default(POSITION_TOP),
                ),
                (
                    "style",
                    Expect::any_of_values([TYPE_BULLET, TYPE_ORDERED]).default(TYPE_BULLET),
                ),
                (
                    "normalize",
                    Expect::any_of_values([NORMALIZE_RELATIVE, NORMALIZE_FLAT, NORMALIZE_DISABLED])
                        .default(NORMALIZE_RELATIVE),
                ),
                (
                    "min_heading_level",
                    Expect::int().min(1.0).max(6.0).default(1),
                ),
                (
                    "max_heading_level",
                    Expect::int().min(1.0).max(6.0).default(6),
                ),
                ("html_class", Expect::string().default("table-of-contents")),
                (
                    "placeholder",
                    Expect::any_of(vec![
                        AnyOfItem::Schema(Expect::string()),
                        AnyOfItem::Schema(Expect::null()),
                    ])
                    .default(Value::Null),
                ),
                (
                    "max_placeholder_entries",
                    Expect::any_of(vec![
                        AnyOfItem::Schema(Expect::int().min(0.0)),
                        AnyOfItem::Schema(Expect::null()),
                    ])
                    .default(Value::Null),
                ),
            ]),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        let builder = Rc::new(TableOfContentsBuilder::default());
        environment.add_renderer(
            TABLE_OF_CONTENTS,
            Rc::new(TableOfContentsRenderer::new(Rc::new(ListBlockRenderer))),
            0,
        )?;
        let target = Rc::clone(&builder);
        environment.add_event_listener_on(
            DOCUMENT_PARSED_EVENT,
            Rc::new(move |event| {
                event
                    .downcast_mut::<DocumentParsedEvent>()
                    .map_or(Ok(()), |event| target.on_document_parsed(event))
            }),
            builder.as_ref(),
            -150,
        )?;

        let position = environment
            .get_configuration()
            .get("table_of_contents/position")?;
        if matches!(&position, Value::String(p) if p.as_bytes() == POSITION_PLACEHOLDER.as_bytes())
        {
            // Lines starting with a letter are skipped at priority 249, so a
            // placeholder like "TOC" must be checked for before that
            let placeholder = string_option(
                &environment.get_configuration(),
                "table_of_contents/placeholder",
            )?;
            let starts_with_letter = preg::is_match(r"/^[ \t]*\pL/u", &placeholder)?;
            environment.add_block_start_parser(
                Rc::new(TableOfContentsPlaceholderParser::block_start_parser()),
                if starts_with_letter { 250 } else { 200 },
            )?;
            // If a placeholder cannot be replaced with a TOC element this
            // renderer will ensure the parser won't error out
            environment.add_renderer(
                TABLE_OF_CONTENTS_PLACEHOLDER,
                Rc::new(TableOfContentsPlaceholderRenderer),
                0,
            )?;
            // Placeholders become lightweight references to a single shared
            // TOC which is only rendered once
            environment.add_renderer(
                TABLE_OF_CONTENTS_REFERENCE,
                Rc::new(TableOfContentsReferenceRenderer),
                0,
            )?;
            // Non-HTML formats walk the node tree directly, so expand the
            // references back into complete copies there
            environment.add_event_listener_on(
                DOCUMENT_PRE_RENDER_EVENT,
                Rc::new(|event| {
                    event
                        .downcast_mut::<DocumentPreRenderEvent>()
                        .map_or(Ok(()), |event| {
                            TableOfContentsBuilder::on_document_pre_render(event)
                        })
                }),
                builder.as_ref(),
                0,
            )?;
        }

        Ok(())
    }
}
