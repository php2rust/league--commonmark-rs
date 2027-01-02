//! Upstream: league/commonmark tests/functional/Extension/HeadingPermalink/HeadingPermalinkExtensionTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::{Environment, EnvironmentRef};
use php2rs_league_commonmark::extension::attributes::AttributesExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::heading_permalink::{
    DEFAULT_SYMBOL, HeadingPermalinkExtension,
};
use php2rs_league_commonmark::normalizer::{NormalizerObject, TextNormalizerInterface};
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParser;
use php2rs_league_commonmark::renderer::DocumentRendererInterface;
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::util::preg;
use php2rs_league_commonmark::xml::XmlRenderer;
use rstest::rstest;

use crate::support::{convert, json_array, trim};

/// `new Environment($config)` with the CommonMark core and heading
/// permalink extensions.
fn environment(config: &str) -> EnvironmentRef {
    let environment = Environment::new(&json_array(config)).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(HeadingPermalinkExtension))
        .unwrap();
    environment
}

/// `trim((string) $converter->convert($input))` with a new converter.
fn converted(config: &str, input: &str) -> String {
    let converter = MarkdownConverter::new(environment(config));
    trim(&convert(&converter, input)).to_owned()
}

fn anchor(id: &str, symbol: &str) -> String {
    format!(
        "<a id=\"{id}\" href=\"#{id}\" class=\"heading-permalink\" aria-hidden=\"true\" tabindex=\"-1\" title=\"Permalink\">{symbol}</a>"
    )
}

#[test]
fn testHeadingPermalinksWithDefaultOptions() {
    // dataProviderForTestHeadingPermalinksWithDefaultOptions()
    let a = anchor("content-hello-world", DEFAULT_SYMBOL);
    let cases = [
        ("# Hello World!", format!("<h1>{a}Hello World!</h1>")),
        (
            "# Hello *World*",
            format!("<h1>{a}Hello <em>World</em></h1>"),
        ),
        (
            "# Hello `World`",
            format!("<h1>{a}Hello <code>World</code></h1>"),
        ),
        (
            "Test\n----",
            format!("<h2>{}Test</h2>", anchor("content-test", DEFAULT_SYMBOL)),
        ),
        // Lines are joined without a dash, as on GitHub
        (
            "Hello\nWorld!\n----",
            format!(
                "<h2>{}Hello\nWorld!</h2>",
                anchor("content-helloworld", DEFAULT_SYMBOL)
            ),
        ),
        (
            "# Hello World!\n\n# Hello World!",
            format!(
                "<h1>{a}Hello World!</h1>\n<h1>{}Hello World!</h1>",
                anchor("content-hello-world-1", DEFAULT_SYMBOL)
            ),
        ),
    ];
    for (input, expected) in cases {
        assert_eq!(converted("[]", input), expected, "{input}");
    }
}

#[test]
fn testHeadingPermalinksWithReservedSlugs() {
    let config = r#"{
        "heading_permalink": {"symbol": "", "id_prefix": "", "fragment_prefix": ""},
        "slug_normalizer": {"reserved": ["comments", "site-logo"]}
    }"#;

    let input = "## Comments\n\n## Site Logo\n\n## Comments\n\n## Something Else";

    let expected = [
        format!("<h2>{}Comments</h2>", anchor("comments-1", "")),
        format!("<h2>{}Site Logo</h2>", anchor("site-logo-1", "")),
        format!("<h2>{}Comments</h2>", anchor("comments-2", "")),
        format!("<h2>{}Something Else</h2>", anchor("something-else", "")),
    ]
    .join("\n");

    assert_eq!(converted(config, input), expected);
}

#[test]
fn testHeadingPermalinksWithReservedSlugsAndDefaultIdPrefix() {
    let config = r#"{"slug_normalizer": {"reserved": ["comments"]}}"#;

    // Reserved slugs are matched before the 'content' id_prefix is applied,
    // so the suffix appears even though the prefixed ID never collided with
    // 'comments' itself.
    let expected = format!(
        "<h2>{}Comments</h2>",
        anchor("content-comments-1", DEFAULT_SYMBOL)
    );

    assert_eq!(converted(config, "## Comments"), expected);
}

