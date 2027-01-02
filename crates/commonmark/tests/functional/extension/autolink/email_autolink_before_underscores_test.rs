//! Whether the underscores after an address close emphasis is only known once
//! the delimiters are processed.
//!
//! Upstream: league/commonmark tests/functional/Extension/Autolink/EmailAutolinkBeforeUnderscoresTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::delimiter::{Delimiter, DelimiterProcessorInterface};
use php2rs_league_commonmark::environment::{
    Aware, Environment, EnvironmentRef, ExtensionInterface,
};
use php2rs_league_commonmark::event::{EventDispatcherInterface, EventInterface};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::attributes::AttributesExtension;
use php2rs_league_commonmark::extension::autolink::{
    AutolinkExtension, EMAIL_AUTOLINK_CANDIDATE, EmailAutolinkParser,
};
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::common_mark::node::inline::{LINK as LINK_CLASS, Strong};
use php2rs_league_commonmark::extension::default_attributes::DefaultAttributesExtension;
use php2rs_league_commonmark::extension::footnote::FootnoteExtension;
use php2rs_league_commonmark::extension::heading_permalink::HeadingPermalinkExtension;
use php2rs_league_commonmark::extension::highlight::HighlightExtension;
use php2rs_league_commonmark::extension::mention::MentionExtension;
use php2rs_league_commonmark::extension::smart_punct::SmartPunctExtension;
use php2rs_league_commonmark::extension::strikethrough::StrikethroughExtension;
use php2rs_league_commonmark::extension::table::TableExtension;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParser;
use php2rs_league_commonmark::share;
use rstest::rstest;

use crate::support::{convert as converted, json_array, trim};

/// `self::LINK`.
const LINK: &str = "<a href=\"mailto:foo@example.com\">foo@example.com</a>";

/// `$environment->addExtension($extension)`.
fn add(environment: &Environment, extension: impl ExtensionInterface + 'static) {
    environment.add_extension(share(extension)).unwrap();
}

/// An environment with the CommonMark core and autolink extensions.
fn environment(config: &PhpArray) -> EnvironmentRef {
    let environment = Environment::new(config).unwrap();
    add(&environment, CommonMarkCoreExtension);
    add(&environment, AutolinkExtension);
    environment
}

/// `convert($input, $extensions, $config)`.
fn convert(input: &str, extensions: fn(&Environment), config: &str) -> String {
    let environment = environment(&json_array(config));
    extensions(&environment);

    trim(&converted(&MarkdownConverter::new(environment), input)).to_owned()
}

#[rstest]
#[case::no_emphasis(
    r#"{"commonmark": {"enable_em": false}}"#,
    "_foo@example.com_",
    "<p>_foo@example.com_</p>"
)]
#[case::no_strong_emphasis(
    r#"{"commonmark": {"enable_strong": false}}"#,
    "__foo@example.com__",
    "<p>__foo@example.com__</p>"
)]
#[case::strong_emphasis_only(
    r#"{"commonmark": {"enable_em": false}}"#,
    "__foo@example.com__",
    "<p><strong><a href=\"mailto:foo@example.com\">foo@example.com</a></strong></p>"
)]
#[case::no_underscores(
    r#"{"commonmark": {"use_underscore": false}}"#,
    "_foo@example.com_",
    "<p>_foo@example.com_</p>"
)]
fn testDisabledEmphasisDoesNotAffectAddresses(
    #[case] config: &str,
    #[case] input: &str,
    #[case] expected: &str,
) {
    assert_eq!(convert(input, |_: &Environment| {}, config), expected);
}

