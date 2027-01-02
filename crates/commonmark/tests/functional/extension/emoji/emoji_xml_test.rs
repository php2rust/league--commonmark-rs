//! Upstream: league/commonmark tests/functional/Extension/Emoji/EmojiXmlTest.php

use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::emoji::{
    Emoji, EmojiExtension, EmojiProviderInterface, GitHubEmojiProvider,
};
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::xml::MarkdownToXmlConverter;

use super::emoji_extension_test::{callable, provider_config};
use crate::functional::extension::table::local_data;

/// `createConverter()`.
fn create_converter() -> MarkdownToXmlConverter {
    let provider = callable(|shortcode| match shortcode {
        "partyparrot" => Emoji::node(Some(shortcode), None).map(Some),
        _ => GitHubEmojiProvider.get_emoji(shortcode),
    });
    let environment = Environment::new(&provider_config(provider)).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(EmojiExtension)).unwrap();
    MarkdownToXmlConverter::new(environment)
}

/// `testWithLocalData()` for each `*.md` of the `xml` directory (none has
/// front matter).
#[test]
fn testWithLocalData() {
    let tests = local_data("functional/extension/emoji/xml", ".xml");
    assert_eq!(tests.len(), 1);

    for (test_name, markdown, xml) in tests {
        assert_eq!(
            create_converter().convert(&markdown).unwrap().to_string(),
            xml,
            "Unexpected result for \"{test_name}\" test"
        );
    }
}
