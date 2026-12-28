//! Upstream: league/commonmark tests/functional/Extension/Mention/MentionParserTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::common_mark::node::inline::Emphasis;
use php2rs_league_commonmark::extension::mention::generator::{
    CallbackResult, MentionGeneratorInterface, StringTemplateLinkGenerator,
};
use php2rs_league_commonmark::extension::mention::{Mention, MentionParser};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::share;

use crate::support::convert;

/// `$this->createMock(MentionGeneratorInterface::class)`: its
/// `generateMention()` returns null.
#[derive(Debug)]
struct MockGenerator;

impl MentionGeneratorInterface for MockGenerator {
    fn generate_mention(&self, _mention: &Node) -> Result<Option<Node>> {
        Ok(None)
    }
}

/// `rtrim((string) $converter->convert($input))` with the CommonMark core
/// extension and `mention_parser`.
fn converted(mention_parser: MentionParser, input: &str) -> String {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_inline_parser(share(mention_parser), 0)
        .unwrap();

    let converter = MarkdownConverter::new(environment);
    convert(&converter, input).trim_end().to_owned()
}

#[test]
fn testMentionParser() {
    let input = "See #123 for more information.";
    let expected =
        "<p>See <a href=\"https://www.example.com/123\">#123</a> for more information.</p>";

    let mention_parser = MentionParser::new(
        "test",
        "#",
        r"\d+",
        Box::new(StringTemplateLinkGenerator::new(
            "https://www.example.com/%s",
        )),
    );

    assert_eq!(converted(mention_parser, input), expected);
}

#[test]
fn testMentionParserWithMultiCharacterPrefix() {
    let input = "Try asking u:colinodell about that.";
    let expected = "<p>Try asking <a href=\"https://www.example.com/users/colinodell\">u:colinodell</a> about that.</p>";

    let mention_parser = MentionParser::new(
        "test",
        "u:",
        r"\w+",
        Box::new(StringTemplateLinkGenerator::new(
            "https://www.example.com/users/%s",
        )),
    );

    assert_eq!(converted(mention_parser, input), expected);
}

#[test]
fn testMentionParserWithMultiCharacterPrefixContainingSpecialRegexCharsThatShouldBeEscaped() {
    let input = "I spend too much time on the /r/php subreddit.";
    let expected = "<p>I spend too much time on the <a href=\"https://www.reddit.com/r/php\">/r/php</a> subreddit.</p>";

    let mention_parser = MentionParser::new(
        "test",
        "/r/",
        r"\w+",
        Box::new(StringTemplateLinkGenerator::new(
            "https://www.reddit.com/r/%s",
        )),
    );

    assert_eq!(converted(mention_parser, input), expected);
}

#[test]
fn testMentionParserWithoutSpaceInFront() {
    let input = "See#123 for more information.";
    let expected = "<p>See#123 for more information.</p>";

    let mention_parser = MentionParser::new("test", "#", r"\d+", Box::new(MockGenerator));

    assert_eq!(converted(mention_parser, input), expected);
}

#[test]
fn testMentionParserWithNonMatchingPrefix() {
    let input = "See #123 for more information.";
    let expected = "<p>See #123 for more information.</p>";

    let mention_parser = MentionParser::new("test", "@", r"\d+", Box::new(MockGenerator));

    assert_eq!(converted(mention_parser, input), expected);
}

#[test]
fn testMentionParserWithNonMatchingRegex() {
    let input = "See #123 for more information.";
    let expected = "<p>See #123 for more information.</p>";

    let mention_parser = MentionParser::new("test", "#", "[a-z]+", Box::new(MockGenerator));

    assert_eq!(converted(mention_parser, input), expected);
}

#[test]
fn testMentionParserWithNullUrl() {
    let input = "See #123 for more information.";
    let expected = "<p>See #123 for more information.</p>";

    let returns_null = MockGenerator;

    let mention_parser = MentionParser::new("test", "#", r"\d+", Box::new(returns_null));

    assert_eq!(converted(mention_parser, input), expected);
}

#[test]
fn testMentionParserUsingCallback() {
    let callable = |mention: &Node| {
        let label = Mention::get_label(mention).unwrap_or_default();
        if let Some(mut m) = mention.downcast_mut::<Mention>() {
            // Stuff the three params into the URL just to prove we received
            // them all properly
            let url = format!(
                "https://www.example.com/{}/{}/{}",
                m.get_identifier(),
                label,
                m.get_prefix()
            );
            m.set_url(url);
        }
        // Change the label
        Mention::set_label(mention, "Replaced Label")?;

        Ok(CallbackResult::Node(mention.clone()))
    };

    let input = "This should parse #123.";
    let expected = "<p>This should parse <a href=\"https://www.example.com/123/#123/#\">Replaced Label</a>.</p>";

    let mention_parser = MentionParser::create_with_callback("test", "#", r"\d+", callable);

    assert_eq!(converted(mention_parser, input), expected);
}

#[test]
fn testMentionParserUsingCallbackReturnsAbstractInline() {
    let callable = |_mention: &Node| {
        // Pretend callback does some access logic to determine visibility.
        let emphasis = Emphasis::node(Some("*"));
        emphasis.append_child(&Text::node("[members only]"))?;

        Ok(CallbackResult::Node(emphasis))
    };

    let input = "This should parse #123.";
    let expected = "<p>This should parse <em>[members only]</em>.</p>";

    let mention_parser = MentionParser::create_with_callback("test", "#", r"\d+", callable);

    assert_eq!(converted(mention_parser, input), expected);
}

#[test]
fn testMentionParserWithNonWordCharacterBefore() {
    let input = "Test\n#123 for more information.";
    let expected =
        "<p>Test\n<a href=\"https://www.example.com/123\">#123</a> for more information.</p>";

    let mention_parser = MentionParser::new(
        "test",
        "#",
        r"\d+",
        Box::new(StringTemplateLinkGenerator::new(
            "https://www.example.com/%s",
        )),
    );

    assert_eq!(converted(mention_parser, input), expected);
}
