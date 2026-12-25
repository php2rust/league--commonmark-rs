//! Upstream: league/commonmark tests/unit/Util/HtmlFilterTest.php

use php2rs_league_commonmark::util::html_filter::{self, ALLOW, ESCAPE, STRIP};

use crate::support::assert_error;

#[test]
fn testFilterAllow() {
    let html = r#"This is a test of <script>alert("XSS")</script>"#;
    assert_eq!(html_filter::filter(html, ALLOW).unwrap(), html);
}

#[test]
fn testFilterStrip() {
    let html = r#"This is a test of <script>alert("XSS")</script>!"#;
    assert_eq!(html_filter::filter(html, STRIP).unwrap(), "");
}

#[test]
fn testFilterEscape() {
    let html = r#"This is a test of <script>alert("XSS")</script>"#;
    assert_eq!(
        html_filter::filter(html, ESCAPE).unwrap(),
        r#"This is a test of &lt;script&gt;alert("XSS")&lt;/script&gt;"#
    );
}

#[test]
fn testInvalidFilter() {
    assert_error(
        html_filter::filter("", "some-made-up-option"),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
