//! Upstream: league/commonmark tests/functional/Extension/Emoji/EmojiWithOtherExtensionsTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::{
    Aware, Environment, EnvironmentRef, ExtensionInterface,
};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::attributes::AttributesExtension;
use php2rs_league_commonmark::extension::autolink::AutolinkExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::default_attributes::DefaultAttributesExtension;
use php2rs_league_commonmark::extension::description_list::DescriptionListExtension;
use php2rs_league_commonmark::extension::emoji::{
    EMOJI, Emoji, EmojiExtension, EmojiProviderInterface, EmojiProviderObject, GitHubEmojiProvider,
};
use php2rs_league_commonmark::extension::footnote::FootnoteExtension;
use php2rs_league_commonmark::extension::github_flavored_markdown::GithubFlavoredMarkdownExtension;
use php2rs_league_commonmark::extension::heading_permalink::HeadingPermalinkExtension;
use php2rs_league_commonmark::extension::inlines_only::InlinesOnlyExtension;
use php2rs_league_commonmark::extension::mention::generator::{CallbackResult, MentionCallable};
use php2rs_league_commonmark::extension::mention::{Mention, MentionExtension};
use php2rs_league_commonmark::extension::smart_punct::SmartPunctExtension;
use php2rs_league_commonmark::extension::table::TableExtension;
use php2rs_league_commonmark::extension::table_of_contents::TableOfContentsExtension;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::renderer::{ChildNodeRendererInterface, NodeRendererInterface};
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::util::html_element::Html;
use php2rs_league_commonmark::util::preg;

use super::emoji_extension_test::{callable, provider_config};
use crate::support::{convert, json_array};

/// `$environment->addExtension($extension)`.
fn add(environment: &Environment, extension: impl ExtensionInterface + 'static) {
    environment.add_extension(share(extension)).unwrap();
}

/// `createEnvironment($extensions, $config, $withEmoji)`.
fn create_environment(
    extensions: fn(&Environment),
    config: &PhpArray,
    with_emoji: bool,
) -> EnvironmentRef {
    let environment = Environment::new(config).unwrap();
    add(&environment, CommonMarkCoreExtension);
    extensions(&environment);
    if with_emoji {
        add(&environment, EmojiExtension);
    }
    environment
}

/// `createConverter($extensions, $config)`.
fn create_converter(extensions: fn(&Environment), config: &PhpArray) -> MarkdownConverter {
    MarkdownConverter::new(create_environment(extensions, config, true))
}

/// `createConverter($extensions, $config, false)`.
fn create_converter_without_emoji(
    extensions: fn(&Environment),
    config: &PhpArray,
) -> MarkdownConverter {
    MarkdownConverter::new(create_environment(extensions, config, false))
}

#[test]
fn testAttributes() {
    let converter = create_converter(|e| add(e, AttributesExtension), &PhpArray::new());

    assert_eq!(
        convert(&converter, ":heart:{.big} :heart:"),
        "<p><span class=\"big\">❤\u{fe0f}</span> ❤\u{fe0f}</p>\n"
    );
}

#[test]
fn testDefaultAttributes() {
    let config = json_array(&format!(
        r#"{{"default_attributes": {{"{}": {{"class": "emoji"}}}}}}"#,
        EMOJI.replace('\\', "\\\\")
    ));
    let converter = create_converter(|e| add(e, DefaultAttributesExtension), &config);

    assert_eq!(
        convert(&converter, ":heart:"),
        "<p><span class=\"emoji\">❤\u{fe0f}</span></p>\n"
    );
}

#[test]
fn testAutolinks() {
    let converter = create_converter(|e| add(e, AutolinkExtension), &PhpArray::new());

    assert_eq!(
        convert(&converter, "https://example.com/:heart:/x :heart:"),
        "<p><a href=\"https://example.com/:heart:/x\">https://example.com/:heart:/x</a> ❤\u{fe0f}</p>\n"
    );
}

