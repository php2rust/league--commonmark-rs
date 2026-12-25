//! Upstream: league/commonmark tests/unit/Util/ArrayCollectionTest.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};
use php2rs_league_commonmark::util::array_collection::ArrayCollection;
use rstest::rstest;

use crate::support::json_array;

/// A PHP array from JSON (`{"2": "a"}` = `[2 => 'a']`).
fn array(json: &str) -> PhpArray {
    json_array(json)
}

fn collection(json: &str) -> ArrayCollection {
    ArrayCollection::new(array(json))
}

fn key(n: i64) -> Key {
    Key::from(n)
}

#[test]
fn testConstructorAndToArray() {
    assert_eq!(ArrayCollection::default().to_array(), PhpArray::new());
    assert_eq!(collection("[]").to_array(), array("[]"));
    assert_eq!(
        collection(r#"["foo", "bar"]"#).to_array(),
        array(r#"["foo", "bar"]"#)
    );
}

#[test]
fn testFirst() {
    assert_eq!(collection(r#"["foo", "bar"]"#).first(), Value::from("foo"));
}

#[test]
fn testLast() {
    assert_eq!(collection(r#"["foo", "bar"]"#).last(), Value::from("bar"));
}

#[test]
fn testGetIterator() {
    let collection = collection(r#"["foo", "bar"]"#);
    let mut copy = PhpArray::new();
    for (k, v) in collection.iter() {
        copy.insert(k.clone(), v.clone());
    }
    assert_eq!(copy, array(r#"["foo", "bar"]"#));
}

#[test]
fn testOffsetExists() {
    let collection = collection(r#"{"0": "foo", "2": "bar", "3": 3, "4": null}"#);
    let exists = [0, 2, 3, 4, 1].map(|n| collection.offset_exists(&key(n)));
    assert_eq!(exists, [true, true, true, true, false]);
}

#[test]
fn testOffsetGet() {
    let collection = collection(r#"{"0": "foo", "2": "bar"}"#);
    assert_eq!(
        [
            collection.offset_get(&key(0)),
            collection.offset_get(&key(2))
        ],
        [Value::from("foo"), Value::from("bar")]
    );
}

#[test]
fn testOffsetSet() {
    let mut collection = ArrayCollection::default();
    collection.offset_set(None, Value::from("foo"));
    assert_eq!(collection.to_array(), array(r#"["foo"]"#));
    collection.offset_set(None, Value::from("bar"));
    assert_eq!(collection.to_array(), array(r#"["foo", "bar"]"#));

    let mut collection = self::collection(r#"["foo"]"#);
    collection.offset_set(Some(key(42)), Value::Bool(true));
    assert_eq!(collection.to_array(), array(r#"{"0": "foo", "42": true}"#));
    collection.offset_set(Some(key(42)), Value::Bool(false));
    assert_eq!(collection.to_array(), array(r#"{"0": "foo", "42": false}"#));
}

#[test]
fn testOffsetUnset() {
    let mut collection = collection(r#"["foo", "bar", "baz"]"#);
    collection.offset_unset(&key(0));
    assert_eq!(collection.to_array(), array(r#"{"1": "bar", "2": "baz"}"#));
    collection.offset_unset(&key(9999));
    assert_eq!(collection.to_array(), array(r#"{"1": "bar", "2": "baz"}"#));
    collection.offset_unset(&key(1));
    assert_eq!(collection.to_array(), array(r#"{"2": "baz"}"#));
    collection.offset_unset(&key(2));
    assert_eq!(collection.to_array(), PhpArray::new());
}

#[test]
fn testOffsetUnsetWithNulls() {
    let mut collection = collection(r#"{"2": null}"#);
    collection.offset_unset(&key(99999));
    assert_eq!(collection.to_array(), array(r#"{"2": null}"#));
    collection.offset_unset(&key(2));
    assert_eq!(collection.to_array(), PhpArray::new());
}

#[rstest]
#[case(0, None, r#"{"0": "foo", "1": "bar", "2": "baz", "42": "ftw"}"#)]
#[case(0, Some(99), r#"{"0": "foo", "1": "bar", "2": "baz", "42": "ftw"}"#)]
#[case(0, Some(4), r#"{"0": "foo", "1": "bar", "2": "baz", "42": "ftw"}"#)]
#[case(0, Some(3), r#"["foo", "bar", "baz"]"#)]
#[case(0, Some(2), r#"["foo", "bar"]"#)]
#[case(0, Some(1), r#"["foo"]"#)]
#[case(0, Some(0), "[]")]
#[case(1, None, r#"{"1": "bar", "2": "baz", "42": "ftw"}"#)]
#[case(1, Some(99), r#"{"1": "bar", "2": "baz", "42": "ftw"}"#)]
#[case(1, Some(3), r#"{"1": "bar", "2": "baz", "42": "ftw"}"#)]
#[case(1, Some(2), r#"{"1": "bar", "2": "baz"}"#)]
#[case(1, Some(1), r#"{"1": "bar"}"#)]
#[case(1, Some(0), "[]")]
#[case(2, None, r#"{"2": "baz", "42": "ftw"}"#)]
#[case(2, Some(99), r#"{"2": "baz", "42": "ftw"}"#)]
#[case(2, Some(2), r#"{"2": "baz", "42": "ftw"}"#)]
#[case(2, Some(1), r#"{"2": "baz"}"#)]
#[case(2, Some(0), "[]")]
#[case(3, None, r#"{"42": "ftw"}"#)]
#[case(3, Some(99), r#"{"42": "ftw"}"#)]
#[case(3, Some(1), r#"{"42": "ftw"}"#)]
#[case(3, Some(0), "[]")]
#[case(4, None, "[]")]
#[case(99, None, "[]")]
#[case(99, Some(99), "[]")]
fn testSlice(#[case] offset: i64, #[case] length: Option<i64>, #[case] expected: &str) {
    let collection = collection(r#"{"0": "foo", "1": "bar", "2": "baz", "42": "ftw"}"#);
    assert_eq!(collection.slice(offset, length), array(expected));
}

#[rstest]
#[case("[]")]
#[case("[1]")]
#[case(r#"{"2": 1, "3": "foo"}"#)]
fn testToArray(#[case] json: &str) {
    assert_eq!(collection(json).to_array(), array(json));
}
