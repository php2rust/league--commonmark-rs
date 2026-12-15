//! Upstream: league/commonmark tests/unit/Event/DocumentPreParsedEventTest.php

use std::cell::Cell;

use commonmark::event::{
    DOCUMENT_PRE_PARSED_EVENT, DocumentPreParsedEvent, EventInterface, Listener,
};
use commonmark::input::MarkdownInput;
use commonmark::node::block::Document;
use commonmark::parser::MarkdownParser;
use commonmark::share;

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
