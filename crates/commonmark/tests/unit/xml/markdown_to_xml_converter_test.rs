//! Upstream: league/commonmark tests/unit/Xml/MarkdownToXmlConverterTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::xml::MarkdownToXmlConverter;

use crate::support::json_array;

fn converter(config: &PhpArray) -> MarkdownToXmlConverter {
    let environment = Environment::new(config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    MarkdownToXmlConverter::new(environment)
}

#[test]
fn testConvert() {
    let converter = converter(&PhpArray::new());

    let actual = converter.convert("# Hello World").unwrap();

    let expected = r#"<?xml version="1.0" encoding="UTF-8"?>
<document xmlns="http://commonmark.org/xml/1.0">
    <heading level="1">
        <text>Hello World</text>
    </heading>
</document>
"#;

    assert_eq!(actual.get_content(), expected);
}

#[test]
fn testInvokeReturnsSameOutputAsConvert() {
    let converter = converter(&PhpArray::new());

    let input_markdown = "# Hello World";

    assert_eq!(
        converter.convert(input_markdown).unwrap().to_string(),
        converter.invoke(input_markdown).unwrap().to_string()
    );
}

/// Upstream also loads the XML with `DOMDocument::loadXML()`; there is no
/// XML parser here, so the test checks that the tags stay balanced.
#[test]
fn testDeeplyNestedDocumentDoesNotExplodeOutputSize() {
    // Set an explicit limit so this test keeps its teeth if the default
    // ever drops below the depth used here
    let converter = converter(&json_array(r#"{"max_nesting_level": 100000}"#));

    let depth = 500;
    let xml = converter
        .convert(format!("{}x\n", "> ".repeat(depth)))
        .unwrap()
        .get_content()
        .to_owned();

    // Without the indentation cap this document renders as ~1,000 KiB of
    // mostly-whitespace XML
    assert!(xml.len() < 128 * 1024);

    // Capping the indentation must not drop or unbalance any tags
    assert_eq!(xml.matches("<block_quote>").count(), depth);
    assert_eq!(xml.matches("</block_quote>").count(), depth);
}

fn convert_with_max_indentation_level(markdown: &str, max_indentation_level: i64) -> String {
    let config = json_array(&format!(
        r#"{{"xml": {{"max_indentation_level": {max_indentation_level}}}}}"#
    ));
    converter(&config)
        .convert(markdown)
        .unwrap()
        .get_content()
        .to_owned()
}

#[test]
fn testMaxIndentationLevelIsConfigurable() {
    let markdown = "> > > > x\n";

    assert!(convert_with_max_indentation_level(markdown, 0).contains("\n<text>x</text>"));
    assert!(convert_with_max_indentation_level(markdown, 1).contains("\n    <text>x</text>"));
    assert!(
        convert_with_max_indentation_level(markdown, 100)
            .contains("\n                        <text>x</text>")
    );
}
