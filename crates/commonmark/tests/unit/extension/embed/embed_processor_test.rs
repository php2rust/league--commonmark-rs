//! Upstream: league/commonmark tests/unit/Extension/Embed/EmbedProcessorTest.php

use php2rs_league_commonmark::event::DocumentParsedEvent;
use php2rs_league_commonmark::extension::common_mark::node::inline::Link;
use php2rs_league_commonmark::extension::embed::{
    Embed, EmbedProcessor, FALLBACK_LINK, FALLBACK_REMOVE,
};
use php2rs_league_commonmark::node::block::{Document, Paragraph};
use php2rs_league_commonmark::share;

use super::fake_adapter::{FakeAdapter, MockAdapter};

#[test]
fn testUpdatesEmbeds() {
    let adapter = share(FakeAdapter::default());
    let processor = EmbedProcessor::new(adapter.clone(), FALLBACK_REMOVE);

    let document = Document::node(None);
    let embed1 = Embed::node("https://www.youtube.com/watch?v=dQw4w9WgXcQ", None);
    let embed2 = Embed::node("https://www.youtube.com/watch?v=jsYAYXeVtoM", None);
    document.append_child(&embed1).unwrap();
    document.append_child(&embed2).unwrap();

    processor
        .invoke(&DocumentParsedEvent::new(document))
        .unwrap();

    assert_eq!(
        adapter.get_updated_embeds(),
        [embed1.clone(), embed2.clone()]
    );
    assert!(
        embed1
            .downcast::<Embed>()
            .unwrap()
            .get_embed_code()
            .is_some()
    );
    assert!(
        embed2
            .downcast::<Embed>()
            .unwrap()
            .get_embed_code()
            .is_some()
    );
}

#[test]
fn testNoUpdatesEmbedsWithoutEmbeds() {
    let adapter = share(MockAdapter::default());
    let processor = EmbedProcessor::new(adapter.clone(), FALLBACK_REMOVE);

    let document = Document::node(None);

    processor
        .invoke(&DocumentParsedEvent::new(document))
        .unwrap();

    assert_eq!(adapter.calls.borrow().len(), 0);
}

#[test]
fn testWithFallbackRemove() {
    // A fake adapter that doesn't do anything (like updating the embed codes)
    let adapter = share(MockAdapter::default());

    let processor = EmbedProcessor::new(adapter, FALLBACK_REMOVE);

    let document = Document::node(None);
    document
        .append_child(&Embed::node(
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            None,
        ))
        .unwrap();
    document
        .append_child(&Embed::node(
            "https://www.youtube.com/watch?v=jsYAYXeVtoM",
            None,
        ))
        .unwrap();

    processor
        .invoke(&DocumentParsedEvent::new(document.clone()))
        .unwrap();

    assert!(!document.has_children());
}

#[test]
fn testWithFallbackLink() {
    // A fake adapter that doesn't do anything (like updating the embed codes)
    let adapter = share(MockAdapter::default());

    let processor = EmbedProcessor::new(adapter, FALLBACK_LINK);

    let document = Document::node(None);
    document
        .append_child(&Embed::node(
            "https://www.youtube.com/watch?v=dQw4w9WgXcQ",
            None,
        ))
        .unwrap();
    document
        .append_child(&Embed::node(
            "https://www.youtube.com/watch?v=jsYAYXeVtoM",
            None,
        ))
        .unwrap();

    processor
        .invoke(&DocumentParsedEvent::new(document.clone()))
        .unwrap();

    let first = document.first_child().unwrap();
    assert!(first.is::<Paragraph>());
    let link = first.first_child().unwrap();
    assert!(link.is::<Link>());
    assert_eq!(
        link.downcast::<Link>().unwrap().url,
        "https://www.youtube.com/watch?v=dQw4w9WgXcQ"
    );

    let last = document.last_child().unwrap();
    assert!(last.is::<Paragraph>());
    let link = last.first_child().unwrap();
    assert!(link.is::<Link>());
    assert_eq!(
        link.downcast::<Link>().unwrap().url,
        "https://www.youtube.com/watch?v=jsYAYXeVtoM"
    );
}
