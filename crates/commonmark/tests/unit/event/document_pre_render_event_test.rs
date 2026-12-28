//! Upstream: league/commonmark tests/unit/Event/DocumentPreRenderEventTest.php

use std::cell::Cell;

use php2rs_league_commonmark::event::{
    DOCUMENT_PRE_RENDER_EVENT, DocumentPreRenderEvent, EventInterface, Listener,
};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::{Document, Paragraph};
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::renderer::DocumentRendererInterface;
use php2rs_league_commonmark::renderer::html_renderer::HtmlRenderer;
use php2rs_league_commonmark::share;

use super::support::environment;

#[test]
fn testGettersAndReplacers() {
    let document = Document::node(None);
    let event = DocumentPreRenderEvent::new(document.clone(), "html");
    assert!(event.get_document().ptr_eq(&document));
    assert_eq!(event.get_format(), "html");
}

#[test]
fn testEventDispatchedAtCorrectTime() {
    let document = Document::node(None);
    let paragraph = Node::new(Paragraph::default());
    document.append_child(&paragraph).unwrap();
    paragraph
        .append_child(&Text::node("Original text"))
        .unwrap();

    let was_called = share(Cell::new(false));
    let environment = environment();
    let flag = was_called.clone();
    let listener: Listener = share(move |event: &mut dyn EventInterface| {
        flag.set(true);
        let event = event.downcast_mut::<DocumentPreRenderEvent>().unwrap();
        event
            .get_document()
            .first_child()
            .unwrap()
            .replace_children([Text::node("New text")])
    });
    environment
        .add_event_listener(DOCUMENT_PRE_RENDER_EVENT, listener, 0)
        .unwrap();

    let renderer = HtmlRenderer::new(environment);
    let result = renderer.render_document(&document).unwrap().to_string();

    assert!(was_called.get());
    assert!(result.contains("New text"), "{result}");
    assert!(!result.contains("Original text"), "{result}");
}
