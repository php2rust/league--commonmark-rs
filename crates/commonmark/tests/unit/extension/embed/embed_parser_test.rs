//! Upstream: league/commonmark tests/unit/Extension/Embed/EmbedParserTest.php

use php2rs_league_commonmark::extension::embed::{Embed, EmbedParser};
use php2rs_league_commonmark::parser::block::BlockContinueParserInterface;

use crate::unit::renderer::fake_child_node_renderer::other_block;

#[test]
fn testEverything() {
    let url = "https://www.youtube.com/watch?v=dQw4w9WgXcQ";
    let parser = EmbedParser::new(url);

    let block = parser.get_block();
    assert!(block.is::<Embed>());
    assert_eq!(block.downcast::<Embed>().unwrap().get_url(), url);

    assert!(!parser.is_container());
    assert!(!parser.can_have_lazy_continuation_lines());
    assert!(!parser.can_contain(&other_block(false)));
}
