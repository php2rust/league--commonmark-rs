//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Node/Inline/StrongTest.php

use php2rs_league_commonmark::extension::common_mark::node::inline::{Delimited, Strong};

#[test]
fn testEmptyConstructor() {
    let emphasis = Strong::node(None);
    let emphasis = emphasis.downcast::<Strong>().unwrap();
    assert_eq!(emphasis.get_opening_delimiter(), "**");
    assert_eq!(emphasis.get_closing_delimiter(), "**");
}

#[test]
fn testConstructor() {
    let emphasis = Strong::node(Some("__"));
    let emphasis = emphasis.downcast::<Strong>().unwrap();
    assert_eq!(emphasis.get_opening_delimiter(), "__");
    assert_eq!(emphasis.get_closing_delimiter(), "__");
}
