//! Upstream: league/commonmark tests/unit/GithubFlavoredMarkdownConverterTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::GithubFlavoredMarkdownConverter;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::github_flavored_markdown::GithubFlavoredMarkdownExtension;
use php2rs_league_commonmark::util::html_filter;

use crate::support::{assert_error, json_array};

#[test]
fn testEmptyConstructor() {
    let converter = GithubFlavoredMarkdownConverter::new(&PhpArray::new()).unwrap();

    let environment = converter.get_environment();

    let extensions = environment.get_extensions();
    assert_eq!(extensions.len(), 2);
    assert!(extensions[0].as_any().is::<CommonMarkCoreExtension>());
    assert!(
        extensions[1]
            .as_any()
            .is::<GithubFlavoredMarkdownExtension>()
    );
}

#[test]
fn testConfigOnlyConstructor() {
    let config = json_array(r#"{"html_input": "escape"}"#);

    let converter = GithubFlavoredMarkdownConverter::new(&config).unwrap();
    let environment = converter.get_environment();

    assert_eq!(
        environment.get_configuration().get("html_input").unwrap(),
        Value::from(html_filter::ESCAPE)
    );
}

#[test]
fn testConvertingInvalidUTF8() {
    let converter = GithubFlavoredMarkdownConverter::new(&PhpArray::new()).unwrap();
    assert_error(
        converter.convert(b"\x09\xca\xca"),
        "League\\CommonMark\\Exception\\UnexpectedEncodingException",
        "",
    );
}

/// `getEnvironment()` returns an `Environment` (the only environment
/// type in Rust).
#[test]
fn testGetEnvironmentReturnsMainEnvironmentClass() {
    let converter = GithubFlavoredMarkdownConverter::new(&PhpArray::new()).unwrap();

    assert_eq!(converter.get_environment().get_extensions().len(), 2);
}
