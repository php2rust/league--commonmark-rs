//! Upstream: league/commonmark tests/unit/Delimiter/DelimiterTest.php

use php2rs_league_commonmark::delimiter::Delimiter;
use php2rs_league_commonmark::node::inline::Text;

/// Upstream mocks the `AbstractStringContainer`; a text node is one.
fn delimiter() -> Delimiter {
    Delimiter::new("*", 2, Text::node(""), true, false, None)
}

#[test]
fn testConstructorAndGetters() {
    let node = Text::node("");
    let delimiter = Delimiter::new("*", 2, node.clone(), true, false, None);
    assert_eq!(delimiter.get_char(), "*");
    assert_eq!(delimiter.get_length(), 2);
    assert_eq!(delimiter.get_original_length(), 2);
    assert!(delimiter.get_inline_node().ptr_eq(&node));
    assert!(delimiter.can_open());
    assert!(!delimiter.can_close());
    assert_eq!(delimiter.get_index(), None);

    let delimiter = Delimiter::new("_", 1, node.clone(), false, true, Some(7));
    assert_eq!(delimiter.get_char(), "_");
    assert_eq!(delimiter.get_length(), 1);
    assert_eq!(delimiter.get_original_length(), 1);
    assert!(delimiter.get_inline_node().ptr_eq(&node));
    assert!(!delimiter.can_open());
    assert!(delimiter.can_close());
    assert_eq!(delimiter.get_index(), Some(7));
}

#[test]
fn testSetActive() {
    let mut delimiter = delimiter();
    delimiter.set_active(true);
    assert!(delimiter.is_active());
    delimiter.set_active(false);
    assert!(!delimiter.is_active());
}

/// Delimiters link by their place in a stack; `0` stands for the
/// delimiter itself.
#[test]
fn testSetNext() {
    let mut delimiter = delimiter();
    delimiter.set_next(Some(0));
    assert_eq!(delimiter.get_next(), Some(0));
    delimiter.set_next(None);
    assert_eq!(delimiter.get_next(), None);
}

#[test]
fn testSetLength() {
    let mut delimiter = delimiter();
    delimiter.set_length(3);
    assert_eq!(delimiter.get_length(), 3);
    assert_eq!(delimiter.get_original_length(), 2);
}

#[test]
fn testSetPrevious() {
    let mut delimiter = delimiter();
    delimiter.set_previous(Some(0));
    assert_eq!(delimiter.get_previous(), Some(0));
    delimiter.set_previous(None);
    assert_eq!(delimiter.get_previous(), None);
}
