//! `FootnoteExtension`: footnotes, referenced (`[^label]`) or anonymous
//! (`^[text]`).
//!
//! Upstream: league/commonmark src/Extension/Footnote/FootnoteExtension.php

#![expect(
    clippy::disallowed_types,
    reason = "parsers, listeners and renderers are shared like PHP objects by the environment"
)]

mod bracket_scanner;
pub mod event;
pub mod node;
pub mod parser;
pub mod renderer;

use std::rc::Rc;

pub use self::event::{
    AnonymousFootnotesListener, FixOrphanedFootnotesAndRefsListener, GatherFootnotesListener,
    NumberFootnotesListener,
};
use self::node::{FOOTNOTE, FOOTNOTE_BACKREF, FOOTNOTE_CONTAINER, FOOTNOTE_REF};
pub use self::node::{Footnote, FootnoteBackref, FootnoteContainer, FootnoteRef};
pub use self::parser::{
    AnonymousFootnoteRefParser, FootnoteBangParser, FootnoteParser, FootnoteRefParser,
    FootnoteStartParser,
};
pub use self::renderer::{
    FootnoteBackrefRenderer, FootnoteContainerRenderer, FootnoteRefRenderer, FootnoteRenderer,
};
use crate::config::{Configuration, Expect};
use crate::environment::{Environment, ExtensionInterface};
use crate::event::{DOCUMENT_PARSED_EVENT, DocumentParsedEvent};
use crate::exception::Result;

/// `FootnoteExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct FootnoteExtension;

impl ExtensionInterface for FootnoteExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        builder.add_schema(
            "footnote",
            Expect::structure([
                (
                    "backref_class",
                    Expect::string().default("footnote-backref"),
                ),
                ("backref_symbol", Expect::string().default("↩")),
                ("container_add_hr", Expect::bool().default(true)),
                ("container_class", Expect::string().default("footnotes")),
                ("enable_inline_footnotes", Expect::bool().default(true)),
                ("ref_class", Expect::string().default("footnote-ref")),
                ("ref_id_prefix", Expect::string().default("fnref:")),
                ("footnote_class", Expect::string().default("footnote")),
                ("footnote_id_prefix", Expect::string().default("fn:")),
            ]),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        if environment
            .get_configuration()
            .get("footnote/enable_inline_footnotes")?
            .is_truthy()
        {
            environment.add_inline_parser(Rc::new(AnonymousFootnoteRefParser::default()), 35)?;
            let listener = Rc::new(AnonymousFootnotesListener::default());
            let target = Rc::clone(&listener);
            environment.add_event_listener_on(
                DOCUMENT_PARSED_EVENT,
                Rc::new(move |event| {
                    event
                        .downcast_mut::<DocumentParsedEvent>()
                        .map_or(Ok(()), |event| target.on_document_parsed(event))
                }),
                listener.as_ref(),
                40,
            )?;
        }

        environment
            .add_block_start_parser(Rc::new(FootnoteStartParser), 51)?
            .add_inline_parser(Rc::new(FootnoteRefParser::default()), 51)?
            // Only needs to run before the core BangParser, so other parsers can
            // still handle "![" first
            .add_inline_parser(Rc::new(FootnoteBangParser), 11)?
            .add_renderer(
                FOOTNOTE_CONTAINER,
                Rc::new(FootnoteContainerRenderer::default()),
                0,
            )?
            .add_renderer(FOOTNOTE, Rc::new(FootnoteRenderer::default()), 0)?
            .add_renderer(FOOTNOTE_REF, Rc::new(FootnoteRefRenderer::default()), 0)?
            .add_renderer(
                FOOTNOTE_BACKREF,
                Rc::new(FootnoteBackrefRenderer::default()),
                0,
            )?;

        let fix_orphaned = Rc::new(FixOrphanedFootnotesAndRefsListener::default());
        let target = Rc::clone(&fix_orphaned);
        environment.add_event_listener_on(
            DOCUMENT_PARSED_EVENT,
            Rc::new(move |event| {
                event
                    .downcast_mut::<DocumentParsedEvent>()
                    .map_or(Ok(()), |event| target.on_document_parsed(event))
            }),
            fix_orphaned.as_ref(),
            30,
        )?;
        environment.add_event_listener_on(
            DOCUMENT_PARSED_EVENT,
            Rc::new(|event| {
                event
                    .downcast_mut::<DocumentParsedEvent>()
                    .map_or(Ok(()), |event| {
                        NumberFootnotesListener::on_document_parsed(event)
                    })
            }),
            &NumberFootnotesListener,
            20,
        )?;
        let gather = Rc::new(GatherFootnotesListener::default());
        let target = Rc::clone(&gather);
        environment.add_event_listener_on(
            DOCUMENT_PARSED_EVENT,
            Rc::new(move |event| {
                event
                    .downcast_mut::<DocumentParsedEvent>()
                    .map_or(Ok(()), |event| target.on_document_parsed(event))
            }),
            gather.as_ref(),
            10,
        )?;

        Ok(())
    }
}
