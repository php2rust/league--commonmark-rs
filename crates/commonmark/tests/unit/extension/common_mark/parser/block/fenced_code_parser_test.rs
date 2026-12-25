//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Parser/Block/FencedCodeParserTest.php

use crate::support::{common_mark_converter, convert};

#[test]
fn testContainerPrefixesAndPotentialClosers() {
    let markdown = "> ~~~\n> one\n> ~~~\n\n~~~\na\0b\n~~\n  ~~~\n";

    assert_eq!(
        convert(&common_mark_converter("{}"), markdown),
        "<blockquote>\n<pre><code>one\n</code></pre>\n</blockquote>\n<pre><code>a\u{fffd}b\n~~\n</code></pre>\n"
    );
}
