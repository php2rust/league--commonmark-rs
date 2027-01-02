//! Upstream: league/commonmark tests/unit/Extension/Emoji/Node/EmojiTest.php

use php2rs_league_commonmark::extension::emoji::Emoji;
use php2rs_league_commonmark::node::NodeValue;

use crate::support::assert_error;

#[test]
fn testUnicodeEmojiWithAShortcode() {
    let mut emoji = Emoji::new(Some("heart"), Some("❤\u{fe0f}")).unwrap();

    assert_eq!(emoji.get_shortcode(), Some("heart"));
    assert_eq!(emoji.literal(), Some("❤\u{fe0f}"));
    assert_eq!(emoji.get_unicode(), Some("❤\u{fe0f}"));

    emoji.set_literal("💜".to_owned());
    assert_eq!(emoji.get_unicode(), Some("💜"));
}

#[test]
fn testUnicodeEmojiWithoutAShortcode() {
    let emoji = Emoji::new(None, Some("👍🏽")).unwrap();

    assert_eq!(emoji.get_shortcode(), None);
    assert_eq!(emoji.literal(), Some("👍🏽"));
    assert_eq!(emoji.get_unicode(), Some("👍🏽"));
}

#[test]
fn testCustomEmoji() {
    let emoji = Emoji::new(Some("partyparrot"), None).unwrap();

    assert_eq!(emoji.get_shortcode(), Some("partyparrot"));
    assert_eq!(emoji.literal(), Some(":partyparrot:"));
    assert_eq!(emoji.get_unicode(), None);
}

#[test]
fn testEmojiRequiresAShortcodeOrUnicode() {
    assert_error(
        Emoji::new(None, None),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
