//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Parser/Block/IndentedCodeParserTest.php

use php2rs_league_commonmark::extension::common_mark::node::block::IndentedCode;

use crate::support::common_mark_converter;

#[test]
fn testMixedIndentationAndFollowingParagraph() {
    let result = common_mark_converter("{}")
        .convert("    first\n    second\n\n  \tthird\n\nnext")
        .unwrap();

    let block = result.get_document().first_child().unwrap();
    assert!(block.is::<IndentedCode>());
    assert_eq!(block.end_line(), Some(4));
    assert_eq!(
        result.to_string(),
        "<pre><code>first\nsecond\n\nthird\n</code></pre>\n<p>next</p>\n"
    );
}
