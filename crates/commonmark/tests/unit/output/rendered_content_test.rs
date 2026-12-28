//! Upstream: league/commonmark tests/unit/Output/RenderedContentTest.php

use php2rs_league_commonmark::node::block::Document;
use php2rs_league_commonmark::output::RenderedContent;

#[test]
fn testEverything() {
    let document = Document::node(None);
    let html = "<h1>Hello World!</h1>";
    let object = RenderedContent::new(document.clone(), html);

    assert!(object.get_document().ptr_eq(&document));
    assert_eq!(object.get_content(), html);
    assert_eq!(object.to_string(), html);
}
