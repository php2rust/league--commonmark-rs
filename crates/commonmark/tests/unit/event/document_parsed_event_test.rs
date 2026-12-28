//! Upstream: league/commonmark tests/unit/Event/DocumentParsedEventTest.php

use std::cell::Cell;

use php2rs_league_commonmark::event::{
    DOCUMENT_PARSED_EVENT, DocumentParsedEvent, EventInterface, Listener,
};
use php2rs_league_commonmark::node::block::Document;
use php2rs_league_commonmark::parser::MarkdownParser;
use php2rs_league_commonmark::share;

use super::support::environment;

#[test]
fn testGetDocument() {
    let document = Document::node(None);
    let event = DocumentParsedEvent::new(document.clone());
    assert!(event.get_document().ptr_eq(&document));
}

#[test]
fn testEventDispatchedAtCorrectTime() {
    let was_called = share(Cell::new(false));
    let environment = environment();
    let flag = was_called.clone();
    let listener: Listener = share(move |event: &mut dyn EventInterface| {
        assert!(event.downcast_mut::<DocumentParsedEvent>().is_some());
        flag.set(true);
        Ok(())
    });
    environment
        .add_event_listener(DOCUMENT_PARSED_EVENT, listener, 0)
        .unwrap();

    let mut parser = MarkdownParser::new(environment);
    parser.parse(b"hello world").unwrap();

    assert!(was_called.get());
}
