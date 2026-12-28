//! Upstream: league/commonmark tests/unit/Node/NodeWalkerTest.php

use php2rs_league_commonmark::extension::common_mark::node::inline::Emphasis;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::{Document, Paragraph};
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::node::node_walker::NodeWalkerEvent;

/// `[$event->getNode(), $event->isEntering()]`, compared by identity.
#[track_caller]
fn assert_event(event: Option<NodeWalkerEvent>, node: &Node, entering: bool) {
    let event = event.expect("an event");
    assert!(event.get_node().ptr_eq(node), "{:?}", event.get_node());
    assert_eq!(event.is_entering(), entering);
}

#[test]
fn testWalkEmptyBlockNode() {
    let node = Document::node(None);
    let mut walker = node.walker();

    assert_event(walker.next(), &node, true);
    assert_event(walker.next(), &node, false);
    assert!(walker.next().is_none());
    assert!(walker.next().is_none());
}

#[test]
fn testWalkEmptyInlineNode() {
    let node = Text::node("");
    let mut walker = node.walker();

    assert_event(walker.next(), &node, true);
    assert!(walker.next().is_none());
    assert!(walker.next().is_none());
}

#[test]
fn testWalkNestedNodes() {
    let document = Document::node(None);
    let paragraph = Node::new(Paragraph::default());
    document.append_child(&paragraph).unwrap();
    let text1 = Text::node("");
    paragraph.append_child(&text1).unwrap();
    let emphasis = Emphasis::node(Some("*"));
    paragraph.append_child(&emphasis).unwrap();
    let text2 = Text::node("");
    emphasis.append_child(&text2).unwrap();

    let mut walker = document.walker();

    assert_event(walker.next(), &document, true);
    assert_event(walker.next(), &paragraph, true);
    assert_event(walker.next(), &text1, true);
    assert_event(walker.next(), &emphasis, true);
    assert_event(walker.next(), &text2, true);
    assert_event(walker.next(), &emphasis, false);
    assert_event(walker.next(), &paragraph, false);
    assert_event(walker.next(), &document, false);
    assert!(walker.next().is_none());
    assert!(walker.next().is_none());
}

#[test]
fn testResumeAt() {
    let document = Document::node(None);
    let paragraph = Node::new(Paragraph::default());
    document.append_child(&paragraph).unwrap();
    let text = Text::node("");
    paragraph.append_child(&text).unwrap();

    let mut walker = document.walker();
    walker.next();
    walker.next();
    assert_event(walker.next(), &text, true);

    walker.resume_at(text.clone(), true);
    assert_event(walker.next(), &text, true);

    walker.resume_at(paragraph.clone(), true);
    assert_event(walker.next(), &paragraph, true);
    assert_event(walker.next(), &text, true);
}
