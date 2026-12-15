//! Upstream: league/commonmark tests/functional/CMarkRegressionTest.php

use super::spec_test::failures;

/// cmark 0.31.1 `test/regression.txt` (example 21 is only skipped on PHP
/// < 8.1).
#[test]
fn testSpecExample() {
    assert_eq!(failures("spec/cmark-regression.txt"), Vec::<String>::new());
}
