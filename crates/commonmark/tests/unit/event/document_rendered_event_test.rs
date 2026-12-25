//! Upstream: league/commonmark tests/unit/Event/DocumentRenderedEventTest.php

use std::cell::Cell;

use php2rs_league_commonmark::event::{
    DOCUMENT_RENDERED_EVENT, DocumentRenderedEvent, EventInterface, Listener,
};
use php2rs_league_commonmark::node::block::Document;
use php2rs_league_commonmark::output::RenderedContent;
use php2rs_league_commonmark::renderer::DocumentRendererInterface;
use php2rs_league_commonmark::renderer::html_renderer::HtmlRenderer;
use php2rs_league_commonmark::share;

use super::support::environment;

/// Upstream mocks `RenderedContentInterface`; these are two different
/// documents' outputs.
#[test]
fn testGettersAndReplacers() {
    let output = RenderedContent::new(Document::node(None), "");
    let output_document = output.get_document().clone();
    let mut event = DocumentRenderedEvent::new(output);
    assert!(event.get_output().get_document().ptr_eq(&output_document));

    // Replace the output with something else - the getter should return something different now
    event.replace_output(RenderedContent::new(Document::node(None), ""));
    assert!(!event.get_output().get_document().ptr_eq(&output_document));
}

#[test]
fn testEventDispatchedAtCorrectTime() {
    let was_called = share(Cell::new(false));
    let environment = environment();
    let flag = was_called.clone();
    let listener: Listener = share(move |event: &mut dyn EventInterface| {
        flag.set(true);
        event
            .downcast_mut::<DocumentRenderedEvent>()
            .unwrap()
            .replace_output(RenderedContent::new(Document::node(None), "foo"));
        Ok(())
    });
    environment
        .add_event_listener(DOCUMENT_RENDERED_EVENT, listener, 0)
        .unwrap();

    let renderer = HtmlRenderer::new(environment);
    let result = renderer.render_document(&Document::node(None)).unwrap();

    assert!(was_called.get());
    assert_eq!(result.to_string(), "foo");
}
