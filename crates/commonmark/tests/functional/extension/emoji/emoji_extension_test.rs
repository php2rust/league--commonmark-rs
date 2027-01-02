//! Upstream: league/commonmark tests/functional/Extension/Emoji/EmojiExtensionTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::{Aware, Environment, EnvironmentRef};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::emoji::{
    CallbackEmojiProvider, EMOJI, Emoji, EmojiCallable, EmojiExtension, EmojiProviderInterface,
    EmojiProviderObject, GitHubEmojiProvider,
};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::renderer::{ChildNodeRendererInterface, NodeRendererInterface};
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::util::html_element::{AttributeValue, Closing, Html, HtmlElement};
use php2rs_league_commonmark::xml::MarkdownToXmlConverter;
use rstest::rstest;

use crate::support::convert;

/// `['emoji' => ['provider' => $provider]]`.
pub fn provider_config(provider: Value) -> PhpArray {
    let mut emoji = PhpArray::new();
    emoji.insert("provider", provider);
    let mut config = PhpArray::new();
    config.insert("emoji", Value::Array(emoji));
    config
}

/// A `\Closure` as the value of the option.
pub fn callable(f: impl Fn(&str) -> Result<Option<Node>> + Send + Sync + 'static) -> Value {
    Value::new_object(EmojiCallable::new(f))
}

/// An environment with the CommonMark core and emoji extensions.
fn environment(config: &PhpArray) -> EnvironmentRef {
    let environment = Environment::new(config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(EmojiExtension)).unwrap();
    environment
}

/// The HTML of `input`, with the default provider.
fn converted(input: &str) -> String {
    convert(
        &MarkdownConverter::new(environment(&PhpArray::new())),
        input,
    )
}

#[rstest]
#[case(":+1:", "👍")]
#[case(":100:", "💯")]
#[case(":non-potable_water:", "🚱")]
#[case("I :heart: Markdown", "I ❤\u{fe0f} Markdown")]
#[case(":heart::tada:", "❤\u{fe0f}🎉")]
#[case("(:heart:)", "(❤\u{fe0f})")]
#[case(":heart: main.c:100:5", "❤\u{fe0f} main.c:100:5")]
#[case(":heart:\n:tada:", "❤\u{fe0f}\n🎉")]
#[case("你好:heart:世界", "你好❤\u{fe0f}世界")]
#[case("二〇:heart:年", "二〇❤\u{fe0f}年")]
#[case("年份:heart:〇", "年份❤\u{fe0f}〇")]
#[case("ありがとう:heart:またね", "ありがとう❤\u{fe0f}またね")]
#[case("が:heart:か\u{3099}", "が❤\u{fe0f}か\u{3099}")]
#[case("か\u{3099}:heart:が", "か\u{3099}❤\u{fe0f}が")]
#[case("ﾊﾟ:heart:ﾗｰﾒﾝ", "ﾊﾟ❤\u{fe0f}ﾗｰﾒﾝ")]
#[case("**:heart:**", "<strong>❤\u{fe0f}</strong>")]
#[case("_:heart:_", "<em>❤\u{fe0f}</em>")]
#[case("**x**:heart:", "<strong>x</strong>❤\u{fe0f}")]
#[case("_x_:heart:", "<em>x</em>❤\u{fe0f}")]
#[case("_Note:_:heart:", "<em>Note:</em>❤\u{fe0f}")]
#[case("`x`:heart:", "<code>x</code>❤\u{fe0f}")]
#[case("[x](/url):heart:", "<a href=\"/url\">x</a>❤\u{fe0f}")]
#[case("[:heart:](/url)", "<a href=\"/url\">❤\u{fe0f}</a>")]
#[case("See [:heart:](/docs)", "See <a href=\"/docs\">❤\u{fe0f}</a>")]
#[case(
    "[x](/url)[:heart:](/docs)",
    "<a href=\"/url\">x</a><a href=\"/docs\">❤\u{fe0f}</a>"
)]
#[case("![:heart:](/url)", "<img src=\"/url\" alt=\"❤\u{fe0f}\" />")]
#[case("a[0][:-1:]", "a[0][👎]")]
#[case("getItems()[:-1:]", "getItems()[👎]")]
#[case("&amp;:heart:", "&amp;❤\u{fe0f}")]
#[case("&nbsp;:heart:", "\u{a0}❤\u{fe0f}")]
#[case("👍:heart:", "👍❤\u{fe0f}")]
#[case("x👍:heart:", "x👍❤\u{fe0f}")]
#[case("❤\u{fe0f}:heart:", "❤\u{fe0f}❤\u{fe0f}")]
#[case("❤\u{fe0e}:heart:", "❤\u{fe0e}❤\u{fe0f}")]
#[case("1\u{fe0f}\u{20e3}:heart:", "1\u{fe0f}\u{20e3}❤\u{fe0f}")]
fn testEmoji(#[case] input: &str, #[case] expected: &str) {
    assert_eq!(converted(input), format!("<p>{expected}</p>\n"));
}

