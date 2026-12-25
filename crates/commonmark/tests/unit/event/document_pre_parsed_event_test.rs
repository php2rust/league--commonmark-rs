//! Upstream: league/commonmark tests/unit/Event/DocumentPreParsedEventTest.php

use std::cell::Cell;

use php2rs_league_commonmark::event::{
    DOCUMENT_PRE_PARSED_EVENT, DocumentPreParsedEvent, EventInterface, Listener,
};
use php2rs_league_commonmark::input::MarkdownInput;
use php2rs_league_commonmark::node::block::Document;
use php2rs_league_commonmark::parser::MarkdownParser;
use php2rs_league_commonmark::share;

use super::support::environment;

#[test]
fn testGetDocument() {
    let document = Document::node(None);
    let markdown = MarkdownInput::from_text("");
    let event = DocumentPreParsedEvent::new(document.clone(), markdown.clone());
    assert!(event.get_document().ptr_eq(&document));
    assert_eq!(event.get_markdown(), &markdown);
}

#[test]
fn testEventDispatchedAtCorrectTime() {
    let was_called = share(Cell::new(false));
    let environment = environment();
    let flag = was_called.clone();
    let listener: Listener = share(move |event: &mut dyn EventInterface| {
        assert!(event.downcast_mut::<DocumentPreParsedEvent>().is_some());
        flag.set(true);
        Ok(())
    });
    environment
        .add_event_listener(DOCUMENT_PRE_PARSED_EVENT, listener, 0)
        .unwrap();

    let mut parser = MarkdownParser::new(environment);
    parser.parse(b"hello world").unwrap();

    assert!(was_called.get());
}
