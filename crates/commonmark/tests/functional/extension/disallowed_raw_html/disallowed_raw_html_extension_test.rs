//! Upstream: league/commonmark tests/functional/Extension/DisallowedRawHtml/DisallowedRawHtmlExtensionTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::disallowed_raw_html::DisallowedRawHtmlExtension;
use php2rs_league_commonmark::share;

use crate::support::convert;

/// `convert($input)` with the CommonMark core and disallowed raw HTML
/// extensions.
fn converted(input: &str) -> String {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(DisallowedRawHtmlExtension))
        .unwrap();
    let converter = MarkdownConverter::new(environment);

    convert(&converter, input)
}

#[test]
fn testDisallowedRawHtmlExtensionWithSpecExample() {
    let input = "<strong> <title> <style> <em>\n\n<blockquote>\n  <xmp> is disallowed.  <XMP> is also disallowed.\n</blockquote>";

    let expected = "<p><strong> &lt;title> &lt;style> <em></p>\n<blockquote>\n  &lt;xmp> is disallowed.  &lt;XMP> is also disallowed.\n</blockquote>\n";

    assert_eq!(converted(input), expected);
}

/// A line containing only a disallowed tag name opens an HTML block, and the raw HTML from the
/// next block would then be parsed by the browser as that tag's attributes (GHSA-97jj-33gv-5xf9).
#[test]
fn testBareTagNameEndingAnHtmlBlock() {
    let input =
        "<div>\n<script\n\n<span src=\"/evil.js\">\n\n<iframe\n\n<span onload=\"alert(1)\">";

    let expected =
        "<div>\n&lt;script\n<span src=\"/evil.js\">\n&lt;iframe\n<span onload=\"alert(1)\">\n";

    assert_eq!(converted(input), expected);
}

#[test]
fn testIndividualHtmlTagsAsBlocks() {
    let input = "<title>My Cool Website</title>\n<textarea>\n  foo=bar\n</textarea>\n\n<style>* { display: none; </style>\n\n<xmp>Itallic font should be marked up using the <i> and </i> tags.</xmp>\n\n<iframe width=\"560\" height=\"315\" src=\"https://www.youtube.com/embed/dQw4w9WgXcQ\" frameborder=\"0\" allow=\"accelerometer; autoplay; encrypted-media; gyroscope; picture-in-picture\" allowfullscreen></iframe>\n\n<noembed><h1>Alternative content</h1></noembed>\n\n<noframes><h1>Alternative content</h1></noframes>\n\n<hr>\n<script type=\"application/javascript\">alert('XSS is fun!')</script>\n<plaintext>foo</plaintext>";

    let expected = "&lt;title>My Cool Website&lt;/title>\n&lt;textarea>\n  foo=bar\n&lt;/textarea>\n&lt;style>* { display: none; &lt;/style>\n<p>&lt;xmp>Itallic font should be marked up using the <i> and </i> tags.&lt;/xmp></p>\n&lt;iframe width=\"560\" height=\"315\" src=\"https://www.youtube.com/embed/dQw4w9WgXcQ\" frameborder=\"0\" allow=\"accelerometer; autoplay; encrypted-media; gyroscope; picture-in-picture\" allowfullscreen>&lt;/iframe>\n<p>&lt;noembed><h1>Alternative content</h1>&lt;/noembed></p>\n&lt;noframes><h1>Alternative content</h1>&lt;/noframes>\n<hr>\n&lt;script type=\"application/javascript\">alert('XSS is fun!')&lt;/script>\n&lt;plaintext>foo&lt;/plaintext>\n";

    assert_eq!(converted(input), expected);
}
