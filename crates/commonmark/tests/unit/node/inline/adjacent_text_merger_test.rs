//! Upstream: league/commonmark tests/unit/Node/Inline/AdjacentTextMergerTest.php

use php2rs_league_commonmark::node::block::Paragraph;
use php2rs_league_commonmark::node::inline::{Newline, SOFTBREAK, Text};
use php2rs_league_commonmark::node::{Node, adjacent_text_merger};

/// The paragraph of both merge tests, and its first and fifth children.
fn paragraph() -> (Node, Node, Node) {
    let paragraph = Node::new(Paragraph::default());
    let from = Text::node("https://eventum.example.net/history.php?iss");
    paragraph.append_child(&from).unwrap();
    paragraph.append_child(&Text::node("_")).unwrap();
    paragraph.append_child(&Text::node("id=107092")).unwrap();
    paragraph.append_child(&Newline::node(SOFTBREAK)).unwrap();
    let to = Text::node("https://gitlab.example.net/group/project/merge");
    paragraph.append_child(&to).unwrap();
    paragraph.append_child(&Text::node("_")).unwrap();
    paragraph
        .append_child(&Text::node("requests/39#note"))
        .unwrap();
    paragraph.append_child(&Text::node("_")).unwrap();
    paragraph.append_child(&Text::node("150630")).unwrap();
    (paragraph, from, to)
}

/// `[class is Text, literal]` of each child (`None` for a newline).
fn shape(node: &Node) -> Vec<Option<String>> {
    node.children()
        .iter()
        .map(|c| {
            if c.is::<Text>() {
                c.literal()
            } else {
                assert!(c.is::<Newline>(), "{c:?}");
                None
            }
        })
        .collect()
}

#[test]
fn testMergeTextNodesBetweenExclusive() {
    let (paragraph, from, to) = paragraph();

    adjacent_text_merger::merge_text_nodes_between_exclusive(&from, &to);

    let children = shape(&paragraph);
    assert_eq!(children.len(), 8);
    assert_eq!(
        children[..3],
        [
            Some("https://eventum.example.net/history.php?iss".to_owned()),
            Some("_id=107092".to_owned()),
            None
        ]
    );
}

#[test]
fn testMergeChildNodes() {
    let (paragraph, _, _) = paragraph();

    adjacent_text_merger::merge_child_nodes(&paragraph);

    assert_eq!(
        shape(&paragraph),
        [
            Some("https://eventum.example.net/history.php?iss_id=107092".to_owned()),
            None,
            Some(
                "https://gitlab.example.net/group/project/merge_requests/39#note_150630".to_owned()
            )
        ]
    );
}

/// `assertSame($expected, $actual)` for optional nodes.
#[track_caller]
fn assert_same(expected: Option<&Node>, actual: Option<Node>) {
    match (expected, actual) {
        (None, None) => {}
        (Some(e), Some(a)) => assert!(e.ptr_eq(&a), "not the same node"),
        (e, a) => panic!("expected {e:?}, got {a:?}"),
    }
}

#[test]
fn testMergeWithDirectlyAdjacentNodes() {
    let paragraph = Node::new(Paragraph::default());
    let text1 = Text::node("commonmark.thephpleague.com");
    paragraph.append_child(&text1).unwrap();

    adjacent_text_merger::merge_with_directly_adjacent_nodes(&text1);

    assert_eq!(paragraph.children().len(), 1);
    assert_same(Some(&text1), paragraph.first_child());
    assert_eq!(
        text1.literal().as_deref(),
        Some("commonmark.thephpleague.com")
    );

    paragraph.append_child(&Text::node("/2.0")).unwrap();
    adjacent_text_merger::merge_with_directly_adjacent_nodes(&text1);

    assert_eq!(paragraph.children().len(), 1);
    assert_same(Some(&text1), paragraph.first_child());
    assert_eq!(
        text1.literal().as_deref(),
        Some("commonmark.thephpleague.com/2.0")
    );

    let new = Text::node("://");
    paragraph.prepend_child(&new).unwrap();
    assert_same(Some(&new), text1.previous());
    assert_same(Some(&text1), new.next());
    assert_same(Some(&paragraph), text1.parent());
    assert_same(Some(&paragraph), new.parent());

    adjacent_text_merger::merge_with_directly_adjacent_nodes(&text1);

    assert_eq!(paragraph.children().len(), 1);
    assert_same(Some(&new), paragraph.first_child());
    assert_eq!(
        new.literal().as_deref(),
        Some("://commonmark.thephpleague.com/2.0")
    );
    assert_same(None, text1.previous());
    assert_same(None, text1.next());
    assert_same(None, text1.parent());
    assert_same(None, new.previous());
    assert_same(None, new.next());
    assert_same(Some(&paragraph), new.parent());

    let target = paragraph.first_child().unwrap();
    let new = Text::node("https");
    paragraph.prepend_child(&new).unwrap();
    paragraph.append_child(&Text::node("/")).unwrap();
    adjacent_text_merger::merge_with_directly_adjacent_nodes(&target);

    assert_eq!(paragraph.children().len(), 1);
    assert_same(Some(&new), paragraph.first_child());
    assert_eq!(
        new.literal().as_deref(),
        Some("https://commonmark.thephpleague.com/2.0/")
    );
}
