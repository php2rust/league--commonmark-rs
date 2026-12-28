//! Upstream: league/commonmark tests/unit/Node/NodeIteratorTest.php

use php2rs_league_commonmark::extension::common_mark::node::inline::Emphasis;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::{Document, Paragraph};
use php2rs_league_commonmark::node::inline::Text;

#[test]
fn testIterator() {
    let document = Document::node(None);
    let paragraph1 = Node::new(Paragraph::default());
    document.append_child(&paragraph1).unwrap();
    let text1 = Text::node("");
    paragraph1.append_child(&text1).unwrap();
    let emphasis = Emphasis::node(Some("*"));
    paragraph1.append_child(&emphasis).unwrap();
    let text2 = Text::node("");
    emphasis.append_child(&text2).unwrap();
    let paragraph2 = Node::new(Paragraph::default());
    document.append_child(&paragraph2).unwrap();
    let text3 = Text::node("");
    paragraph2.append_child(&text3).unwrap();

    let expected = [
        &document,
        &paragraph1,
        &text1,
        &emphasis,
        &text2,
        &paragraph2,
        &text3,
    ];
    let actual: Vec<Node> = document.iterator(0).collect();
    assert_eq!(actual.len(), expected.len());
    assert!(expected.iter().zip(&actual).all(|(e, a)| e.ptr_eq(a)));
}

#[test]
fn testSiblingChangesWhileIterating() {
    let document = Document::node(None);
    let paragraph1 = Node::new(Paragraph::default());
    document.append_child(&paragraph1).unwrap();
    let text1 = Text::node("");
    paragraph1.append_child(&text1).unwrap();
    let emphasis = Emphasis::node(Some("*"));
    paragraph1.append_child(&emphasis).unwrap();
    emphasis.append_child(&Text::node("")).unwrap();
    paragraph1.append_child(&Text::node("")).unwrap();

    assert_eq!(document.iterator(0).count(), 6);

    let mut nodes = Vec::new();
    for node in document.iterator(0) {
        // While iterating, removing the next() sibling node
        if node.ptr_eq(&text1) {
            emphasis.detach();
        }
        nodes.push(node);
    }

    // All of the nodes were visited, including the detached sibling...
    assert_eq!(nodes.len(), 6);
    // Even though that emphasis and its child were actually removed
    assert_eq!(document.iterator(0).count(), 4);
}
