//! Upstream: league/commonmark tests/functional/MaximumNestingLevelTest.php

use crate::support::{common_mark_converter, convert};

#[test]
fn testThatWeCanHitTheLimit() {
    let converter = common_mark_converter(r#"{"max_nesting_level": 2}"#);

    let markdown = "> > Foo";
    let expected = "<blockquote>\n<blockquote>\n<p>Foo</p>\n</blockquote>\n</blockquote>\n";

    assert_eq!(expected, convert(&converter, markdown));
}

#[test]
fn testThatWeCannotExceedTheLimit() {
    let converter = common_mark_converter(r#"{"max_nesting_level": 2}"#);

    let markdown = "> > > > > > Foo";
    let expected = "<blockquote>\n<blockquote>\n<p>&gt; &gt; &gt; &gt; Foo</p>\n</blockquote>\n</blockquote>\n";

    assert_eq!(expected, convert(&converter, markdown));
}

#[test]
fn testLimitAppliesToBlocksStartedOnLaterLines() {
    let converter = common_mark_converter(r#"{"max_nesting_level": 3}"#);

    let markdown = "> - Foo\n>   > Bar\n> - > Baz\n\n> > > > Qux";
    let expected = "<blockquote>
<ul>
<li>Foo
&gt; Bar</li>
<li>&gt; Baz</li>
</ul>
</blockquote>
<blockquote>
<blockquote>
<blockquote>
<p>&gt; Qux</p>
</blockquote>
</blockquote>
</blockquote>
";

    assert_eq!(expected, convert(&converter, markdown));
}
