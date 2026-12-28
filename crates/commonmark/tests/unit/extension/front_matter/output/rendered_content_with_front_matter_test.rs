//! Upstream: league/commonmark tests/unit/Extension/FrontMatter/Output/RenderedContentWithFrontMatterTest.php

use php2rs_league_commonmark::extension::front_matter::FrontMatterProviderInterface;
use php2rs_league_commonmark::extension::front_matter::output::RenderedContentWithFrontMatter;
use php2rs_league_commonmark::node::block::Document;

use crate::support::json;

#[test]
fn testConstructorAndGetters() {
    let document = Document::node(None);

    let output = RenderedContentWithFrontMatter::new(
        document.clone(),
        "<h1>Hello, World!</h1>",
        json(r#"{"foo": "bar"}"#),
    );

    assert!(output.get_document().ptr_eq(&document));
    assert_eq!(output.get_content(), "<h1>Hello, World!</h1>");
    assert_eq!(output.get_front_matter(), json(r#"{"foo": "bar"}"#));
}
