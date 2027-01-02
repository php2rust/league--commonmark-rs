//! Upstream: league/commonmark tests/unit/Extension/SmartPunct/ReplaceUnpairedQuotesListenerTest.php

use php2rs_league_commonmark::event::DocumentParsedEvent;
use php2rs_league_commonmark::extension::common_mark::node::inline::Strong;
use php2rs_league_commonmark::extension::smart_punct::{Quote, ReplaceUnpairedQuotesListener};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::{Document, Paragraph};
use php2rs_league_commonmark::node::inline::Text;
use rstest::rstest;

#[rstest]
#[case(
    vec![Text::node("Don"), Quote::node("'"), Text::node("t you just love CommonMark?")],
    "Don’t you just love CommonMark?"
)]
#[case(
    vec![Quote::node("'"), Text::node("tis the season to be jolly")],
    "’tis the season to be jolly"
)]
#[case(
    vec![Quote::node("\""), Text::node("A paragraph with no closing quote.")],
    "“A paragraph with no closing quote."
)]
#[case(
    vec![Quote::node("“"), Text::node("A paragraph with no closing quote.")],
    "“A paragraph with no closing quote."
)]
fn testWithConsecutiveMerging(#[case] paragraph_nodes: Vec<Node>, #[case] expected_text: &str) {
    let document = Document::node(None);
    let paragraph = Node::new(Paragraph::default());
    document.append_child(&paragraph).unwrap();
    paragraph.replace_children(paragraph_nodes).unwrap();

    ReplaceUnpairedQuotesListener::default()
        .invoke(&DocumentParsedEvent::new(document))
        .unwrap();

    assert_eq!(paragraph.children().len(), 1);
    let first = paragraph.first_child().unwrap();
    assert!(first.is::<Text>());
    assert_eq!(first.literal().as_deref(), Some(expected_text));
}

#[test]
fn testWhenMergingNotPossible() {
    let document = Document::node(None);
    let paragraph = Node::new(Paragraph::default());
    document.append_child(&paragraph).unwrap();
    let strong = Strong::node(None);
    strong
        .append_child(&Text::node("This does not get merged"))
        .unwrap();
    paragraph
        .replace_children([Quote::node("\""), strong])
        .unwrap();

    ReplaceUnpairedQuotesListener::default()
        .invoke(&DocumentParsedEvent::new(document))
        .unwrap();

    assert_eq!(paragraph.children().len(), 2);
    let first = paragraph.first_child().unwrap();
    assert!(first.is::<Text>());
    assert_eq!(first.literal().as_deref(), Some("“"));
    assert!(paragraph.last_child().unwrap().is::<Strong>());
}
