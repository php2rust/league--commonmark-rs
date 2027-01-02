//! Upstream: league/commonmark tests/functional/Extension/DescriptionList/DescriptionListRegressionTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::default_attributes::DefaultAttributesExtension;
use php2rs_league_commonmark::extension::description_list::{
    DESCRIPTION, DESCRIPTION_LIST, DESCRIPTION_TERM, DescriptionListExtension,
};
use php2rs_league_commonmark::extension::footnote::FootnoteExtension;
use php2rs_league_commonmark::share;
use rstest::rstest;

use super::description_list_attributes_test;
use crate::support::convert;

/// A converter with the CommonMark core and description list extensions.
pub fn converter() -> MarkdownConverter {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(DescriptionListExtension))
        .unwrap();

    MarkdownConverter::new(environment)
}

/// See <https://github.com/thephpleague/commonmark/issues/692>
#[test]
fn testIssue692Regression() {
    let converter = converter();

    let input = "[Lorem ipsum dolor sit amet][foo], consectetur adipiscing elit. Cras vitae
fringilla nulla. Etiam ac lectus scelerisque justo laoreet cursus. Mauris ut
dictum urna. Integer sit amet nibh aliquam, aliquet orci ut, condimentum diam.
Vestibulum varius purus at pulvinar feugiat. Donec facilisis mauris non sapien
ullamcorper semper. Nunc quis sapien eu metus tempor elementum a at mi. Fusce
at nisi et lectus lobortis rutrum.

[foo]: https://example.com";

    let expected = "<p><a href=\"https://example.com\">Lorem ipsum dolor sit amet</a>, consectetur adipiscing elit. Cras vitae
fringilla nulla. Etiam ac lectus scelerisque justo laoreet cursus. Mauris ut
dictum urna. Integer sit amet nibh aliquam, aliquet orci ut, condimentum diam.
Vestibulum varius purus at pulvinar feugiat. Donec facilisis mauris non sapien
ullamcorper semper. Nunc quis sapien eu metus tempor elementum a at mi. Fusce
at nisi et lectus lobortis rutrum.</p>
";

    assert_eq!(convert(&converter, input), expected);
}

#[test]
fn testDescriptionWithBlankLineBetweenBlocksIsLoose() {
    let converter = converter();

    let input = "Term
:   First paragraph.

    Second paragraph.
:   Another description.";

    let expected = "<dl>
<dt>Term</dt>
<dd><p>First paragraph.</p>
<p>Second paragraph.</p></dd>
<dd>Another description.</dd>
</dl>
";

    assert_eq!(convert(&converter, input), expected);
}

#[rstest]
#[case::block_quote(
    "> Term\n> :   First paragraph.\n>\n>     Second paragraph.\n>\n>     - list item",
    "<blockquote>\n<dl>\n<dt>Term</dt>\n<dd><p>First paragraph.</p>\n<p>Second paragraph.</p>\n<ul>\n<li>list item</li>\n</ul></dd>\n</dl>\n</blockquote>\n"
)]
#[case::list_item(
    "1.  Term\n    :   First paragraph.\n\n        Second paragraph.\n    :   Another description.\n\n        Its second paragraph.",
    "<ol>\n<li>\n<dl>\n<dt>Term</dt>\n<dd><p>First paragraph.</p>\n<p>Second paragraph.</p></dd>\n<dd><p>Another description.</p>\n<p>Its second paragraph.</p></dd>\n</dl>\n</li>\n</ol>\n"
)]
#[case::list_item_blank_line_before_the_description(
    "1.  Term\n\n    :   First paragraph.\n\n        Second paragraph.",
    "<ol>\n<li>\n<dl>\n<dt>Term</dt>\n<dd><p>First paragraph.</p>\n<p>Second paragraph.</p></dd>\n</dl>\n</li>\n</ol>\n"
)]
#[case::another_description(
    "Term\n:   Nested term\n    :   First paragraph.\n\n        Second paragraph.",
    "<dl>\n<dt>Term</dt>\n<dd><dl>\n<dt>Nested term</dt>\n<dd><p>First paragraph.</p>\n<p>Second paragraph.</p></dd>\n</dl></dd>\n</dl>\n"
)]
fn testNestedDescriptionContainsIndentedBlocks(#[case] input: &str, #[case] expected: &str) {
    assert_eq!(convert(&converter(), input), expected);
}

