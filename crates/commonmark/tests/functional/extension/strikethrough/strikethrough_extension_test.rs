//! Upstream: league/commonmark tests/functional/Extension/Strikethrough/StrikethroughExtensionTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::{CommonMarkConverter, MarkdownConverter};
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::highlight::HighlightExtension;
use php2rs_league_commonmark::extension::strikethrough::StrikethroughExtension;
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParser;
use php2rs_league_commonmark::renderer::DocumentRendererInterface;
use php2rs_league_commonmark::renderer::html_renderer::HtmlRenderer;
use php2rs_league_commonmark::share;

use crate::support::convert;

/// `dataForIntegrationTest()`.
const DATA_FOR_INTEGRATION_TEST: &[(&str, &str)] = &[
    (
        "~~Hi~~ Hello, ~there~ world!",
        "<p><del>Hi</del> Hello, <del>there</del> world!</p>\n",
    ),
    (
        "This is a test without any strikethroughs",
        "<p>This is a test without any strikethroughs</p>\n",
    ),
    (
        "This is a test with ~valid~ strikethroughs",
        "<p>This is a test with <del>valid</del> strikethroughs</p>\n",
    ),
    (
        "This is a test `with` ~valid~ strikethroughs",
        "<p>This is a test <code>with</code> <del>valid</del> strikethroughs</p>\n",
    ),
    (
        "This is a ~~unit~~ integration test",
        "<p>This is a <del>unit</del> integration test</p>\n",
    ),
    (
        "~~Strikethrough~~ on the left",
        "<p><del>Strikethrough</del> on the left</p>\n",
    ),
    (
        "Strikethrough on the ~~right~~",
        "<p>Strikethrough on the <del>right</del></p>\n",
    ),
    (
        "~~Strikethrough everywhere~~",
        "<p><del>Strikethrough everywhere</del></p>\n",
    ),
    (
        "This ~~test has no ending match",
        "<p>This ~~test has no ending match</p>\n",
    ),
    (
        "This ~~test~~~ has mismatched tildes",
        "<p>This ~~test~~~ has mismatched tildes</p>\n",
    ),
    (
        "This ~~~test~~ also has mismatched tildes",
        "<p>This ~~~test~~ also has mismatched tildes</p>\n",
    ),
    (
        "This one has ~~~three~~~ tildes",
        "<p>This one has ~~~three~~~ tildes</p>\n",
    ),
    (
        "This ~~has a\n\nnew paragraph~~.",
        "<p>This ~~has a</p>\n<p>new paragraph~~.</p>\n",
    ),
    ("Hello ~~ ~~ world", "<p>Hello ~~ ~~ world</p>\n"),
    (
        "This **is ~~a little** test of mismatched delimiters~~",
        "<p>This <strong>is ~~a little</strong> test of mismatched delimiters~~</p>\n",
    ),
    (
        "Из: твоя ~~тест~~ ветка",
        "<p>Из: твоя <del>тест</del> ветка</p>\n",
    ),
    (
        "This one combines ~~nested ~~strikethrough~~ text~~",
        "<p>This one combines <del>nested <del>strikethrough</del> text</del></p>\n",
    ),
    (
        "Here we have **emphasized text containing a ~~strikethrough~~**",
        "<p>Here we have <strong>emphasized text containing a <del>strikethrough</del></strong></p>\n",
    ),
    (
        "Four trailing tildes ~~~~",
        "<p>Four trailing tildes ~~~~</p>\n",
    ),
    ("~~Unmatched left", "<p>~~Unmatched left</p>\n"),
    ("Unmatched right~~", "<p>Unmatched right~~</p>\n"),
    ("~~foo~bar~~", "<p><del>foo~bar</del></p>\n"),
    ("~~foo~~bar~~", "<p><del>foo</del>bar~~</p>\n"),
    ("~~foo~~~bar~~", "<p><del>foo~~~bar</del></p>\n"),
    ("~~foo~~~~bar~~", "<p><del>foo~~~~bar</del></p>\n"),
    ("~~foo~~~~~bar~~", "<p><del>foo~~~~~bar</del></p>\n"),
    ("~~foo~~~~~~bar~~", "<p><del>foo~~~~~~bar</del></p>\n"),
    ("~~foo~~~~~~~bar~~", "<p><del>foo~~~~~~~bar</del></p>\n"),
    (
        "foo**~~bar~~** baz",
        "<p>foo<strong><del>bar</del></strong> baz</p>\n",
    ),
    (
        "foo **~~bar~~**baz",
        "<p>foo <strong><del>bar</del></strong>baz</p>\n",
    ),
    ("foo*~bar~*baz", "<p>foo<em><del>bar</del></em>baz</p>\n"),
    (
        "今日**~~100円~~**80円",
        "<p>今日<strong><del>100円</del></strong>80円</p>\n",
    ),
    (
        "foo **~~bar~~** baz",
        "<p>foo <strong><del>bar</del></strong> baz</p>\n",
    ),
    (
        "foo~~**(bar)**~~baz",
        "<p>foo~~<strong>(bar)</strong>~~baz</p>\n",
    ),
    (
        "**Note:**~~foo~~bar",
        "<p><strong>Note:</strong><del>foo</del>bar</p>\n",
    ),
    ("~~**foo**~~", "<p><del><strong>foo</strong></del></p>\n"),
    // Tildes which aren't strikethrough are ignored next to asterisks too, as
    // on GitHub
    ("3*~5* hotels", "<p>3<em>~5</em> hotels</p>\n"),
    ("*a**~b", "<p>*a**~b</p>\n"),
    ("a**~~a**~~", "<p>a<strong>~~a</strong>~~</p>\n"),
    ("*a**~", "<p><em>a</em>*~</p>\n"),
    ("~**a*", "<p>~*<em>a</em></p>\n"),
    (
        "> inside a ~~blockquote~~",
        "<blockquote>\n<p>inside a <del>blockquote</del></p>\n</blockquote>\n",
    ),
];

#[test]
fn testStrikethrough() {
    for (string, expected) in DATA_FOR_INTEGRATION_TEST {
        let environment = Environment::new(&PhpArray::new()).unwrap();
        environment
            .add_extension(share(CommonMarkCoreExtension))
            .unwrap();
        environment
            .add_extension(share(StrikethroughExtension))
            .unwrap();

        let mut parser = MarkdownParser::new(environment.clone());
        let renderer = HtmlRenderer::new(environment);

        let document = parser.parse(string.as_bytes()).unwrap();

        let html = renderer.render_document(&document).unwrap().to_string();

        assert_eq!(&html, expected, "{string}");
    }
}

#[test]
fn testTildesNextToEmphasisWithoutTheExtension() {
    let converter = CommonMarkConverter::new(&PhpArray::new()).unwrap();

    assert_eq!(
        "<p>foo**~~bar~~**baz</p>\n",
        converter.convert("foo**~~bar~~**baz").unwrap().to_string()
    );
}

#[test]
fn testHighlightAroundStrikethrough() {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(HighlightExtension))
        .unwrap();
    environment
        .add_extension(share(StrikethroughExtension))
        .unwrap();

    assert_eq!(
        "<p>foo<mark><del>bar</del></mark>baz</p>\n",
        convert(&MarkdownConverter::new(environment), "foo==~~bar~~==baz")
    );
}