#[test]
fn testDescriptionLists() {
    let converter = create_converter(|e| add(e, DescriptionListExtension), &PhpArray::new());

    assert_eq!(
        convert(&converter, "Term\n: :heart: text"),
        "<dl>\n<dt>Term</dt>\n<dd>❤\u{fe0f} text</dd>\n</dl>\n"
    );
}

#[test]
fn testTables() {
    let converter = create_converter(|e| add(e, TableExtension), &PhpArray::new());

    let input = ":heart: | b
:-: | :-
:tada: | :-:";

    let expected = "<table>
<thead>
<tr>
<th align=\"center\">❤\u{fe0f}</th>
<th align=\"left\">b</th>
</tr>
</thead>
<tbody>
<tr>
<td align=\"center\">🎉</td>
<td align=\"left\">:-:</td>
</tr>
</tbody>
</table>
";

    assert_eq!(convert(&converter, input), expected);
}

#[test]
fn testFootnotes() {
    let converter = create_converter(|e| add(e, FootnoteExtension), &PhpArray::new());

    let output = convert(
        &converter,
        "a[^1] b^[inline :heart: note]\n\n[^1]: normal :heart: note",
    );

    assert!(output.contains("normal ❤\u{fe0f} note"), "{output}");

    // The text of inline footnotes isn't parsed
    assert!(output.contains("inline :heart: note"), "{output}");
}

#[test]
fn testSmartPunctuation() {
    let converter = create_converter(|e| add(e, SmartPunctExtension), &PhpArray::new());

    assert_eq!(
        convert(&converter, "\"I :heart: it\" -- :heart:..."),
        "<p>“I ❤\u{fe0f} it” – ❤\u{fe0f}…</p>\n"
    );
}

#[test]
fn testMentions() {
    let converter = create_converter(
        |e| add(e, MentionExtension),
        &json_array(
            r#"{"mentions": {"handle": {"prefix": "@", "pattern": "[a-z]+", "generator": "https://example.com/%s"}}}"#,
        ),
    );

    assert_eq!(
        convert(&converter, "@colinodell :heart:"),
        "<p><a href=\"https://example.com/colinodell\">@colinodell</a> ❤\u{fe0f}</p>\n"
    );
}

#[test]
fn testInlinesOnly() {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    add(&environment, InlinesOnlyExtension);
    add(&environment, EmojiExtension);

    assert_eq!(
        convert(&MarkdownConverter::new(environment), "I :heart: **it**"),
        "I ❤\u{fe0f} <strong>it</strong>\n"
    );
}

/// `getSlugs($html)`: the heading ids, then the links within the table of
/// contents.
fn get_slugs(html: &str) -> Vec<String> {
    let mut slugs = Vec::new();
    for pattern in [
        r##"/ id="content-([^"]*)"/"##,
        r##"/<li>\s*<a href="#content-([^"]*)"/"##,
    ] {
        for matches in preg::match_all(pattern, html).unwrap() {
            let (start, end) = matches[1].unwrap();
            slugs.push(html[start..end].to_owned());
        }
    }
    slugs
}

#[test]
fn testHeadingPermalinksAndTableOfContentsKeepTheirSlugs() {
    let extensions = |e: &Environment| {
        add(e, GithubFlavoredMarkdownExtension);
        add(e, AttributesExtension);
        add(e, FootnoteExtension);
        add(e, SmartPunctExtension);
        add(e, HeadingPermalinkExtension);
        add(e, TableOfContentsExtension);
    };

    let headings: Vec<String> = GitHubEmojiProvider::shortcodes()
        .map(|shortcode| format!("# A :{shortcode}: _heading_"))
        .collect();
    let input = headings.join("\n\n");

    let config = PhpArray::new();
    let expected_slugs = get_slugs(&convert(
        &create_converter_without_emoji(extensions, &config),
        &input,
    ));
    let actual_slugs = get_slugs(&convert(&create_converter(extensions, &config), &input));

    assert_eq!(expected_slugs.len(), headings.len() * 2);
    assert_eq!(actual_slugs, expected_slugs);
}