#[test]
fn testHeadingPermalinksWithCustomOptions() {
    let config = r#"{
        "heading_permalink": {
            "html_class": "custom-class",
            "id_prefix": "custom-id-prefix",
            "fragment_prefix": "custom-fragment-prefix",
            "symbol": "¶ 🦄️ <3 You",
            "insert": "after",
            "title": "Link",
            "aria_hidden": false
        }
    }"#;

    // dataProviderForTestHeadingPermalinksWithCustomOptions()
    let cases = [
        (
            "# Hello World!",
            "<h1>Hello World!<a id=\"custom-id-prefix-hello-world\" href=\"#custom-fragment-prefix-hello-world\" class=\"custom-class\" title=\"Link\">¶ 🦄️ &lt;3 You</a></h1>",
        ),
        (
            "# Hello *World*",
            "<h1>Hello <em>World</em><a id=\"custom-id-prefix-hello-world\" href=\"#custom-fragment-prefix-hello-world\" class=\"custom-class\" title=\"Link\">¶ 🦄️ &lt;3 You</a></h1>",
        ),
        (
            "Test\n----",
            "<h2>Test<a id=\"custom-id-prefix-test\" href=\"#custom-fragment-prefix-test\" class=\"custom-class\" title=\"Link\">¶ 🦄️ &lt;3 You</a></h2>",
        ),
    ];
    for (input, expected) in cases {
        assert_eq!(converted(config, input), expected, "{input}");
    }
}

#[test]
fn testHeadingPermalinksWithEmptyPrefixes() {
    let config = r#"{"heading_permalink": {"id_prefix": "", "fragment_prefix": ""}}"#;

    let expected = format!(
        "<h1>{}Hello World!</h1>",
        anchor("hello-world", DEFAULT_SYMBOL)
    );

    assert_eq!(converted(config, "# Hello World!"), expected);
}

#[test]
fn testAriaHiddenPermalinksAreNotFocusable() {
    // dataProviderForTestAriaHiddenPermalinksAreNotFocusable()
    let cases = [
        // hidden from the accessibility tree, so also removed from the tab
        // order
        (true, "aria-hidden=\"true\" tabindex=\"-1\" "),
        // exposed to the accessibility tree, so left focusable
        (false, ""),
    ];
    for (aria_hidden, expected_attributes) in cases {
        let config = format!(
            r#"{{"heading_permalink": {{"aria_hidden": {aria_hidden}, "id_prefix": "", "fragment_prefix": ""}}}}"#
        );

        let expected = format!(
            "<h1><a id=\"hello-world\" href=\"#hello-world\" class=\"heading-permalink\" {expected_attributes}title=\"Permalink\">{DEFAULT_SYMBOL}</a>Hello World!</h1>"
        );

        assert_eq!(converted(&config, "# Hello World!"), expected);
    }
}

#[test]
fn testHeadingPermalinksWithEmptySymbol() {
    let config = r#"{"heading_permalink": {"symbol": "", "id_prefix": "", "fragment_prefix": ""}}"#;

    let expected = "<h1><a id=\"hello-world\" href=\"#hello-world\" class=\"heading-permalink\" aria-hidden=\"true\" tabindex=\"-1\" title=\"Permalink\"></a>Hello World!</h1>";

    assert_eq!(converted(config, "# Hello World!"), expected);
}

#[test]
fn testHeadingPermalinksWithInvalidInsertConfigurationValue() {
    let converter = MarkdownConverter::new(environment(
        r#"{"heading_permalink": {"insert": "invalid value here"}}"#,
    ));
    // expectException(InvalidConfigurationException::class) also accepts
    // its subclass ValidationException.
    let error = converter.convert("# This will fail").unwrap_err();
    assert!(
        error.is_instance_of("League\\Config\\Exception\\InvalidConfigurationException"),
        "{error:?}"
    );
}

#[test]
fn testWithCustomLevels() {
    let config = r#"{"heading_permalink": {"min_heading_level": 2, "max_heading_level": 3}}"#;

    let input = "# 1\n## 2\n### 3\n#### 4";
    let expected = format!(
        "<h1>1</h1>\n<h2>{}2</h2>\n<h3>{}3</h3>\n<h4>4</h4>",
        anchor("content-2", "¶"),
        anchor("content-3", "¶")
    );

    assert_eq!(converted(config, input), expected);
}

