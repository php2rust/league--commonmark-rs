//! Upstream: league/commonmark tests/unit/Extension/Emoji/Provider/GitHubEmojiProviderTest.php

use php2rs_league_commonmark::extension::emoji::{
    Emoji, EmojiProviderInterface, GitHubEmojiProvider, PARTIAL_SHORTCODE,
};
use php2rs_league_commonmark::util::preg;
use rstest::rstest;

#[rstest]
#[case("+1", "\u{1f44d}")]
#[case("-1", "\u{1f44e}")]
#[case("100", "\u{1f4af}")]
#[case("1234", "\u{1f522}")]
#[case("e-mail", "\u{1f4e7}")]
#[case("non-potable_water", "\u{1f6b1}")]
#[case("heart", "\u{2764}\u{fe0f}")]
#[case("one", "\u{31}\u{fe0f}\u{20e3}")]
#[case("mexico", "\u{1f1f2}\u{1f1fd}")]
#[case("rainbow_flag", "\u{1f3f3}\u{fe0f}\u{200d}\u{1f308}")]
#[case(
    "family_man_woman_girl_boy",
    "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}\u{200d}\u{1f466}"
)]
fn testGetEmoji(#[case] shortcode: &str, #[case] expected: &str) {
    let node = GitHubEmojiProvider.get_emoji(shortcode).unwrap().unwrap();
    let emoji = node.downcast::<Emoji>().unwrap();

    assert_eq!(emoji.get_shortcode(), Some(shortcode));
    assert_eq!(emoji.get_unicode(), Some(expected));
}

#[rstest]
#[case("unknown")]
#[case("HEART")]
#[case("octocat")]
#[case("")]
fn testGetEmojiWithUnknownShortcode(#[case] shortcode: &str) {
    assert!(GitHubEmojiProvider.get_emoji(shortcode).unwrap().is_none());
}

#[test]
fn testAllDataIsUsable() {
    let shortcodes: Vec<&str> = GitHubEmojiProvider::shortcodes().collect();
    assert_eq!(shortcodes.len(), 1913);

    for shortcode in shortcodes {
        let emoji = GitHubEmojiProvider.get_emoji(shortcode).unwrap().unwrap();
        let emoji = emoji.literal().unwrap();

        assert!(
            preg::is_match(&format!("/^{PARTIAL_SHORTCODE}$/D"), shortcode).unwrap(),
            "{shortcode}"
        );
        assert!(
            preg::is_match("/^[^\\x00-\\x1F<>&\"]+$/Du", &emoji).unwrap(),
            "{shortcode}: {emoji}"
        );
    }
}
