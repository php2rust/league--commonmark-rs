//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Node/Inline/EmphasisTest.php

use php2rs_league_commonmark::extension::common_mark::node::inline::{Delimited, Emphasis};

#[test]
fn testEmptyConstructor() {
    let emphasis = Emphasis::node(None);
    let emphasis = emphasis.downcast::<Emphasis>().unwrap();
    assert_eq!(emphasis.get_opening_delimiter(), "_");
    assert_eq!(emphasis.get_closing_delimiter(), "_");
}

#[test]
fn testConstructor() {
    let emphasis = Emphasis::node(Some("*"));
    let emphasis = emphasis.downcast::<Emphasis>().unwrap();
    assert_eq!(emphasis.get_opening_delimiter(), "*");
    assert_eq!(emphasis.get_closing_delimiter(), "*");
}
