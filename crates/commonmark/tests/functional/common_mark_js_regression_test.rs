//! Upstream: league/commonmark tests/functional/CommonMarkJSRegressionTest.php

use super::spec_test::failures;

/// commonmark.js 0.31.1 `test/regression.txt`.
#[test]
fn testSpecExample() {
    assert_eq!(
        failures("spec/commonmark.js-regression.txt"),
        Vec::<String>::new()
    );
}
