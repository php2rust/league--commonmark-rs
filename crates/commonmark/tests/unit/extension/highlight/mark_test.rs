//! Upstream: league/commonmark tests/unit/Extension/Highlight/MarkTest.php

use php2rs_league_commonmark::extension::common_mark::node::inline::Delimited;
use php2rs_league_commonmark::extension::highlight::Mark;

#[test]
fn testEmptyConstructor() {
    let emphasis = Mark::node(None);
    let emphasis = emphasis.downcast::<Mark>().unwrap();
    assert_eq!(emphasis.get_opening_delimiter(), "==");
    assert_eq!(emphasis.get_closing_delimiter(), "==");
}

#[test]
fn testConstructor() {
    let emphasis = Mark::node(Some("==~"));
    let emphasis = emphasis.downcast::<Mark>().unwrap();
    assert_eq!(emphasis.get_opening_delimiter(), "==~");
    assert_eq!(emphasis.get_closing_delimiter(), "==~");
}