#[rstest]
#[case(":unknown:", None)]
#[case(":HEART:", None)]
#[case(":octocat:", None)]
#[case(":heart", None)]
#[case("heart:", None)]
#[case("::", None)]
#[case(":heart :", None)]
#[case(":_x_:", Some(":<em>x</em>:"))]
#[case("x:heart:y", None)]
#[case("x:heart:", None)]
#[case("main.c:100:5", None)]
#[case("urn:id:x", None)]
#[case("10:30:45", None)]
#[case("2001:100:200::1", None)]
#[case("fe80::1234:5678", None)]
#[case(":unknown:heart:", None)]
#[case("foo.php(12):100:5", None)]
#[case("/users/:id:/posts", None)]
#[case("a[:-1:]", None)]
#[case("a[:100:, 0]", None)]
#[case("a[:-1:][0]", None)]
#[case("a[:-1:](/unfinished", None)]
#[case("See[:heart:](/docs)", Some("See<a href=\"/docs\">:heart:</a>"))]
#[case("a[:-1:](/docs)", Some("a<a href=\"/docs\">:-1:</a>"))]
#[case(":heart:text", None)]
#[case(":heart:42", None)]
#[case("مرحبا:heart:العالم", None)]
#[case("नमस्ते:heart:", None)]
#[case("٣:heart:", None)]
#[case("é:heart:", None)]
#[case("e\u{301}:heart:", None)]
#[case("ẹ:heart:", None)]
#[case("e\u{323}:heart:", None)]
#[case(":heart:é", None)]
#[case(":heart:e\u{301}", None)]
#[case("x\\_:heart:", Some("x_:heart:"))]
#[case("&#120;:heart:", Some("x:heart:"))]
#[case("&eacute;:heart:", Some("é:heart:"))]
#[case(":heart:&#120;", Some(":heart:x"))]
#[case("2001&#58;:100:200:1", Some("2001::100:200:1"))]
#[case("\\:heart:", Some(":heart:"))]
#[case("&#58;heart:", Some(":heart:"))]
#[case("log\\_:100:5", Some("log_:100:5"))]
#[case("`:heart:`", Some("<code>:heart:</code>"))]
#[case("<b title=\":heart:\">x</b>", None)]
#[case("[x](/:heart:)", Some("<a href=\"/:heart:\">x</a>"))]
#[case(
    "<https://example.com/:heart:>",
    Some("<a href=\"https://example.com/:heart:\">https://example.com/:heart:</a>")
)]
fn testNotEmoji(#[case] input: &str, #[case] expected: Option<&str>) {
    assert_eq!(
        converted(input),
        format!("<p>{}</p>\n", expected.unwrap_or(input))
    );
}

#[test]
fn testFilePositionAfterUnmatchedUnderscoreStaysLiteral() {
    assert_eq!(converted("log_:100:5"), "<p>log_:100:5</p>\n");
}

#[test]
fn testCodeBlocksAreNotAffected() {
    let expected = "<pre><code>:heart:\n</code></pre>\n";

    assert_eq!(converted("```\n:heart:\n```"), expected);
    assert_eq!(converted("    :heart:"), expected);
}

#[test]
fn testHtmlBlocksAreNotAffected() {
    assert_eq!(
        converted("<div>\n:heart:\n</div>"),
        "<div>\n:heart:\n</div>\n"
    );
}

#[test]
fn testShortcodesInReferenceLinkLabels() {
    let input = "See[:heart:] or [:heart:], then [:-1:][] or [:-1:][docs].\n\n[:heart:]: /heart\n[:-1:]: /down\n[docs]: /docs";

    assert_eq!(
        converted(input),
        "<p>See<a href=\"/heart\">:heart:</a> or <a href=\"/heart\">❤\u{fe0f}</a>, then <a href=\"/down\">👎</a> or <a href=\"/docs\">👎</a>.</p>\n"
    );
}

#[test]
fn testProviderCallableCanCustomizeAndFallBackToGitHub() {
    let provider = callable(|shortcode| match shortcode {
        "Love" => Emoji::node(Some("Love"), Some("❤\u{fe0f}")).map(Some),
        "lt" => Emoji::node(Some("lt"), Some("<3")).map(Some),
        "partyparrot" => Emoji::node(Some("partyparrot"), None).map(Some),
        _ => GitHubEmojiProvider.get_emoji(shortcode),
    });
    let converter = MarkdownConverter::new(environment(&provider_config(provider)));

    assert_eq!(
        convert(&converter, ":Love: :love: :heart: :lt: :partyparrot:"),
        "<p>❤\u{fe0f} :love: ❤\u{fe0f} &lt;3 :partyparrot:</p>\n"
    );
}