#[rstest]
#[case::opener_removed_by_strikethrough(|e: &Environment| add(e, StrikethroughExtension), "~~_a~~ foo@example.com_", "<p><del>_a</del> foo@example.com_</p>", "[]")]
#[case::opener_removed_by_highlight(|e: &Environment| add(e, HighlightExtension), "==_a== foo@example.com_", "<p><mark>_a</mark> foo@example.com_</p>", "[]")]
#[case::inside_strikethrough(|e: &Environment| add(e, StrikethroughExtension), "~~_foo@example.com_~~", "<p><del><em><a href=\"mailto:foo@example.com\">foo@example.com</a></em></del></p>", "[]")]
#[case::smart_quotes(|e: &Environment| add(e, SmartPunctExtension), "\"_foo@example.com_\" \"foo@example.com_\"", "<p>“<em><a href=\"mailto:foo@example.com\">foo@example.com</a></em>” “foo@example.com_”</p>", "[]")]
#[case::smart_punctuation_in_an_address(|e: &Environment| add(e, SmartPunctExtension), "a--b@example.com_", "<p>a–b@example.com_</p>", "[]")]
#[case::table_cells(|e: &Environment| add(e, TableExtension), "|_foo@example.com_|foo@example.com_|\n|-|-|", "<table>\n<thead>\n<tr>\n<th><em><a href=\"mailto:foo@example.com\">foo@example.com</a></em></th>\n<th>foo@example.com_</th>\n</tr>\n</thead>\n</table>", "[]")]
#[case::smart_punctuation_in_an_address_in_emphasis(|e: &Environment| add(e, SmartPunctExtension), "_a--b@example.com_", "<p><em>a–b@example.com</em></p>", "[]")]
#[case::www_link_in_an_address(|_: &Environment| {}, "www.example.com-a@example.com_", "<p><a href=\"http://www.example.com-a\">www.example.com-a</a>@example.com_</p>", "[]")]
#[case::address_in_a_link(|_: &Environment| {}, "[_foo@example.com_](/a) ![_foo@example.com_](/b)", "<p><a href=\"/a\"><em>foo@example.com</em></a> <img src=\"/b\" alt=\"foo@example.com\" /></p>", "[]")]
#[case::address_after_an_empty_link(|_: &Environment| {}, "[](/a) _foo@example.com_", "<p><a href=\"/a\"></a> <em><a href=\"mailto:foo@example.com\">foo@example.com</a></em></p>", "[]")]
#[case::address_after_a_link(|_: &Environment| {}, "[_a_](/a) _foo@example.com_", "<p><a href=\"/a\"><em>a</em></a> <em><a href=\"mailto:foo@example.com\">foo@example.com</a></em></p>", "[]")]
#[case::mention_in_an_address(|e: &Environment| add(e, MentionExtension), "See .@bob.com_", "<p>See .<a href=\"/bob\">@bob</a>.com_</p>", r#"{"mentions": {"x": {"prefix": "@", "pattern": "[a-z]+", "generator": "/%s"}}}"#)]
#[case::attributes_after_emphasis(|e: &Environment| add(e, AttributesExtension), "_foo@example.com_{.a}", "<p><em class=\"a\"><a href=\"mailto:foo@example.com\">foo@example.com</a></em></p>", "[]")]
#[case::attributes_for_the_paragraph(|e: &Environment| add(e, AttributesExtension), "{.a}\nfoo@example.com_", "<p class=\"a\">foo@example.com_</p>", "[]")]
#[case::heading_permalinks(|e: &Environment| add(e, HeadingPermalinkExtension), "# a foo@example.com_ b", "<h1><a id=\"content-a-fooexamplecom-b\" href=\"#content-a-fooexamplecom-b\" class=\"heading-permalink\" aria-hidden=\"true\" tabindex=\"-1\" title=\"Permalink\">¶</a>a foo@example.com_ b</h1>", "[]")]
fn testWithOtherExtensions(
    #[case] extensions: fn(&Environment),
    #[case] input: &str,
    #[case] expected: &str,
    #[case] config: &str,
) {
    assert_eq!(convert(input, extensions, config), expected);
}

#[test]
fn testListenersOfExtensionsAddedEarlierSeeTheLinks() {
    let config = format!(
        r#"{{"default_attributes": {{"{}": {{"class": "a"}}}}}}"#,
        LINK_CLASS.replace('\\', "\\\\")
    );
    let environment = Environment::new(&json_array(&config)).unwrap();
    add(&environment, CommonMarkCoreExtension);
    add(&environment, DefaultAttributesExtension);
    add(&environment, AutolinkExtension);

    let html = converted(&MarkdownConverter::new(environment), "_foo@example.com_");

    assert_eq!(
        trim(&html),
        "<p><em><a class=\"a\" href=\"mailto:foo@example.com\">foo@example.com</a></em></p>"
    );
}