#[rstest]
#[case::blank_line_between_list_items(
    "- U\n  : d\n\n- b\n",
    "<ul>\n<li>\n<dl>\n<dt>U</dt>\n<dd>d</dd>\n</dl>\n</li>\n<li>\n<p>b</p>\n</li>\n</ul>\n"
)]
#[case::no_blank_line_between_list_items(
    "- U\n  : d\n- b\n",
    "<ul>\n<li>\n<dl>\n<dt>U</dt>\n<dd>d</dd>\n</dl>\n</li>\n<li>b</li>\n</ul>\n"
)]
#[case::blank_line_after_the_last_list_item(
    "- b\n- U\n  : d\n\n",
    "<ul>\n<li>b</li>\n<li>\n<dl>\n<dt>U</dt>\n<dd>d</dd>\n</dl>\n</li>\n</ul>\n"
)]
#[case::blank_line_between_blocks_of_a_list_item(
    "- U\n  : d\n\n  p\n",
    "<ul>\n<li>\n<dl>\n<dt>U</dt>\n<dd>d</dd>\n</dl>\n<p>p</p>\n</li>\n</ul>\n"
)]
#[case::blank_line_between_blocks_of_a_description(
    "T\n: U\n  : d\n\n  p\n",
    "<dl>\n<dt>T</dt>\n<dd><dl>\n<dt>U</dt>\n<dd>d</dd>\n</dl>\n<p>p</p></dd>\n</dl>\n"
)]
#[case::no_blank_line_between_blocks_of_a_description(
    "T\n: U\n  : d\n  # h\n",
    "<dl>\n<dt>T</dt>\n<dd><dl>\n<dt>U</dt>\n<dd>d</dd>\n</dl>\n<h1>h</h1></dd>\n</dl>\n"
)]
#[case::list_ending_in_a_description_list(
    "T\n: - U\n    : d\n\n  p\n",
    "<dl>\n<dt>T</dt>\n<dd><ul>\n<li>\n<dl>\n<dt>U</dt>\n<dd>d</dd>\n</dl>\n</li>\n</ul>\n<p>p</p></dd>\n</dl>\n"
)]
#[case::blank_line_inside_a_description_list_in_a_list_item(
    "- a\n- U\n  : d\n\n  V\n  : e\n",
    "<ul>\n<li>a</li>\n<li>\n<dl>\n<dt>U</dt>\n<dd>d</dd>\n<dt>V</dt>\n<dd>e</dd>\n</dl>\n</li>\n</ul>\n"
)]
#[case::blank_lines_inside_and_after_a_description_list_in_a_list_item(
    "- U\n  : d\n\n  V\n  : e\n\n- b\n",
    "<ul>\n<li>\n<dl>\n<dt>U</dt>\n<dd>d</dd>\n<dt>V</dt>\n<dd>e</dd>\n</dl>\n</li>\n<li>\n<p>b</p>\n</li>\n</ul>\n"
)]
#[case::blank_line_inside_a_description_list_in_a_description(
    "T\n: p\n  # h\n  U\n  : d\n\n  V\n  : e\n",
    "<dl>\n<dt>T</dt>\n<dd>p\n<h1>h</h1>\n<dl>\n<dt>U</dt>\n<dd>d</dd>\n<dt>V</dt>\n<dd>e</dd>\n</dl></dd>\n</dl>\n"
)]
#[case::blank_line_between_descriptions_without_a_term_in_a_list_item(
    "- a\n- - U\n    : d\n  : e\n\n  : f\n",
    "<ul>\n<li>a</li>\n<li>\n<ul>\n<li>\n<dl>\n<dt>U</dt>\n<dd>d</dd>\n</dl>\n</li>\n</ul>\n<dl>\n<dd>e</dd>\n<dd><p>f</p></dd>\n</dl>\n</li>\n</ul>\n"
)]
#[case::blank_line_between_a_description_without_a_term_and_a_term_in_a_list_item(
    "- a\n- - U\n    : d\n  : e\n\n  V\n  : f\n",
    "<ul>\n<li>a</li>\n<li>\n<ul>\n<li>\n<dl>\n<dt>U</dt>\n<dd>d</dd>\n</dl>\n</li>\n</ul>\n<dl>\n<dd>e</dd>\n<dt>V</dt>\n<dd>f</dd>\n</dl>\n</li>\n</ul>\n"
)]
#[case::blank_line_between_descriptions_without_a_term_in_a_description(
    "T\n: # h\n  p\n  - U\n    : d\n  : e\n\n  : f\n",
    "<dl>\n<dt>T</dt>\n<dd><h1>h</h1>\np\n<ul>\n<li>\n<dl>\n<dt>U</dt>\n<dd>d</dd>\n</dl>\n</li>\n</ul>\n<dl>\n<dd>e</dd>\n<dd><p>f</p></dd>\n</dl></dd>\n</dl>\n"
)]
#[case::blank_line_after_a_description_without_a_term(
    "- a\n- - U\n    : d\n  : e\n\n  p\n",
    "<ul>\n<li>\n<p>a</p>\n</li>\n<li>\n<ul>\n<li>\n<dl>\n<dt>U</dt>\n<dd>d</dd>\n</dl>\n</li>\n</ul>\n<dl>\n<dd>e</dd>\n</dl>\n<p>p</p>\n</li>\n</ul>\n"
)]
#[case::blank_line_between_a_term_and_its_description_in_a_list_item(
    "- a\n- V\n\n  : e\n",
    "<ul>\n<li>\n<p>a</p>\n</li>\n<li>\n<dl>\n<dt>V</dt>\n<dd><p>e</p></dd>\n</dl>\n</li>\n</ul>\n"
)]
#[case::blank_line_between_a_term_and_its_description_in_a_description(
    "T\n: p\n  # h\n  V\n\n  : e\n",
    "<dl>\n<dt>T</dt>\n<dd><p>p</p>\n<h1>h</h1>\n<dl>\n<dt>V</dt>\n<dd><p>e</p></dd>\n</dl></dd>\n</dl>\n"
)]
fn testOnlyABlankLineOutsideANestedDescriptionListMakesItsContainerLoose(
    #[case] input: &str,
    #[case] expected: &str,
) {
    assert_eq!(convert(&converter(), input), expected);
}

