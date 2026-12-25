//! Upstream: league/commonmark tests/unit/MarkdownConverterTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::{Environment, EnvironmentRef};
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::share;

/// Rust has no environment mock (`createMock(EnvironmentInterface::class)`):
/// a bare environment stands in.
#[test]
fn testConstructorAndGetEnvironment() {
    let environment = Environment::new(&PhpArray::new()).unwrap();

    let converter = MarkdownConverter::new(environment.clone());

    assert!(EnvironmentRef::ptr_eq(
        &environment,
        converter.get_environment()
    ));
}

#[test]
fn testInvokeReturnsSameOutputAsConvert() {
    let input_markdown = "**Strong**";
    let expected_html = "<p><strong>Strong</strong></p>\n";

    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    let converter = MarkdownConverter::new(environment);

    assert_eq!(
        converter.convert(input_markdown).unwrap().to_string(),
        expected_html
    );
    assert_eq!(
        converter.invoke(input_markdown).unwrap().to_string(),
        expected_html
    );
}
