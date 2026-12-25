//! Upstream: league/commonmark tests/functional/Extension/Highlight/HighlightExtensionTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::highlight::HighlightExtension;
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParser;
use php2rs_league_commonmark::renderer::DocumentRendererInterface;
use php2rs_league_commonmark::renderer::html_renderer::HtmlRenderer;
use php2rs_league_commonmark::share;

/// `dataForIntegrationTest()`.
const DATA_FOR_INTEGRATION_TEST: &[(&str, &str)] = &[
    ("Hello, ==world!==", "<p>Hello, <mark>world!</mark></p>\n"),
    (
        "This is a test without any marks",
        "<p>This is a test without any marks</p>\n",
    ),
    (
        "This is a test with ==valid== marks",
        "<p>This is a test with <mark>valid</mark> marks</p>\n",
    ),
    (
        "This is a test `with` ==valid== marks",
        "<p>This is a test <code>with</code> <mark>valid</mark> marks</p>\n",
    ),
    (
        "This is a ==unit== integration test",
        "<p>This is a <mark>unit</mark> integration test</p>\n",
    ),
    (
        "==Mark== on the left",
        "<p><mark>Mark</mark> on the left</p>\n",
    ),
    (
        "Mark on the ==right==",
        "<p>Mark on the <mark>right</mark></p>\n",
    ),
    (
        "==Mark everywhere==",
        "<p><mark>Mark everywhere</mark></p>\n",
    ),
    (
        "This ==test has no ending match",
        "<p>This ==test has no ending match</p>\n",
    ),
    (
        "This ==test=== has mismatched equal signs",
        "<p>This ==test=== has mismatched equal signs</p>\n",
    ),
    (
        "This ===test== also has mismatched equal signs",
        "<p>This ===test== also has mismatched equal signs</p>\n",
    ),
    (
        "This one has ===three=== equal signs",
        "<p>This one has ===three=== equal signs</p>\n",
    ),
    (
        "This ==has a\n\nnew paragraph==.",
        "<p>This ==has a</p>\n<p>new paragraph==.</p>\n",
    ),
    ("Hello == == world", "<p>Hello == == world</p>\n"),
    (
        "This **is ==a little** test of mismatched delimiters==",
        "<p>This <strong>is ==a little</strong> test of mismatched delimiters==</p>\n",
    ),
    (
        "Из: твоя ==тест== ветка",
        "<p>Из: твоя <mark>тест</mark> ветка</p>\n",
    ),
    (
        "This one combines ==nested ==mark== text==",
        "<p>This one combines <mark>nested <mark>mark</mark> text</mark></p>\n",
    ),
    (
        "Here we have **emphasized text containing a ==mark==**",
        "<p>Here we have <strong>emphasized text containing a <mark>mark</mark></strong></p>\n",
    ),
    (
        "Four trailing equal signs ====",
        "<p>Four trailing equal signs ====</p>\n",
    ),
    ("==Unmatched left", "<p>==Unmatched left</p>\n"),
    ("Unmatched right==", "<p>Unmatched right==</p>\n"),
    ("==foo=bar==", "<p><mark>foo=bar</mark></p>\n"),
    ("==foo==bar==", "<p><mark>foo</mark>bar==</p>\n"),
    ("==foo===bar==", "<p><mark>foo===bar</mark></p>\n"),
    ("==foo====bar==", "<p><mark>foo====bar</mark></p>\n"),
    ("==foo=====bar==", "<p><mark>foo=====bar</mark></p>\n"),
    ("==foo======bar==", "<p><mark>foo======bar</mark></p>\n"),
    ("==foo=======bar==", "<p><mark>foo=======bar</mark></p>\n"),
    (
        "> inside a ==blockquote==",
        "<blockquote>\n<p>inside a <mark>blockquote</mark></p>\n</blockquote>\n",
    ),
];

#[test]
fn testMark() {
    for (string, expected) in DATA_FOR_INTEGRATION_TEST {
        let environment = Environment::new(&PhpArray::new()).unwrap();
        environment
            .add_extension(share(CommonMarkCoreExtension))
            .unwrap();
        environment
            .add_extension(share(HighlightExtension))
            .unwrap();

        let mut parser = MarkdownParser::new(environment.clone());
        let renderer = HtmlRenderer::new(environment);

        let document = parser.parse(string.as_bytes()).unwrap();

        let html = renderer.render_document(&document).unwrap().to_string();

        assert_eq!(&html, expected, "{string}");
    }
}
