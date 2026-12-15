//! The tests, built as one binary: each `tests/*.rs` file is a module.
//!
//! Upstream: none

#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::panic,
    non_snake_case,
    reason = "test code; a panic is a test failure, and test names are PHPUnit's"
)]

mod support;

mod config_messages_test;

/// dflydev/dot-access-data tests.
mod dflydev {
    mod data_test;
    mod util_test;
}

/// league/config tests.
mod league_config {
    mod configuration_test;
    mod exception {
        mod invalid_configuration_exception_test;
    }
}
