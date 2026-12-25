//! Upstream: league/commonmark tests/functional/Extension/Mention/MentionExtensionTest.php

use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::{Environment, EnvironmentRef};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::mention::generator::{
    CallbackResult, MentionCallable, MentionGeneratorInterface, MentionGeneratorObject,
};
use php2rs_league_commonmark::extension::mention::{Mention, MentionExtension};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParser;
use php2rs_league_commonmark::renderer::DocumentRendererInterface;
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::xml::XmlRenderer;

use crate::support::convert;

const GITHUB_PATTERN: &str = r"[a-z\d](?:[a-z\d]|-(?=[a-z\d])){0,38}(?!\w)";

const INPUT: &str = "You can follow the author of this library on GitHub - he's @colinodell!";

const LINKED: &str = "<p>You can follow the author of this library on GitHub - he's <a href=\"https://github.com/colinodell\">@colinodell</a>!</p>\n";

/// `new class () implements MentionGeneratorInterface`.
#[derive(Debug)]
struct GithubGenerator;

impl MentionGeneratorInterface for GithubGenerator {
    fn generate_mention(&self, mention: &Node) -> Result<Option<Node>> {
        if let Some(mut m) = mention.downcast_mut::<Mention>() {
            let url = format!("https://github.com/{}", m.get_identifier());
            m.set_url(url);
        }

        Ok(Some(mention.clone()))
    }
}

/// `new \stdClass()`.
#[derive(Debug)]
struct StdClass;

impl PhpObject for StdClass {
    fn class(&self) -> &'static str {
        "stdClass"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

/// `['mentions' => [$name => [$prefixKey => '@', 'pattern' => $pattern,
/// 'generator' => $generator]]]`.
fn config(name: &str, prefix_key: &str, pattern: &str, generator: Value) -> PhpArray {
    let mut mention = PhpArray::new();
    mention.insert(prefix_key, Value::from("@"));
    mention.insert("pattern", Value::from(pattern));
    mention.insert("generator", generator);
    let mut mentions = PhpArray::new();
    mentions.insert(name, Value::Array(mention));
    let mut config = PhpArray::new();
    config.insert("mentions", Value::Array(mentions));
    config
}

/// `new Environment($config)` with the CommonMark core and mention
/// extensions.
fn environment(config: &PhpArray) -> EnvironmentRef {
    let environment = Environment::new(config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(MentionExtension)).unwrap();
    environment
}

fn assert_invalid_configuration(config: &PhpArray, input: &str) {
    let converter = MarkdownConverter::new(environment(config));
    let error = converter.convert(input).unwrap_err();
    assert!(
        error.is_instance_of("League\\Config\\Exception\\InvalidConfigurationException"),
        "{error:?}"
    );
}

#[test]
fn testNoConfig() {
    let expected =
        "<p>You can follow the author of this library on GitHub - he's @colinodell!</p>\n";

    let converter = MarkdownConverter::new(environment(&PhpArray::new()));

    assert_eq!(convert(&converter, INPUT), expected);
}

#[test]
fn testConfigStringGenerator() {
    let config = config(
        "github_handle",
        "prefix",
        GITHUB_PATTERN,
        Value::from("https://github.com/%s"),
    );
    let converter = MarkdownConverter::new(environment(&config));

    assert_eq!(convert(&converter, INPUT), LINKED);
}

#[test]
fn testConfigCallableGenerator() {
    let generator = MentionCallable::new(|mention| {
        if let Some(mut m) = mention.downcast_mut::<Mention>() {
            let url = format!("https://github.com/{}", m.get_identifier());
            m.set_url(url);
        }

        Ok(CallbackResult::Node(mention.clone()))
    });
    let config = config(
        "github_handle",
        "prefix",
        GITHUB_PATTERN,
        Value::new_object(generator),
    );
    let converter = MarkdownConverter::new(environment(&config));

    assert_eq!(convert(&converter, INPUT), LINKED);
}

#[test]
fn testConfigObjectImplementingMentionGeneratorInterface() {
    let config = config(
        "github_handle",
        "prefix",
        GITHUB_PATTERN,
        Value::new_object(MentionGeneratorObject::new(GithubGenerator)),
    );
    let converter = MarkdownConverter::new(environment(&config));

    assert_eq!(convert(&converter, INPUT), LINKED);
}

#[test]
fn testConfigUnknownGenerator() {
    let config = config(
        "github_handle",
        "prefix",
        GITHUB_PATTERN,
        Value::new_object(StdClass),
    );

    assert_invalid_configuration(&config, "");
}

#[test]
fn testLegacySymbolOption() {
    let config = config(
        "github_handle",
        "symbol",
        GITHUB_PATTERN,
        Value::from("https://github.com/%s"),
    );

    assert_invalid_configuration(&config, "foo");
}

#[test]
fn testWithFullRegexOption() {
    let config = config(
        "github_handle",
        "prefix",
        r"/[a-z\d](?:[a-z\d]|-(?=[a-z\d])){0,38}(?!\w)/i",
        Value::from("https://github.com/%s"),
    );

    assert_invalid_configuration(&config, "foo");
}

#[test]
fn testXmlRendering() {
    let expected = r#"<?xml version="1.0" encoding="UTF-8"?>
<document xmlns="http://commonmark.org/xml/1.0">
    <paragraph>
        <text>You can follow the author of this library on GitHub - he's </text>
        <link destination="https://github.com/colinodell" title="">
            <text>@colinodell</text>
        </link>
        <text>!</text>
    </paragraph>
</document>
"#;

    let config = config(
        "github_handle",
        "prefix",
        GITHUB_PATTERN,
        Value::new_object(MentionGeneratorObject::new(GithubGenerator)),
    );
    let environment = environment(&config);

    let document = MarkdownParser::new(environment.clone())
        .parse(INPUT.as_bytes())
        .unwrap();
    let xml = XmlRenderer::new(environment)
        .render_document(&document)
        .unwrap()
        .get_content()
        .to_owned();

    assert_eq!(xml, expected);
}

#[test]
fn testMentionLikeLabelInExistingLinks() {
    let input = "Try [asking **@driesvints**](https://github.com/driesvints).";

    let expected = "<p>Try <a href=\"https://github.com/driesvints\">asking <strong>@driesvints</strong></a>.</p>\n";

    let config = config(
        "username",
        "prefix",
        GITHUB_PATTERN,
        Value::from("https://github.com/user/%s"),
    );
    let converter = MarkdownConverter::new(environment(&config));

    assert_eq!(convert(&converter, input), expected);
}