#[rstest]
#[case::list(
    "Term\n:   First\n\n    - item\n:   Second",
    "<dl>\n<dt>Term</dt>\n<dd><p>First</p>\n<ul>\n<li>item</li>\n</ul></dd>\n<dd>Second</dd>\n</dl>\n"
)]
#[case::list_blank_line_before_the_first_description(
    "Term\n\n:   First\n\n    - item\n:   Second",
    "<dl>\n<dt>Term</dt>\n<dd><p>First</p>\n<ul>\n<li>item</li>\n</ul></dd>\n<dd>Second</dd>\n</dl>\n"
)]
#[case::block_quote(
    "Term\n:   First\n\n    > quote\n:   Second",
    "<dl>\n<dt>Term</dt>\n<dd><p>First</p>\n<blockquote>\n<p>quote</p>\n</blockquote></dd>\n<dd>Second</dd>\n</dl>\n"
)]
#[case::heading(
    "Term\n:   # Heading\n:   Second",
    "<dl>\n<dt>Term</dt>\n<dd><h1>Heading</h1></dd>\n<dd>Second</dd>\n</dl>\n"
)]
#[case::fenced_code(
    "Term\n:   ```\n    code\n    ```\n:   Second",
    "<dl>\n<dt>Term</dt>\n<dd><pre><code>code\n</code></pre></dd>\n<dd>Second</dd>\n</dl>\n"
)]
#[case::fenced_code_then_a_blank_line(
    "Term\n:   ```\n    code\n    ```\n\n:   Second",
    "<dl>\n<dt>Term</dt>\n<dd><pre><code>code\n</code></pre></dd>\n<dd><p>Second</p></dd>\n</dl>\n"
)]
#[case::nothing(
    "Term\n: \n:   Second",
    "<dl>\n<dt>Term</dt>\n<dd></dd>\n<dd>Second</dd>\n</dl>\n"
)]
#[case::nested_description_list(
    "Term\n:   Nested\n    :   - item\n    :   Second nested\n:   Second",
    "<dl>\n<dt>Term</dt>\n<dd><dl>\n<dt>Nested</dt>\n<dd><ul>\n<li>item</li>\n</ul></dd>\n<dd>Second nested</dd>\n</dl></dd>\n<dd>Second</dd>\n</dl>\n"
)]
fn testAdditionalDescriptionAfterOtherBlocks(#[case] input: &str, #[case] expected: &str) {
    assert_eq!(convert(&converter(), input), expected);
}

#[rstest]
#[case::one_paragraph(
    "Term\n:   > quote\n",
    "<dl>\n<dt>Term</dt>\n<dd><blockquote>\n<p>quote</p>\n</blockquote></dd>\n</dl>\n"
)]
#[case::two_paragraphs(
    "Term\n:   > one\n    >\n    > two\n",
    "<dl>\n<dt>Term</dt>\n<dd><blockquote>\n<p>one</p>\n<p>two</p>\n</blockquote></dd>\n</dl>\n"
)]
#[case::after_the_text_of_the_description(
    "Term\n:   text\n    > quote\n",
    "<dl>\n<dt>Term</dt>\n<dd>text\n<blockquote>\n<p>quote</p>\n</blockquote></dd>\n</dl>\n"
)]
#[case::description_inside_a_tight_list(
    "- Term\n  :   > quote\n",
    "<ul>\n<li>\n<dl>\n<dt>Term</dt>\n<dd><blockquote>\n<p>quote</p>\n</blockquote></dd>\n</dl>\n</li>\n</ul>\n"
)]
fn testBlockQuoteInTightDescriptionKeepsItsParagraphs(#[case] input: &str, #[case] expected: &str) {
    assert_eq!(convert(&converter(), input), expected);
}

