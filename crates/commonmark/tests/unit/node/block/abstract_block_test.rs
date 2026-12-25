//! Upstream: league/commonmark tests/unit/Node/Block/AbstractBlockTest.php

use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::Paragraph;
use php2rs_league_commonmark::node::inline::Text;

use crate::support::assert_error;

/// Upstream's anonymous `AbstractBlock` subclass and its mock parent are
/// paragraphs here.
fn block() -> Node {
    Node::new(Paragraph::default())
}

#[test]
fn testSetParent() {
    let block = block();
    let parent = self::block();

    block.set_parent(Some(&parent)).unwrap();
    assert!(block.parent().is_some_and(|p| p.ptr_eq(&parent)));

    block.set_parent(None).unwrap();
    assert!(block.parent().is_none());
}

#[test]
fn testSetParentWithInvalidNode() {
    let block = block();
    let inline = Text::node("");
    assert_error(
        block.set_parent(Some(&inline)),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "Parent of block must also be block (cannot be inline)",
    );
}

#[test]
fn testGetStartLine() {
    let block = block();
    block.set_start_line(Some(42));
    assert_eq!(block.start_line(), Some(42));
}

#[test]
fn testGetSetEndLine() {
    let block = block();
    block.set_end_line(Some(42));
    assert_eq!(block.end_line(), Some(42));
}
