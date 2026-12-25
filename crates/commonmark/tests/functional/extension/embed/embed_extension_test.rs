//! Upstream: league/commonmark tests/functional/Extension/Embed/EmbedExtensionTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::autolink::AutolinkExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::embed::{
    Embed, EmbedAdapterInterface, EmbedAdapterObject, EmbedExtension,
};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::share;

use crate::functional::extension::table::{local_data, strip_front_matter};
use crate::support::{convert, json_array};

/// `FakeAdapter` (tests/unit/Extension/Embed/FakeAdapter.php), without the
/// record of the embeds it updated.
#[derive(Debug)]
struct FakeAdapter;

impl EmbedAdapterInterface for FakeAdapter {
    fn update_embeds(&self, embeds: &[Node]) -> Result<()> {
        for embed in embeds {
            if let Some(mut value) = embed.downcast_mut::<Embed>() {
                let code = format!(
                    "<iframe class=\"embed\" src=\"{}\"></iframe>",
                    value.get_url()
                );
                value.set_embed_code(Some(code));
            }
        }
        Ok(())
    }
}

/// The front matter of each fixture, as JSON.
fn front_matter(test_name: &str) -> &'static str {
    match test_name {
        "disallowed_link" => {
            r#"{"embed": {"allowed_domains": ["github.com"], "fallback": "link"}}"#
        }
        "disallowed_remove" => {
            r#"{"embed": {"allowed_domains": ["github.com"], "fallback": "remove"}}"#
        }
        "embeds-with-autolinks-enabled" => r#"{"enable_autolinks": true}"#,
        _ => "{}",
    }
}

fn create_converter(config: &str) -> MarkdownConverter {
    let mut config = json_array(config);
    let mut embed = match config.get(&"embed".into()) {
        Some(Value::Array(embed)) => embed.clone(),
        _ => PhpArray::new(),
    };
    embed.insert(
        "adapter",
        Value::new_object(EmbedAdapterObject::new(FakeAdapter)),
    );
    config.insert("embed", Value::Array(embed));

    let enable_autolink_extension = config
        .remove(&"enable_autolinks".into())
        .is_some_and(|enable| enable.is_truthy());

    let environment = Environment::new(&config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(EmbedExtension)).unwrap();

    if enable_autolink_extension {
        environment.add_extension(share(AutolinkExtension)).unwrap();
    }

    MarkdownConverter::new(environment)
}

#[test]
fn testWithLocalData() {
    let tests = local_data("functional/extension/embed", ".html");
    assert_eq!(tests.len(), 5);
    for (test_name, input, html) in tests {
        let (_, markdown) = strip_front_matter(&input);
        let actual_result = convert(&create_converter(front_matter(&test_name)), markdown);

        assert_eq!(
            actual_result, html,
            "Unexpected result for \"{test_name}\" test\n=== markdown ===============\n{markdown}"
        );
    }
}
