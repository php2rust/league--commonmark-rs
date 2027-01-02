//! Upstream: league/commonmark tests/unit/Xml/MarkdownToXmlConverterTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::xml::MarkdownToXmlConverter;
use rstest::rstest;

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

/// Upstream also loads the XML with `DOMDocument::loadXML()`; there is no
/// XML parser here, so the test checks that no such character is left.
#[rstest]
#[case::u_0001("a\u{1}b", "<text>a\u{fffd}b</text>")]
#[case::u_0002("a\u{2}b", "<text>a\u{fffd}b</text>")]
#[case::u_0003("a\u{3}b", "<text>a\u{fffd}b</text>")]
#[case::u_0004("a\u{4}b", "<text>a\u{fffd}b</text>")]
#[case::u_0005("a\u{5}b", "<text>a\u{fffd}b</text>")]
#[case::u_0006("a\u{6}b", "<text>a\u{fffd}b</text>")]
#[case::u_0007("a\u{7}b", "<text>a\u{fffd}b</text>")]
#[case::u_0008("a\u{8}b", "<text>a\u{fffd}b</text>")]
#[case::u_000b("a\u{b}b", "<text>a\u{fffd}b</text>")]
#[case::u_000c("a\u{c}b", "<text>a\u{fffd}b</text>")]
#[case::u_000e("a\u{e}b", "<text>a\u{fffd}b</text>")]
#[case::u_000f("a\u{f}b", "<text>a\u{fffd}b</text>")]
#[case::u_0010("a\u{10}b", "<text>a\u{fffd}b</text>")]
#[case::u_0011("a\u{11}b", "<text>a\u{fffd}b</text>")]
#[case::u_0012("a\u{12}b", "<text>a\u{fffd}b</text>")]
#[case::u_0013("a\u{13}b", "<text>a\u{fffd}b</text>")]
#[case::u_0014("a\u{14}b", "<text>a\u{fffd}b</text>")]
#[case::u_0015("a\u{15}b", "<text>a\u{fffd}b</text>")]
#[case::u_0016("a\u{16}b", "<text>a\u{fffd}b</text>")]
#[case::u_0017("a\u{17}b", "<text>a\u{fffd}b</text>")]
#[case::u_0018("a\u{18}b", "<text>a\u{fffd}b</text>")]
#[case::u_0019("a\u{19}b", "<text>a\u{fffd}b</text>")]
#[case::u_001a("a\u{1a}b", "<text>a\u{fffd}b</text>")]
#[case::u_001b("a\u{1b}b", "<text>a\u{fffd}b</text>")]
#[case::u_001c("a\u{1c}b", "<text>a\u{fffd}b</text>")]
#[case::u_001d("a\u{1d}b", "<text>a\u{fffd}b</text>")]
#[case::u_001e("a\u{1e}b", "<text>a\u{fffd}b</text>")]
#[case::u_001f("a\u{1f}b", "<text>a\u{fffd}b</text>")]
#[case::u_fffe("a\u{fffe}b", "<text>a\u{fffd}b</text>")]
#[case::u_ffff("a\u{ffff}b", "<text>a\u{fffd}b</text>")]
#[case::numeric_character_reference("a&#x1B;b", "<text>a\u{fffd}b</text>")]
#[case::several_in_a_row("a\u{1}\u{2}\u{ffff}b", "<text>a\u{fffd}\u{fffd}\u{fffd}b</text>")]
#[case::code_block_and_its_info_string(
    "```a\u{1}\nb\u{2}\n```",
    "<code_block info=\"a\u{fffd}\">b\u{fffd}\n</code_block>"
)]
#[case::link_title("[a](/url \"b\u{1}\")", "title=\"b\u{fffd}\"")]
#[case::allowed_characters(
    "a\tb\u{7f}\u{85}\u{e000}\u{fffd}😀\u{1fffe}",
    "<text>a\tb\u{7f}\u{85}\u{e000}\u{fffd}😀\u{1fffe}</text>"
)]
fn testCharactersNotAllowedInXmlAreReplaced(#[case] markdown: &str, #[case] expected: &str) {
    let xml = converter(&PhpArray::new())
        .convert(markdown)
        .unwrap()
        .get_content()
        .to_owned();

    assert!(xml.contains(expected), "{xml:?}");
    assert!(
        !xml.contains(|c| matches!(c, '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}')),
        "{xml:?}"
    );
}
