//! Upstream: league/commonmark tests/unit/Reference/ReferenceMapTest.php

use php2rs_league_commonmark::reference::{Reference, ReferenceMap, ReferenceMapInterface};
use rstest::rstest;

#[test]
fn testAddNewReference() {
    let mut map = ReferenceMap::default();
    let reference = Reference::new("foo", "bar", "baz");
    map.add(reference.clone());

    assert!(map.contains("foo"));
    assert_eq!(map.get("foo"), Some(reference));
}

#[rstest]
#[case("ẞ")]
#[case("ß")]
#[case("SS")]
#[case("ss")]
fn testUnicodeCaseFolding(#[case] label: &str) {
    let mut map = ReferenceMap::default();
    map.add(Reference::new(label, "bar", "baz"));

    assert_eq!(
        ["ẞ", "ß", "SS", "ss"].map(|l| map.contains(l)),
        [true, true, true, true]
    );
}

#[test]
fn testOverwriteReference() {
    let mut map = ReferenceMap::default();
    map.add(Reference::new("foo", "bar", "baz"));
    let reference2 = Reference::new("foo", "baz", "baz");
    map.add(reference2.clone());

    assert!(map.contains("foo"));
    assert_eq!(map.get("foo"), Some(reference2));
    assert_eq!(map.count(), 1);
}

#[test]
fn testGetReferenceWhenNotExists() {
    let mut map = ReferenceMap::default();
    assert_eq!(map.get("foo"), None);
}

#[test]
fn testGetIterator() {
    let mut map = ReferenceMap::default();
    let ref1 = Reference::new("foo", "aaa", "aaa");
    let ref2 = Reference::new("bar", "bbb", "bbb");
    map.add(ref1.clone());
    map.add(ref2.clone());

    let references: Vec<Reference> = map.references().into_iter().map(|(_, r)| r).collect();
    assert_eq!(references.len(), 2);
    assert!(references.contains(&ref1));
    assert!(references.contains(&ref2));
}

#[test]
fn testCount() {
    let mut map = ReferenceMap::default();
    map.add(Reference::new("foo", "aaa", "aaa"));
    map.add(Reference::new("bar", "bbb", "bbb"));

    assert_eq!(map.count(), 2);
}
