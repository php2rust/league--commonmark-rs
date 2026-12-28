//! Upstream: league/commonmark tests/functional/Extension/ExternalLink/ExternalLinkExtensionTest.php

use php2rs_league_commonmark::environment::{Environment, EnvironmentRef};
use php2rs_league_commonmark::extension::autolink::AutolinkExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::external_link::ExternalLinkExtension;
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParser;
use php2rs_league_commonmark::renderer::DocumentRendererInterface;
use php2rs_league_commonmark::renderer::html_renderer::HtmlRenderer;
use php2rs_league_commonmark::share;

use crate::support::{common_mark_converter, convert, json_array};

/// `provideEnvironmentForTestingExtensionWithAutolinks()`.
fn provide_environment_for_testing_extension_with_autolinks() -> Vec<(&'static str, EnvironmentRef)>
{
    let config = r#"{"external_link": {"html_class": "external-link"}}"#;

    let environment1 = Environment::new(&json_array(config)).unwrap();
    environment1
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment1
        .add_extension(share(ExternalLinkExtension))
        .unwrap();
    environment1
        .add_extension(share(AutolinkExtension))
        .unwrap();

    let environment2 = Environment::new(&json_array(config)).unwrap();
    environment2
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment2
        .add_extension(share(AutolinkExtension))
        .unwrap();
    environment2
        .add_extension(share(ExternalLinkExtension))
        .unwrap();

    vec![
        ("Register ExternalLink extension first", environment1),
        ("Register Autolink extension first", environment2),
    ]
}

#[test]
fn testExtensionWithAutolinks() {
    for (name, environment) in provide_environment_for_testing_extension_with_autolinks() {
        let markdown = "Email me at colinodell@gmail.com or read the docs at https://commonmark.thephpleague.com";
        let expected_html = "<p>Email me at <a href=\"mailto:colinodell@gmail.com\">colinodell@gmail.com</a> or read the docs at <a rel=\"noopener noreferrer\" class=\"external-link\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>";

        let mut parser = MarkdownParser::new(environment.clone());
        let renderer = HtmlRenderer::new(environment);

        let document = parser.parse(markdown.as_bytes()).unwrap();
        let html = renderer.render_document(&document).unwrap().to_string();
        assert_eq!(html.trim_end(), expected_html, "{name}");
    }
}

#[test]
fn testExtensionWithRelAttrsDisabled() {
    let config = r#"{
        "external_link": {
            "internal_hosts": ["my-internal-domain.com"],
            "open_in_new_window": true,
            "nofollow": "",
            "noopener": "",
            "noreferrer": ""
        }
    }"#;

    let converter = common_mark_converter(config);
    converter
        .get_environment()
        .add_extension(share(ExternalLinkExtension))
        .unwrap();

    let input = "This is an external link [Google](https://google.com/).";
    let expected_html = "<p>This is an external link <a target=\"_blank\" href=\"https://google.com/\">Google</a>.</p>";

    assert_eq!(convert(&converter, input).trim_end(), expected_html);
}
