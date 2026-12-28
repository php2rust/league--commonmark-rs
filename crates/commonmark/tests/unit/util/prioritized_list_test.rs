//! Upstream: league/commonmark tests/unit/Util/PrioritizedListTest.php

use php2rs_league_commonmark::util::prioritized_list::PrioritizedList;

#[test]
fn testAddSamePriorities() {
    let mut list = PrioritizedList::default();
    list.add("foo", 0);
    list.add("bar", 0);

    let items: Vec<&str> = list.iter().copied().collect();
    assert_eq!(items, ["foo", "bar"]);
}

#[test]
fn testAddDifferentPriorities() {
    let mut list = PrioritizedList::default();
    list.add("foo", 0);
    list.add("bar", 100);
    list.add("baz", -20);

    let items: Vec<&str> = list.iter().copied().collect();
    assert_eq!(items, ["bar", "foo", "baz"]);
}
