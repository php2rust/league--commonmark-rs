//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Node/Inline/AbstractWebResourceTest.php
//!
//! Rust has no anonymous subclass of `AbstractWebResource`; [`Link`] holds
//! the shared `$url` property, so the tests use a link with no label.

use php2rs_league_commonmark::extension::common_mark::node::inline::Link;

/// Tests the URL constructor parameter and `getUrl()`.
#[test]
fn testConstructorAndGetUrl() {
    let url = "https://www.example.com/foo";

    let element = Link::node(url, None, None).unwrap();

    assert_eq!(element.downcast::<Link>().unwrap().url, url);
}

/// Tests `setUrl()`.
#[test]
fn testSetUrl() {
    let url1 = "https://www.example.com/foo";
    let url2 = "https://www.example.com/bar";

    let element = Link::node(url1, None, None).unwrap();

    url2.clone_into(&mut element.downcast_mut::<Link>().unwrap().url);

    assert_eq!(element.downcast::<Link>().unwrap().url, url2);
}
