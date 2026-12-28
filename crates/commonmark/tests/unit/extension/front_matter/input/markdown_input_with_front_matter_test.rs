//! Upstream: league/commonmark tests/unit/Extension/FrontMatter/Input/MarkdownInputWithFrontMatterTest.php

use php2rs_league_commonmark::extension::front_matter::FrontMatterProviderInterface;
use php2rs_league_commonmark::extension::front_matter::input::MarkdownInputWithFrontMatter;

use crate::support::json;

#[test]
fn testConstructorAndGetters() {
    let input =
        MarkdownInputWithFrontMatter::new("this\nis\na\ntest\n", 3, json(r#"{"foo": "bar"}"#))
            .unwrap();

    assert_eq!(input.get_content(), "this\nis\na\ntest\n");

    let lines = input.get_lines();
    assert_eq!(lines, vec![(4, "this"), (5, "is"), (6, "a"), (7, "test")]);

    assert_eq!(input.get_front_matter(), json(r#"{"foo": "bar"}"#));
}
