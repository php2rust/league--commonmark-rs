//! Upstream: league/commonmark tests/unit/Normalizer/UniqueSlugNormalizerTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::normalizer::slug_normalizer::SlugNormalizer;
use php2rs_league_commonmark::normalizer::unique_slug_normalizer::UniqueSlugNormalizer;
use php2rs_league_commonmark::normalizer::{
    TextNormalizerInterface, UniqueSlugNormalizerInterface,
};

fn normalizer(reserved: &[&str]) -> UniqueSlugNormalizer {
    UniqueSlugNormalizer::new(
        Box::new(SlugNormalizer::default()),
        reserved.iter().map(|s| (*s).to_owned()),
    )
}

/// `normalize()` of each text, in order.
fn normalize_all(normalizer: &mut UniqueSlugNormalizer, texts: &[&str]) -> Vec<String> {
    texts
        .iter()
        .map(|t| normalizer.normalize(t, &PhpArray::new()))
        .collect()
}

#[test]
fn testNormalize() {
    let mut normalizer = normalizer(&[]);
    let texts = ["test"; 4];
    assert_eq!(
        normalize_all(&mut normalizer, &texts),
        ["test", "test-1", "test-2", "test-3"]
    );
    normalizer.clear_history();
    assert_eq!(
        normalize_all(&mut normalizer, &texts),
        ["test", "test-1", "test-2", "test-3"]
    );
}

#[test]
fn testNormalizeWhenSuffixWasAlreadyTakenByAnotherSlug() {
    // A slug which happens to look like a suffixed one occupies that suffix, so the
    // next collision has to skip past it instead of handing out a duplicate.
    assert_eq!(
        normalize_all(&mut normalizer(&[]), &["test 1", "test", "test"]),
        ["test-1", "test", "test-2"]
    );
}

#[test]
fn testNormalizeWhenSuffixIsTakenAfterSuffixingHasBegun() {
    assert_eq!(
        normalize_all(
            &mut normalizer(&[]),
            &["test", "test", "test 2", "test", "test 1", "test"]
        ),
        ["test", "test-1", "test-2", "test-3", "test-1-1", "test-4"]
    );
}

#[test]
fn testNormalizeEmptySlugs() {
    assert_eq!(
        normalize_all(&mut normalizer(&[]), &["", "", ""]),
        ["", "-1", "-2"]
    );
}

#[test]
fn testReservedSlugsAreTreatedAsAlreadyUsed() {
    assert_eq!(
        normalize_all(
            &mut normalizer(&["test", "example"]),
            &["test", "test", "example", "other"]
        ),
        ["test-1", "test-2", "example-1", "other"]
    );
}

#[test]
fn testReservedSlugWithSuffixIsSkippedOver() {
    assert_eq!(
        normalize_all(&mut normalizer(&["test-1"]), &["test", "test", "test 1"]),
        ["test", "test-2", "test-1-1"]
    );
}

#[test]
fn testReservedSlugsSurviveClearHistory() {
    let mut normalizer = normalizer(&["test"]);
    assert_eq!(
        normalize_all(&mut normalizer, &["test", "test"]),
        ["test-1", "test-2"]
    );
    normalizer.clear_history();
    assert_eq!(
        normalize_all(&mut normalizer, &["test", "test"]),
        ["test-1", "test-2"]
    );
}

#[test]
fn testClearHistoryForgetsPreviouslyUsedSuffixes() {
    let mut normalizer = normalizer(&[]);
    assert_eq!(
        normalize_all(&mut normalizer, &["test", "test"]),
        ["test", "test-1"]
    );
    normalizer.clear_history();
    assert_eq!(
        normalize_all(&mut normalizer, &["test 1", "test", "test"]),
        ["test-1", "test", "test-2"]
    );
}