/// The anonymous provider of the next test: an alias of another shortcode.
#[derive(Debug)]
struct AliasProvider;

impl EmojiProviderInterface for AliasProvider {
    fn get_emoji(&self, shortcode: &str) -> Result<Option<Node>> {
        (shortcode == "thumbsup")
            .then(|| Emoji::node(Some("+1"), Some("👍")))
            .transpose()
    }
}

#[test]
fn testHeadingPermalinkUsesTheShortcodeWhichWasTyped() {
    let converter = create_converter(
        |e| add(e, HeadingPermalinkExtension),
        &provider_config(Value::new_object(EmojiProviderObject::new(AliasProvider))),
    );

    let html = convert(&converter, "# Nice :thumbsup:");
    assert!(html.contains("id=\"content-nice-thumbsup\""), "{html}");
}

/// A provider that knows the custom emoji `shortcode` only.
fn custom_emoji(shortcode: &'static str) -> Value {
    callable(move |known| {
        (known == shortcode)
            .then(|| Emoji::node(Some(shortcode), None))
            .transpose()
    })
}

#[test]
fn testHeadingPermalinkWithShortcodeThatSmartPunctuationWouldChange() {
    let extensions = |e: &Environment| {
        add(e, SmartPunctExtension);
        add(e, HeadingPermalinkExtension);
    };
    let input = "# :foo--bar:";

    let html = convert(
        &create_converter_without_emoji(extensions, &PhpArray::new()),
        input,
    );
    assert!(html.contains("id=\"content-foobar\""), "{html}");

    let html = convert(
        &create_converter(extensions, &provider_config(custom_emoji("foo--bar"))),
        input,
    );
    assert!(html.contains("id=\"content-foo--bar\""), "{html}");
}

#[test]
fn testHeadingPermalinkWithShortcodeThatIsAlsoAMention() {
    let extensions = |e: &Environment| {
        add(e, MentionExtension);
        add(e, HeadingPermalinkExtension);
    };
    let generator = MentionCallable::new(|mention| {
        if let Some(mut value) = mention.downcast_mut::<Mention>() {
            value.set_url("/symbols".to_owned());
        }
        Mention::set_label(mention, "Named symbol")?;
        Ok(CallbackResult::Node(mention.clone()))
    });
    let mut symbol = json_array(r#"{"prefix": ":", "pattern": "[a-z]+:"}"#);
    symbol.insert("generator", Value::new_object(generator));
    let mut mentions = PhpArray::new();
    mentions.insert("symbol", Value::Array(symbol));
    let mut config = PhpArray::new();
    config.insert("mentions", Value::Array(mentions));

    let html = convert(
        &create_converter_without_emoji(extensions, &config),
        "# :heart:",
    );
    assert!(html.contains("id=\"content-named-symbol\""), "{html}");

    let html = convert(&create_converter(extensions, &config), "# :heart:");
    assert!(html.contains("id=\"content-heart\""), "{html}");
}

/// The anonymous renderer of the test: always the same image.
#[derive(Debug)]
struct PartyParrotRenderer;

impl Aware for PartyParrotRenderer {}

impl NodeRendererInterface for PartyParrotRenderer {
    fn render(
        &self,
        _node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Ok(Some(Html::from("<img src=\"/partyparrot.gif\" />")))
    }
}

#[test]
fn testTableOfContentsDoesNotUseCustomRenderers() {
    let environment = create_environment(
        |e| {
            add(e, HeadingPermalinkExtension);
            add(e, TableOfContentsExtension);
        },
        &provider_config(custom_emoji("partyparrot")),
        true,
    );
    environment
        .add_renderer(EMOJI, share(PartyParrotRenderer), 10)
        .unwrap();

    let output = convert(
        &MarkdownConverter::new(environment),
        "# Hello :partyparrot:",
    );

    assert!(
        output.contains("<a href=\"#content-hello-partyparrot\">Hello :partyparrot:</a>"),
        "{output}"
    );
    assert!(
        output.contains("Hello <img src=\"/partyparrot.gif\" /></h1>"),
        "{output}"
    );
}
