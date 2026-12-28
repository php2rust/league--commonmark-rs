//! Upstream: dflydev/dot-access-data tests/UtilTest.php

use php2rs_league_commonmark::dot_access_data::{Mode, is_assoc, merge_assoc_array};
use rstest::rstest;

use crate::support::{json, json_array};

#[test]
fn testIsAssoc() {
    assert!(is_assoc(&json_array(r#"{"a": "A"}"#)));
    assert!(is_assoc(&json_array("[]")));
    assert!(!is_assoc(&json_array(r#"{"1": "One"}"#)));
}

#[rstest]
#[case::overwrite_shallow(r#"{"a": "A"}"#, r#"{"a": "B"}"#, Mode::Replace, r#"{"a": "B"}"#)]
#[case::overwrite_deep(
    r#"{"a": {"b": "B"}}"#,
    r#"{"a": {"b": "C"}}"#,
    Mode::Replace,
    r#"{"a": {"b": "C"}}"#
)]
#[case::preserve_shallow(r#"{"a": "A"}"#, r#"{"a": "B"}"#, Mode::Preserve, r#"{"a": "A"}"#)]
#[case::preserve_deep(
    r#"{"a": {"b": "B"}}"#,
    r#"{"a": {"b": "C"}}"#,
    Mode::Preserve,
    r#"{"a": {"b": "B"}}"#
)]
#[case::combined(
    r#"{"a": {"b": "B"}}"#,
    r#"{"a": {"c": "C"}}"#,
    Mode::Replace,
    r#"{"a": {"b": "B", "c": "C"}}"#
)]
#[case::arrays_replaced(
    r#"{"a": ["b", "c"]}"#,
    r#"{"a": ["B", "C"]}"#,
    Mode::Replace,
    r#"{"a": ["B", "C"]}"#
)]
#[case::arrays_preserved(
    r#"{"a": ["b", "c"]}"#,
    r#"{"a": ["B", "C"]}"#,
    Mode::Preserve,
    r#"{"a": ["b", "c"]}"#
)]
#[case::arrays_merged(
    r#"{"a": 1, "b": 1, "n": [1], "x": "string", "y": {"stringindex": 1}}"#,
    r#"{"a": 2, "c": 2, "n": [2], "x": ["array"], "y": [2]}"#,
    Mode::Merge,
    r#"{"a": 2, "b": 1, "n": [1, 2], "x": ["array"], "y": {"stringindex": 1, "0": 2}, "c": 2}"#
)]
fn testMergeAssocArray(
    #[case] to: &str,
    #[case] from: &str,
    #[case] mode: Mode,
    #[case] expected_result: &str,
) {
    assert_eq!(
        merge_assoc_array(&json(to), &json(from), mode),
        json(expected_result)
    );
}
