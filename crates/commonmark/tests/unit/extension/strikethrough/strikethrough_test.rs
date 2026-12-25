//! Upstream: league/commonmark tests/unit/Extension/Strikethrough/StrikethroughTest.php

use php2rs_league_commonmark::extension::common_mark::node::inline::Delimited;
use php2rs_league_commonmark::extension::strikethrough::Strikethrough;

#[test]
fn testEmptyConstructor() {
    let emphasis = Strikethrough::node(None);
    let emphasis = emphasis.downcast::<Strikethrough>().unwrap();
    assert_eq!(emphasis.get_opening_delimiter(), "~~");
    assert_eq!(emphasis.get_closing_delimiter(), "~~");
}

#[test]
fn testConstructor() {
    let emphasis = Strikethrough::node(Some("~~~"));
    let emphasis = emphasis.downcast::<Strikethrough>().unwrap();
    assert_eq!(emphasis.get_opening_delimiter(), "~~~");
    assert_eq!(emphasis.get_closing_delimiter(), "~~~");
}