#[test]
fn testInFootnotes() {
    let html = convert(
        "a[^1] b[^2]\n\n[^1]: _foo@example.com_\n\n[^2]: foo@example.com_",
        |e: &Environment| add(e, FootnoteExtension),
        "[]",
    );

    assert!(
        html.contains(&format!("<p><em>{LINK}</em>&nbsp;")),
        "{html}"
    );
    assert!(html.contains("<p>foo@example.com_&nbsp;"), "{html}");
}

/// The anonymous delimiter processor of the test.
#[derive(Debug)]
struct StrongProcessor;

impl Aware for StrongProcessor {}

impl DelimiterProcessorInterface for StrongProcessor {
    fn get_opening_character(&self) -> String {
        "_".to_owned()
    }

    fn get_closing_character(&self) -> String {
        "_".to_owned()
    }

    fn get_min_length(&self) -> i64 {
        2
    }

    fn get_delimiter_use(&self, _opener: &Delimiter, _closer: &Delimiter) -> Result<i64> {
        Ok(2)
    }

    fn process(&self, opener: &Node, closer: &Node, _delimiter_use: i64) -> Result<()> {
        let strong = Strong::node(Some("__"));
        while let Some(next) = opener.next().filter(|next| !next.ptr_eq(closer)) {
            strong.append_child(&next)?;
        }

        opener.insert_after(&strong)
    }
}

#[test]
fn testWithCustomDelimiterProcessor() {
    let environment = environment(&json_array(r#"{"commonmark": {"use_underscore": false}}"#));
    environment
        .add_delimiter_processor(share(StrongProcessor))
        .unwrap();
    let converter = MarkdownConverter::new(environment);

    assert_eq!(
        trim(&converted(&converter, "__foo@example.com__")),
        format!("<p><strong>{LINK}</strong></p>")
    );
    assert_eq!(
        trim(&converted(&converter, "__a foo@example.com_")),
        "<p>__a foo@example.com_</p>"
    );
}

#[test]
fn testParserWithoutTheListenerDoesNotLinkAddressesBeforeUnderscores() {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    add(&environment, CommonMarkCoreExtension);
    environment
        .add_inline_parser(share(EmailAutolinkParser::default()), 0)
        .unwrap();
    let converter = MarkdownConverter::new(environment);

    assert_eq!(
        trim(&converted(&converter, "foo@example.com")),
        format!("<p>{LINK}</p>")
    );
    assert_eq!(
        trim(&converted(&converter, "foo@example.com_")),
        "<p>foo@example.com_</p>"
    );
    assert_eq!(
        trim(&converted(&converter, "_foo@example.com_")),
        "<p><em>foo@example.com</em></p>"
    );
}

/// The anonymous event dispatcher of the test: calls no listener.
struct IgnoringDispatcher;

impl EventDispatcherInterface for IgnoringDispatcher {
    fn dispatch(&self, _event: &mut dyn EventInterface) -> Result<()> {
        Ok(())
    }
}

#[test]
fn testAddressesStayTextIfTheListenerIsSkipped() {
    let environment = environment(&PhpArray::new());
    environment.set_event_dispatcher(share(IgnoringDispatcher));

    let html = converted(
        &MarkdownConverter::new(environment),
        "foo@example.com_ _foo@example.com_",
    );

    assert_eq!(
        trim(&html),
        "<p>foo@example.com_ <em>foo@example.com</em></p>"
    );
}

#[test]
fn testNothingIsLeftBehindInTheDocument() {
    let document = MarkdownParser::new(environment(&PhpArray::new()))
        .parse(b"a foo@example.com_ b\n\n_foo@example.com_")
        .unwrap();

    let paragraph = document.first_child().unwrap();
    assert_eq!(paragraph.children().len(), 1);
    let text = paragraph.first_child().unwrap();
    assert!(text.is::<Text>());
    assert_eq!(text.literal().as_deref(), Some("a foo@example.com_ b"));

    assert!(
        !document
            .iterator(0)
            .any(|node| node.is_instance_of(EMAIL_AUTOLINK_CANDIDATE))
    );
}
