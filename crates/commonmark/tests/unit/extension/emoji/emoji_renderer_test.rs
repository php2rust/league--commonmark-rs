//! Upstream: league/commonmark tests/unit/Extension/Emoji/EmojiRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::extension::emoji::{Emoji, EmojiRenderer};
use php2rs_league_commonmark::renderer::{NodeRendererInterface, XmlNodeRendererInterface};
use rstest::rstest;

use crate::support::assert_error;
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, element, other_inline, string,
};

#[rstest]
#[case(Some("heart"), Some("❤\u{fe0f}"), "❤\u{fe0f}")]
#[case(None, Some("❤\u{fe0f}"), "❤\u{fe0f}")]
#[case(Some("heart"), Some("<3"), "&lt;3")]
#[case(Some("partyparrot"), None, ":partyparrot:")]
#[case(Some("<b>"), None, ":&lt;b&gt;:")]
fn testRender(
    #[case] shortcode: Option<&str>,
    #[case] unicode: Option<&str>,
    #[case] expected: &str,
) {
    let emoji = Emoji::node(shortcode, unicode).unwrap();

    assert_eq!(
        string(EmojiRenderer.render(&emoji, &FakeChildNodeRenderer::default())),
        expected
    );
}

#[test]
fn testRenderWithAttributes() {
    let emoji = Emoji::node(Some("heart"), Some("<3")).unwrap();
    emoji
        .data_mut()
        .set("attributes/class", Value::from("big"))
        .unwrap();

    let result = element(EmojiRenderer.render(&emoji, &FakeChildNodeRenderer::default()));

    assert_eq!(result.to_string(), "<span class=\"big\">&lt;3</span>");
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        EmojiRenderer.render(&other_inline(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}

#[rstest]
#[case(Some("heart"), Some("❤\u{fe0f}"), &[("shortcode", "heart")])]
#[case(None, Some("❤\u{fe0f}"), &[])]
#[case(Some("partyparrot"), None, &[("shortcode", "partyparrot")])]
fn testXml(
    #[case] shortcode: Option<&str>,
    #[case] unicode: Option<&str>,
    #[case] expected: &[(&str, &str)],
) {
    let emoji = Emoji::node(shortcode, unicode).unwrap();
    let expected: Vec<(String, Value)> = expected
        .iter()
        .map(|(name, value)| ((*name).to_owned(), Value::from(*value)))
        .collect();

    assert_eq!(EmojiRenderer.get_xml_tag_name(&emoji).unwrap(), "emoji");
    assert_eq!(EmojiRenderer.get_xml_attributes(&emoji).unwrap(), expected);
}
