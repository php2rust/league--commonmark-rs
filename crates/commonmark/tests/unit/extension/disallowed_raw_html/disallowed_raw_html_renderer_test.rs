//! Upstream: league/commonmark tests/unit/Extension/DisallowedRawHtml/DisallowedRawHtmlRendererTest.php

use php2rs_compatibility_tools::regex::ini_set;
use php2rs_league_commonmark::config::{ReadOnlyConfiguration, reader};
use php2rs_league_commonmark::environment::{Aware, Environment, ExtensionInterface};
use php2rs_league_commonmark::extension::disallowed_raw_html::{
    DisallowedRawHtmlExtension, DisallowedRawHtmlRenderer,
};
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::renderer::NodeRendererInterface;
use php2rs_league_commonmark::share;

use crate::support::json_array;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, StubRenderer, string,
};

/// `createConfiguration($values)`.
fn create_configuration(values: &str) -> ReadOnlyConfiguration {
    let mut config = Environment::create_default_configuration();
    DisallowedRawHtmlExtension.configure_schema(&mut config);
    config.merge(&json_array(values));

    reader(&config.into_shared())
}

/// The output of a `DisallowedRawHtmlRenderer` whose inner renderer gives
/// `input`.
fn render(input: &'static str, values: &str) -> String {
    let renderer = DisallowedRawHtmlRenderer::new(share(StubRenderer::new(Some(input))));
    renderer
        .set_configuration(&create_configuration(values))
        .unwrap();

    string(renderer.render(&Text::node(""), &FakeChildNodeRenderer::default()))
}

#[test]
fn testWithEmptyHtml() {
    assert_eq!(render("", "[]"), "");
}

/// `dataProviderForTestWithDefaultSettings()`.
const DATA_PROVIDER_FOR_TEST_WITH_DEFAULT_SETTINGS: &[(&str, &str)] = &[
    ("<title>", "&lt;title>"),
    ("</title>", "&lt;/title>"),
    ("<title x=\"sdf\">", "&lt;title x=\"sdf\">"),
    ("<title/>", "&lt;title/>"),
    ("<title />", "&lt;title />"),
    ("<textarea>", "&lt;textarea>"),
    ("<style>", "&lt;style>"),
    ("<xmp>", "&lt;xmp>"),
    ("<iframe>", "&lt;iframe>"),
    ("<noembed>", "&lt;noembed>"),
    ("<noframes>", "&lt;noframes>"),
    ("<script>", "&lt;script>"),
    ("<plaintext>", "&lt;plaintext>"),
    ("<script   >", "&lt;script   >"),
    ("<script\n>", "&lt;script\n>"),
    ("<script\t>", "&lt;script\t>"),
    ("<script\r\n>", "&lt;script\r\n>"),
    ("<iframe\nwidth=\"560\">", "&lt;iframe\nwidth=\"560\">"),
    ("<script", "&lt;script"),
    ("</script", "&lt;/script"),
    ("<div>\n<script", "<div>\n&lt;script"),
    ("<div>\nfoo <iframe", "<div>\nfoo &lt;iframe"),
    ("<scriptfoo>", "<scriptfoo>"),
    ("<strong>", "<strong>"),
];

#[test]
fn testWithDefaultSettings() {
    for (input, expected_output) in DATA_PROVIDER_FOR_TEST_WITH_DEFAULT_SETTINGS {
        assert_eq!(&render(input, "[]"), expected_output, "{input}");
    }
}

/// `dataProviderForTestWithCustomSettings()`.
const DATA_PROVIDER_FOR_TEST_WITH_CUSTOM_SETTINGS: &[(&str, &str)] = &[
    ("<strong>", "&lt;strong>"),
    ("</strong>", "&lt;/strong>"),
    ("<strong x=\"sdf\">", "&lt;strong x=\"sdf\">"),
    ("<strong/>", "&lt;strong/>"),
    ("<strong />", "&lt;strong />"),
    ("<strong   >", "&lt;strong   >"),
    ("<strong\n>", "&lt;strong\n>"),
    ("<strong\t>", "&lt;strong\t>"),
    ("<strong", "&lt;strong"),
    ("<title>", "<title>"),
    ("<textarea>", "<textarea>"),
    ("<style>", "<style>"),
    ("<xmp>", "<xmp>"),
    ("<iframe>", "<iframe>"),
    ("<noembed>", "<noembed>"),
    ("<noframes>", "<noframes>"),
    ("<script>", "<script>"),
    ("<plaintext>", "<plaintext>"),
];

#[test]
fn testWithCustomSettings() {
    for (input, expected_output) in DATA_PROVIDER_FOR_TEST_WITH_CUSTOM_SETTINGS {
        assert_eq!(
            &render(
                input,
                r#"{"disallowed_raw_html": {"disallowed_tags": ["strong"]}}"#
            ),
            expected_output,
            "{input}"
        );
    }
}

#[test]
fn testRegexErrorIsNotTreatedAsNoMatch() {
    // The settings are the thread's, and each test has its own thread. A tag list no other test uses, so the
    // regex is compiled fresh under them
    ini_set("pcre.jit", "0").unwrap();
    ini_set("pcre.backtrack_limit", "1").unwrap();

    let output = render(
        "<script>alert(1)</script>",
        r#"{"disallowed_raw_html": {"disallowed_tags": ["script", "regex-error-test"]}}"#,
    );

    assert_eq!(output, "&lt;script&gt;alert(1)&lt;/script&gt;");
}
