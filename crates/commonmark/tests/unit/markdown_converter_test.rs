//! Upstream: league/commonmark tests/unit/MarkdownConverterTest.php

use commonmark::converter::MarkdownConverter;
use commonmark::environment::{Environment, EnvironmentRef};
use commonmark::extension::common_mark::CommonMarkCoreExtension;
use commonmark::share;
use php_value::PhpArray;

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
