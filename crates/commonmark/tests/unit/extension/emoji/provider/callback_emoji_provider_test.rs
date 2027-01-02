//! Upstream: league/commonmark tests/unit/Extension/Emoji/Provider/CallbackEmojiProviderTest.php

use php2rs_league_commonmark::extension::emoji::{
    CallbackEmojiProvider, Emoji, EmojiProviderInterface,
};
use php2rs_league_commonmark::node::Node;

thread_local! {
    /// The emoji of the test; a provider's function cannot hold a node, which
    /// belongs to one thread.
    static EMOJI: Node = Emoji::node(Some("partyparrot"), None).unwrap();
}

#[test]
fn testGetEmoji() {
    let provider = CallbackEmojiProvider::new(|shortcode| {
        Ok((shortcode == "partyparrot").then(|| EMOJI.with(Node::clone)))
    });

    let emoji = provider.get_emoji("partyparrot").unwrap().unwrap();
    assert!(EMOJI.with(|expected| emoji.ptr_eq(expected)));
    assert!(provider.get_emoji("unknown").unwrap().is_none());
}
