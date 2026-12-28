//! Upstream: league/commonmark tests/functional/Extension/Embed/MaxEmbedsTest.php

#![expect(
    clippy::disallowed_types,
    reason = "the environment owns a clone of the fake adapter, and the test reads what it recorded"
)]

use std::sync::{Arc, Mutex};

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::embed::{
    Embed, EmbedAdapterInterface, EmbedAdapterObject, EmbedExtension,
};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::share;
use rstest::rstest;

use crate::support::{assert_error, convert, json_array};

/// `FakeAdapter` (tests/unit/Extension/Embed/FakeAdapter.php), with the URLs
/// of the embeds it updated.
#[derive(Debug, Clone, Default)]
struct FakeAdapter {
    updated: Arc<Mutex<Vec<String>>>,
}

impl EmbedAdapterInterface for FakeAdapter {
    fn update_embeds(&self, embeds: &[Node]) -> Result<()> {
        for embed in embeds {
            let mut embed = embed.downcast_mut::<Embed>().unwrap();
            let url = embed.get_url().to_owned();
            embed.set_embed_code(Some(format!(
                "<iframe class=\"embed\" src=\"{url}\"></iframe>"
            )));
            self.updated.lock().unwrap().push(url);
        }
        Ok(())
    }
}

impl FakeAdapter {
    fn updated(&self) -> Vec<String> {
        self.updated.lock().unwrap().clone()
    }
}

/// `createConverter($config, $adapter)`.
fn create_converter(config: &str, adapter: &FakeAdapter) -> MarkdownConverter {
    let mut embed = json_array(config);
    embed.insert(
        "adapter",
        Value::new_object(EmbedAdapterObject::new(adapter.clone())),
    );
    let mut config = json_array("{}");
    config.insert("embed", Value::Array(embed));
    let environment = Environment::new(&config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(EmbedExtension)).unwrap();
    MarkdownConverter::new(environment)
}

#[rstest]
#[case::default("{}", 20)]
#[case::default_with_allowed_domains(r#"{"allowed_domains": ["example.com"]}"#, 20)]
#[case::none(r#"{"max_embeds": 0}"#, 0)]
#[case::custom(r#"{"max_embeds": 30}"#, 30)]
#[case::unlimited(r#"{"max_embeds": null}"#, 500)]
fn testLimitsEmbedsPerDocument(#[case] config: &str, #[case] expected: usize) {
    let adapter = FakeAdapter::default();
    let converter = create_converter(config, &adapter);
    let markdown = "https://example.com/video\n\n".repeat(500);

    let html = convert(&converter, &markdown);

    assert_eq!(adapter.updated().len(), expected);
    assert_eq!(html.matches("<iframe").count(), expected);
    assert_eq!(
        html.matches("<a href=\"https://example.com/video\">")
            .count(),
        500 - expected
    );

    // The limit applies to each document separately
    convert(&converter, &markdown);
    assert_eq!(adapter.updated().len(), 2 * expected);
}

#[test]
fn testUsesTheRemoveFallbackBeyondTheLimit() {
    let converter = create_converter(
        r#"{"max_embeds": 1, "fallback": "remove"}"#,
        &FakeAdapter::default(),
    );

    assert_eq!(
        "<iframe class=\"embed\" src=\"https://example.com/1\"></iframe>\n<p>text</p>\n",
        convert(
            &converter,
            "https://example.com/1\n\ntext\n\nhttps://example.com/2"
        )
    );
}

#[test]
fn testDisallowedDomainsDoNotCountTowardsTheLimit() {
    let adapter = FakeAdapter::default();
    let converter = create_converter(
        r#"{"max_embeds": 1, "allowed_domains": ["example.com"]}"#,
        &adapter,
    );

    convert(
        &converter,
        &format!(
            "{}https://example.com/video",
            "https://other.test/video\n\n".repeat(5)
        ),
    );

    assert_eq!(adapter.updated(), ["https://example.com/video"]);
}

#[test]
fn testNegativeLimitIsRejected() {
    let converter = create_converter(r#"{"max_embeds": -1}"#, &FakeAdapter::default());

    assert_error(
        converter.convert("test"),
        "League\\Config\\Exception\\ValidationException",
        "",
    );
}