#[test]
fn testHeadingPermalinksWithApplyIdToHeading() {
    let config = r#"{"heading_permalink": {"apply_id_to_heading": true}}"#;

    let expected = format!(
        "<h1 id=\"content-hello-world\"><a href=\"#content-hello-world\" class=\"heading-permalink\" aria-hidden=\"true\" tabindex=\"-1\" title=\"Permalink\">{DEFAULT_SYMBOL}</a>Hello World!</h1>"
    );

    assert_eq!(converted(config, "# Hello World!"), expected);
}

#[test]
fn testHeadingPermalinksWithApplyIdToHeadingAndClass() {
    let config = r#"{"heading_permalink": {"apply_id_to_heading": true, "heading_class": "heading-anchor"}}"#;

    let expected = format!(
        "<h1 id=\"content-hello-world\" class=\"heading-anchor\"><a href=\"#content-hello-world\" class=\"heading-permalink\" aria-hidden=\"true\" tabindex=\"-1\" title=\"Permalink\">{DEFAULT_SYMBOL}</a>Hello World!</h1>"
    );

    assert_eq!(converted(config, "# Hello World!"), expected);
}

#[test]
fn testHeadingPermalinksWithApplyIdToHeadingWithoutLink() {
    let config = r#"{"heading_permalink": {"insert": "none", "apply_id_to_heading": true, "heading_class": "heading-anchor"}}"#;

    let expected = "<h1 id=\"content-hello-world\" class=\"heading-anchor\">Hello World!</h1>";

    assert_eq!(converted(config, "# Hello World!"), expected);
}

#[test]
fn testXml() {
    let md = "# Hello *World*";

    let expected_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<document xmlns="http://commonmark.org/xml/1.0">
    <heading level="1">
        <heading_permalink slug="hello-world" />
        <text>Hello </text>
        <emph>
            <text>World</text>
        </emph>
    </heading>
</document>"#;

    let environment =
        environment(r#"{"heading_permalink": {"id_prefix": "", "fragment_prefix": ""}}"#);

    let document = MarkdownParser::new(environment.clone())
        .parse(md.as_bytes())
        .unwrap();

    let xml = XmlRenderer::new(environment)
        .render_document(&document)
        .unwrap()
        .get_content()
        .trim_end()
        .to_owned();
    assert_eq!(xml, expected_xml);
}

#[rstest]
#[case(
    "",
    "## Test {#custom-id}",
    "<h2 id=\"custom-id\"><a href=\"#custom-id\" class=\"heading-permalink\" aria-hidden=\"true\" tabindex=\"-1\" title=\"Permalink\">¶</a>Test</h2>"
)]
#[case(
    "custom-prefix",
    "## Test {#custom-id}",
    "<h2 id=\"custom-prefix-custom-id\"><a href=\"#custom-prefix-custom-id\" class=\"heading-permalink\" aria-hidden=\"true\" tabindex=\"-1\" title=\"Permalink\">¶</a>Test</h2>"
)]
#[case(
    "",
    "## Test {id=true}",
    "<h2 id=\"true\"><a href=\"#true\" class=\"heading-permalink\" aria-hidden=\"true\" tabindex=\"-1\" title=\"Permalink\">¶</a>Test</h2>"
)]
#[case(
    "",
    "## Test {id=\"\"}",
    "<h2 id=\"test\"><a href=\"#test\" class=\"heading-permalink\" aria-hidden=\"true\" tabindex=\"-1\" title=\"Permalink\">¶</a>Test</h2>"
)]
fn testHeadingPermalinksWithAttributesExtension(
    #[case] prefix: &str,
    #[case] input: &str,
    #[case] expected: &str,
) {
    let config = format!(
        r#"{{"heading_permalink": {{"id_prefix": "{prefix}", "fragment_prefix": "{prefix}", "apply_id_to_heading": true}}, "attributes": {{"allow": ["id"]}}}}"#
    );
    let environment = Environment::new(&json_array(&config)).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(AttributesExtension))
        .unwrap();
    environment
        .add_extension(share(HeadingPermalinkExtension))
        .unwrap();

    let converter = MarkdownConverter::new(environment);

    assert_eq!(trim(&convert(&converter, input)), expected);
}