#[rstest]
#[case::tight(
    "{.x}\nTerm {.y}\n: desc {.z}\n",
    "<dl class=\"x\">\n<dt class=\"y\">Term</dt>\n<dd class=\"z\">desc</dd>\n</dl>\n"
)]
#[case::loose(
    "{.x}\nTerm {.y}\n\n: desc {.z}\n",
    "<dl class=\"x\">\n<dt class=\"y\">Term</dt>\n<dd><p class=\"z\">desc</p></dd>\n</dl>\n"
)]
#[case::several_terms_and_descriptions(
    "A {.a}\nB {.b}\n: one {.c}\n: two {.d}\n",
    "<dl>\n<dt class=\"a\">A</dt>\n<dt class=\"b\">B</dt>\n<dd class=\"c\">one</dd>\n<dd class=\"d\">two</dd>\n</dl>\n"
)]
#[case::heading_in_a_tight_description(
    "Term\n: # Heading {.h}\n",
    "<dl>\n<dt>Term</dt>\n<dd><h1 class=\"h\">Heading</h1></dd>\n</dl>\n"
)]
#[case::block_quote_in_a_tight_description(
    "Term\n: > quote {.q}\n",
    "<dl>\n<dt>Term</dt>\n<dd><blockquote>\n<p class=\"q\">quote</p>\n</blockquote></dd>\n</dl>\n"
)]
fn testAttributesAreRendered(#[case] input: &str, #[case] expected: &str) {
    let converter = description_list_attributes_test::converter("{}");

    assert_eq!(convert(&converter, input), expected);
}

#[rstest]
#[case::list(
    "Term\n:\t- a\n\t- b\n",
    "<dl>\n<dt>Term</dt>\n<dd><ul>\n<li>a</li>\n<li>b</li>\n</ul></dd>\n</dl>\n"
)]
#[case::indented_code(
    "Term\n:\ta\n\n\t\tcode\n",
    "<dl>\n<dt>Term</dt>\n<dd><p>a</p>\n<pre><code>code\n</code></pre></dd>\n</dl>\n"
)]
#[case::fenced_code(
    "Term\n:\t```\n\tcode\n\t```\n",
    "<dl>\n<dt>Term</dt>\n<dd><pre><code>code\n</code></pre></dd>\n</dl>\n"
)]
fn testTabAfterColonIsTheSameAsSpaces(#[case] input: &str, #[case] expected: &str) {
    let converter = converter();

    assert_eq!(convert(&converter, input), expected);
    assert_eq!(
        convert(
            &converter,
            &input.replace(":\t", ":   ").replace('\t', "    ")
        ),
        expected
    );
}

#[test]
fn testDefaultAttributesAreRendered() {
    let class = |name: &str| {
        let mut attributes = PhpArray::new();
        attributes.insert("class", Value::from(name));
        Value::Array(attributes)
    };
    let mut default_attributes = PhpArray::new();
    default_attributes.insert(DESCRIPTION_LIST, class("list"));
    default_attributes.insert(DESCRIPTION_TERM, class("term"));
    default_attributes.insert(DESCRIPTION, class("description"));
    let mut config = PhpArray::new();
    config.insert("default_attributes", Value::Array(default_attributes));

    let environment = Environment::new(&config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(DescriptionListExtension))
        .unwrap();
    environment
        .add_extension(share(DefaultAttributesExtension))
        .unwrap();

    assert_eq!(
        convert(&MarkdownConverter::new(environment), "Term\n: desc\n"),
        "<dl class=\"list\">\n<dt class=\"term\">Term</dt>\n<dd class=\"description\">desc</dd>\n</dl>\n"
    );
}

#[test]
fn testBlankLineAfterFootnoteMakesNextDescriptionLoose() {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(DescriptionListExtension))
        .unwrap();
    environment.add_extension(share(FootnoteExtension)).unwrap();

    let html = convert(
        &MarkdownConverter::new(environment),
        "x[^1]\n\nT\n: a\n\n  [^1]: n\n\n: c\n",
    );

    assert!(
        html.contains("<dd><p>a</p></dd>\n<dd><p>c</p></dd>"),
        "{html}"
    );
}
