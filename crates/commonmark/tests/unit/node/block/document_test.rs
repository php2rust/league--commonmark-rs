//! Upstream: league/commonmark tests/unit/Node/Block/DocumentTest.php

use std::cell::Ref;

use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::{Document, Paragraph};
use php2rs_league_commonmark::parser::Cursor;
use php2rs_league_commonmark::reference::{SharedReferenceMap, shared_reference_map};

fn document(node: &Node) -> Ref<'_, Document> {
    node.downcast::<Document>().unwrap()
}

#[test]
fn testDefaultConstructorAndGetReferenceMap() {
    let node = Document::node(None);
    let map = document(&node).get_reference_map();
    assert!(format!("{:?}", map.borrow()).starts_with("ReferenceMap "));
}

#[test]
fn testReferenceMapPassedIntoConstructor() {
    let map = shared_reference_map();
    let node = Document::node(Some(map.clone()));
    assert!(SharedReferenceMap::ptr_eq(
        &map,
        &document(&node).get_reference_map()
    ));
}

#[test]
fn testCanContain() {
    let node = Document::node(None);
    let block = Node::new(Paragraph::default());
    assert!(document(&node).can_contain(&block));
}

#[test]
fn testIsCode() {
    let node = Document::node(None);
    assert!(!document(&node).is_code());
}

#[test]
fn testMatchesNextLine() {
    let node = Document::node(None);
    let cursor = Cursor::new("");
    assert!(document(&node).matches_next_line(&cursor));
}