/// The anonymous normalizer of the test: `section-` and the text in lower
/// case.
#[derive(Debug)]
struct SectionNormalizer;

impl TextNormalizerInterface for SectionNormalizer {
    fn normalize(&mut self, text: &str, _context: &PhpArray) -> String {
        format!("section-{}", text.to_ascii_lowercase())
    }

    fn class(&self) -> &'static str {
        "TextNormalizerInterface@anonymous"
    }
}

/// Upstream's last row, a normalizer that reads the heading before the one it
/// makes a slug for, needs the entry `node` of the context (see number 6 of
/// `docs/differences.md`).
#[rstest]
#[case::custom_id_first("# Foo {#bar}\n\n# Bar", &["bar", "bar-1"], "", true, false)]
#[case::custom_id_last("# Bar\n\n# Foo {#bar}", &["bar-1", "bar"], "", true, false)]
#[case::with_a_prefix("# Foo {#bar}\n\n# Bar", &["content-bar", "content-bar-1"], "content", true, false)]
#[case::numeric_custom_id("# Foo {#123}\n\n# 123", &["123", "123-1"], "", true, false)]
#[case::slugs_that_do_not_collide_are_unchanged("# Foo {#bar}\n\n# Bar\n\n# Bar", &["bar", "bar-2", "bar-1"], "", true, false)]
#[case::custom_id_matching_a_suffixed_slug("# Foo {#bar-1}\n\n# Bar\n\n# Bar\n\n# Bar", &["bar-1", "bar", "bar-1-1", "bar-2"], "", true, false)]
#[case::next_suffix_is_also_a_custom_id("# A {#bar}\n\n# B {#bar-1}\n\n# Bar", &["bar", "bar-1", "bar-2"], "", true, false)]
#[case::custom_id_matching_its_own_slug("# Bar {#bar}\n\n# Bar", &["bar", "bar-1"], "", true, false)]
#[case::text_of_a_heading_with_a_custom_id_still_counts("# Bar {#foo}\n\n# Bar", &["foo", "bar-1"], "", true, false)]
#[case::identical_custom_ids_are_kept("# A {#bar}\n\n# B {#bar}\n\n# Bar", &["bar", "bar", "bar-1"], "", true, false)]
#[case::unique_slugs_disabled("# Foo {#bar}\n\n# Bar\n\n# Bar", &["bar", "bar", "bar"], "", false, false)]
#[case::unique_slugs_disabled_with_a_custom_normalizer("# Foo {#section-bar}\n\n# Bar", &["section-bar", "section-bar"], "", false, true)]
fn testCustomIdsMatchingGeneratedSlugs(
    #[case] input: &str,
    #[case] expected_ids: &[&str],
    #[case] prefix: &str,
    #[case] unique: bool,
    #[case] custom_normalizer: bool,
) {
    let mut config = json_array(&format!(
        r#"{{"heading_permalink": {{"id_prefix": "{prefix}", "fragment_prefix": "{prefix}", "apply_id_to_heading": true}}}}"#
    ));
    let mut slug_normalizer = PhpArray::new();
    if !unique {
        slug_normalizer.insert("unique", Value::Bool(false));
    }
    if custom_normalizer {
        slug_normalizer.insert(
            "instance",
            Value::new_object(NormalizerObject::new(SectionNormalizer)),
        );
    }
    config.insert("slug_normalizer", Value::Array(slug_normalizer));

    let environment = Environment::new(&config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(AttributesExtension))
        .unwrap();
    environment
        .add_extension(share(HeadingPermalinkExtension))
        .unwrap();

    let html = convert(&MarkdownConverter::new(environment), input);

    let mut ids = Vec::new();
    let mut fragments = Vec::new();
    for line in html.lines() {
        if let Some(matches) =
            preg::captures(r##"/<h\d id="([^"]*)"><a href="#([^"]*)"/"##, line).unwrap()
        {
            ids.push(matches[1].clone().unwrap());
            fragments.push(matches[2].clone().unwrap());
        }
    }

    assert_eq!(ids, expected_ids);
    assert_eq!(fragments, expected_ids);
}