#[test]
fn testNullProvider() {
    let converter = MarkdownConverter::new(environment(&provider_config(Value::Null)));

    assert_eq!(convert(&converter, ":heart:"), "<p>❤\u{fe0f}</p>\n");
}

#[test]
fn testInvalidProvider() {
    let converter = MarkdownConverter::new(environment(&provider_config(Value::from("github"))));

    let error = converter.convert(":heart:").unwrap_err();
    assert!(
        error.is_instance_of("League\\Config\\Exception\\InvalidConfigurationException"),
        "{error:?}"
    );
}

thread_local! {
    /// The one emoji of the next test; a provider's function cannot hold a
    /// node, which belongs to one thread.
    static PARTY: Node = Emoji::node(Some("party"), Some("🎉")).unwrap();
}

#[test]
fn testProviderReturningTheSameInstance() {
    let provider = CallbackEmojiProvider::new(|shortcode| {
        Ok((shortcode == "party").then(|| PARTY.with(Node::clone)))
    });
    let converter = MarkdownConverter::new(environment(&provider_config(Value::new_object(
        EmojiProviderObject::new(provider),
    ))));

    assert_eq!(
        convert(&converter, ":party: and :party:"),
        "<p>🎉 and 🎉</p>\n"
    );
    assert_eq!(convert(&converter, ":party:"), "<p>🎉</p>\n");

    assert!(PARTY.with(Node::parent).is_none());
}

/// `createImageRenderer(...$shortcodes)`: an image for these shortcodes.
#[derive(Debug)]
struct ImageRenderer {
    shortcodes: &'static [&'static str],
}

impl Aware for ImageRenderer {}

impl NodeRendererInterface for ImageRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(EMOJI, node)?;

        let emoji = node.downcast::<Emoji>().unwrap();
        let Some(shortcode) = emoji
            .get_shortcode()
            .filter(|shortcode| self.shortcodes.contains(shortcode))
        else {
            return Ok(None);
        };

        let attributes = vec![
            (
                "src".to_owned(),
                AttributeValue::from(format!("/emoji/{shortcode}.gif")),
            ),
            (
                "alt".to_owned(),
                AttributeValue::from(node.literal().unwrap()),
            ),
        ];
        Ok(Some(
            HtmlElement::new("img", attributes, Html::from(""), Closing::SelfClosing).into(),
        ))
    }
}

#[test]
fn testOneRendererCanHandleUnicodeAndCustomEmoji() {
    let provider = callable(|shortcode| match shortcode {
        "partyparrot" | "shipit" => Emoji::node(Some(shortcode), None).map(Some),
        _ => GitHubEmojiProvider.get_emoji(shortcode),
    });

    let environment = environment(&provider_config(provider));
    environment
        .add_renderer(
            EMOJI,
            share(ImageRenderer {
                shortcodes: &["partyparrot", "tada"],
            }),
            10,
        )
        .unwrap();

    let input = ":heart: :partyparrot: :tada: :shipit:";

    assert_eq!(
        convert(&MarkdownConverter::new(environment.clone()), input),
        "<p>❤\u{fe0f} <img src=\"/emoji/partyparrot.gif\" alt=\":partyparrot:\" /> <img src=\"/emoji/tada.gif\" alt=\"🎉\" /> :shipit:</p>\n"
    );

    // Renderers which only support HTML must not affect the XML
    let xml = MarkdownToXmlConverter::new(environment)
        .convert(input)
        .unwrap()
        .to_string();
    assert!(
        xml.contains("<emoji shortcode=\"tada\">🎉</emoji>"),
        "{xml}"
    );
    assert!(
        xml.contains("<emoji shortcode=\"partyparrot\">:partyparrot:</emoji>"),
        "{xml}"
    );
}

#[test]
fn testProviderCanReturnUnicodeEmojiWithoutAShortcode() {
    let provider = callable(|shortcode| match shortcode {
        "wave" => Emoji::node(None, Some("👋")).map(Some),
        _ => Ok(None),
    });
    let environment = environment(&provider_config(provider));

    assert_eq!(
        convert(&MarkdownConverter::new(environment.clone()), ":wave:"),
        "<p>👋</p>\n"
    );
    let xml = MarkdownToXmlConverter::new(environment)
        .convert(":wave:")
        .unwrap()
        .to_string();
    assert!(xml.contains("<emoji>👋</emoji>"), "{xml}");
}
