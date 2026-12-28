//! Upstream: league/commonmark tests/functional/Extension/Embed/Bridge/OscaroteroEmbedAdapterTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::embed::{
    EmbedAdapterObject, EmbedExtension, EmbedLibrary, OscaroteroEmbedAdapter,
};
use php2rs_league_commonmark::share;

use crate::functional::extension::table::local_data;
use crate::support::convert;

/// A library that knows one page, by the oEmbed response which upstream
/// recorded for it (`LocalFileClient`).
#[derive(Debug)]
struct RecordedLibrary;

impl EmbedLibrary for RecordedLibrary {
    fn get_multi(&self, urls: &[String]) -> Result<Vec<Result<Option<String>>>> {
        let recorded = include_str!(
            "../../../../data/functional/extension/embed_bridge/requests/www.youtube.com.oembed.2879fe17dbfe688cfce2eef49bdcbde7.json"
        );
        let response: serde_json::Value = serde_json::from_str(recorded).unwrap();
        let body: serde_json::Value =
            serde_json::from_str(response["body"].as_str().unwrap()).unwrap();
        Ok(urls
            .iter()
            .map(|url| {
                Ok((url == "https://www.youtube.com/watch?v=dQw4w9WgXcQ")
                    .then(|| body["html"].as_str().unwrap().to_owned()))
            })
            .collect())
    }
}

fn create_converter() -> MarkdownConverter {
    let mut embed = PhpArray::new();
    embed.insert(
        "adapter",
        Value::new_object(EmbedAdapterObject::new(OscaroteroEmbedAdapter::new(
            RecordedLibrary,
        ))),
    );
    let mut config = PhpArray::new();
    config.insert("embed", Value::Array(embed));

    let environment = Environment::new(&config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(EmbedExtension)).unwrap();
    MarkdownConverter::new(environment)
}

#[test]
fn testWithLocalData() {
    let tests = local_data("functional/extension/embed_bridge", ".html");
    assert_eq!(tests.len(), 1);
    for (test_name, markdown, html) in tests {
        assert_eq!(
            convert(&create_converter(), &markdown),
            html,
            "Unexpected result for \"{test_name}\" test"
        );
    }
}

#[test]
fn a_page_without_an_embed_code_is_a_link() {
    assert_eq!(
        convert(&create_converter(), "https://example.com/"),
        "<p><a href=\"https://example.com/\">https://example.com/</a></p>\n"
    );
}
