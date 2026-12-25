//! Upstream: league/config tests/Exception/InvalidConfigurationExceptionTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::config::invalid_configuration_for_option;
use rstest::rstest;

use crate::support::DateTimeImmutable;

#[rstest]
#[case::no_description(
    "foo",
    Value::from("bar"),
    None,
    "Invalid config option for \"foo\": bar"
)]
#[case::description(
    "foo",
    Value::from("bar"),
    Some("Expected \"foo\""),
    "Invalid config option for \"foo\": bar (Expected \"foo\")"
)]
#[case::object(
    "foo",
    Value::new_object(DateTimeImmutable),
    None,
    "Invalid config option for \"foo\": DateTimeImmutable"
)]
fn testForConfigOption(
    #[case] option: &str,
    #[case] value_given: Value,
    #[case] description: Option<&str>,
    #[case] expected_message: &str,
) {
    let ex = invalid_configuration_for_option(option, &value_given, description);
    assert_eq!(ex.message(), expected_message);
}
