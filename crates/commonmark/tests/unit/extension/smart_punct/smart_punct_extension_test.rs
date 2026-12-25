//! Upstream: league/commonmark tests/unit/Extension/SmartPunct/SmartPunctExtensionTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::smart_punct::SmartPunctExtension;
use php2rs_league_commonmark::share;

use crate::support::{convert, json_array};

fn converter(config: &PhpArray) -> MarkdownConverter {
    let environment = Environment::new(config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(SmartPunctExtension))
        .unwrap();
    MarkdownConverter::new(environment)
}

#[test]
fn testDefaultConfiguration() {
    let converter = converter(&PhpArray::new());
    let actual_result = convert(&converter, "\"double\" 'single'");

    assert_eq!(actual_result, "<p>“double” ‘single’</p>\n");
}

#[test]
fn testCustomConfiguration() {
    let converter = converter(&json_array(
        r#"{"smartpunct": {
            "double_quote_opener": "«",
            "double_quote_closer": "»",
            "single_quote_opener": "‹",
            "single_quote_closer": "›"
        }}"#,
    ));
    let actual_result = convert(&converter, "\"double\" 'single'");

    assert_eq!(actual_result, "<p>«double» ‹single›</p>\n");
}
