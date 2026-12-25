//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Node/Block/IndentedCodeTest.php

use php2rs_league_commonmark::extension::common_mark::node::block::IndentedCode;
use php2rs_league_commonmark::node::Node;

#[test]
fn testGetAndSetLiteral() {
    let indented_code = Node::new(IndentedCode::default());
    indented_code.set_literal("foo".to_owned());

    assert_eq!(indented_code.literal().as_deref(), Some("foo"));
}
