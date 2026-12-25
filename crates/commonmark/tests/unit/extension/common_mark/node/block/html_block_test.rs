//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Node/Block/HtmlBlockTest.php

use php2rs_league_commonmark::extension::common_mark::node::block::html_block::{
    HtmlBlock, TYPE_3, TYPE_4, TYPE_6_BLOCK_ELEMENT,
};
use php2rs_league_commonmark::node::Node;

#[test]
fn testConstructor() {
    let html_block = HtmlBlock::new(TYPE_3);
    assert_eq!(html_block.r#type, TYPE_3);
}

#[test]
fn testGetSetType() {
    let mut html_block = HtmlBlock::new(TYPE_3);
    html_block.r#type = TYPE_4;
    assert_eq!(html_block.r#type, TYPE_4);
}

#[test]
fn testGetAndSetLiteral() {
    let html_block = Node::new(HtmlBlock::new(TYPE_6_BLOCK_ELEMENT));
    html_block.set_literal("<marquee>foo</marquee>".to_owned());

    assert_eq!(
        html_block.literal().as_deref(),
        Some("<marquee>foo</marquee>")
    );
}
