//! Upstream: league/commonmark tests/functional/Extension/Footnote/FootnoteExtensionTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::{Aware, Environment, ExtensionInterface};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::attributes::AttributesExtension;
use php2rs_league_commonmark::extension::autolink::AutolinkExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::common_mark::node::inline::Link;
use php2rs_league_commonmark::extension::description_list::DescriptionListExtension;
use php2rs_league_commonmark::extension::footnote::FootnoteExtension;
use php2rs_league_commonmark::extension::footnote::node::FOOTNOTE;
use php2rs_league_commonmark::extension::smart_punct::SmartPunctExtension;
use php2rs_league_commonmark::extension::strikethrough::StrikethroughExtension;
use php2rs_league_commonmark::node::query::Query;
use php2rs_league_commonmark::parser::inline::{InlineParserInterface, InlineParserMatch};
use php2rs_league_commonmark::parser::inline_parser_context::InlineParserContext;
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParser;
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::util::preg;
use rstest::rstest;

use crate::support::{convert, json, trim};

/// A converter with the CommonMark and footnote extensions and the
/// `footnote` options (JSON).
fn converter(footnote_config: &str) -> MarkdownConverter {
    let mut config = PhpArray::new();
    config.insert("footnote", json(footnote_config));
    let environment = Environment::new(&config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(FootnoteExtension)).unwrap();
    MarkdownConverter::new(environment)
}

#[test]
fn testFootnote() {
    // dataForIntegrationTest()
    let cases: [(&str, &str, &str); 7] = [
        (
            "Here[^note1]\n\n[^note1]: There",
            "<p>Here<sup id=\"fnref:note1\"><a class=\"footnote-ref\" href=\"#fn:note1\" role=\"doc-noteref\">1</a></sup></p>
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"fn:note1\"><p>There&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:note1\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
            "[]",
        ),
        (
            "Here[^note1]\n\n[^note1]: There",
            "<p>Here<sup id=\"customfnref:note1\"><a class=\"footnote-ref\" href=\"#customfn:note1\" role=\"doc-noteref\">1</a></sup></p>
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"customfn:note1\"><p>There&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#customfnref:note1\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
            r#"{"ref_id_prefix": "customfnref:", "footnote_id_prefix": "customfn:"}"#,
        ),
        // The configured prefixes are emitted verbatim in the ids, so the
        // links must use them verbatim too
        (
            "Here[^note1]\n\n[^note1]: There",
            "<p>Here<sup id=\"Fnref:note1\"><a class=\"footnote-ref\" href=\"#Fn:note1\" role=\"doc-noteref\">1</a></sup></p>
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"Fn:note1\"><p>There&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#Fnref:note1\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
            r#"{"ref_id_prefix": "Fnref:", "footnote_id_prefix": "Fn:"}"#,
        ),
        // Labels are still lowercased on both halves of each link
        (
            "Here[^Note1]\n\n[^Note1]: There",
            "<p>Here<sup id=\"fnref:note1\"><a class=\"footnote-ref\" href=\"#fn:note1\" role=\"doc-noteref\">1</a></sup></p>
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"fn:note1\"><p>There&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:note1\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
            "[]",
        ),
        // Only the first definition of a label is used, and the others are
        // removed
        (
            "Here[^note1]\n\n[^note1]: First\n\n[^note1]: Second",
            "<p>Here<sup id=\"fnref:note1\"><a class=\"footnote-ref\" href=\"#fn:note1\" role=\"doc-noteref\">1</a></sup></p>
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"fn:note1\"><p>First&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:note1\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
            "[]",
        ),
        // Labels are not key paths, so one label being a prefix of another
        // is harmless
        (
            "[^a] and [^a.b]\n\n[^a]: note a\n\n[^a.b]: note ab",
            "<p><sup id=\"fnref:a\"><a class=\"footnote-ref\" href=\"#fn:a\" role=\"doc-noteref\">1</a></sup> and <sup id=\"fnref:a.b\"><a class=\"footnote-ref\" href=\"#fn:a.b\" role=\"doc-noteref\">2</a></sup></p>
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"fn:a\"><p>note a&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:a\" role=\"doc-backlink\">↩</a></p></li>
<li class=\"footnote\" id=\"fn:a.b\"><p>note ab&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:a.b\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
            "[]",
        ),
        // "." and "/" are interchangeable key path delimiters, so these
        // must stay distinct
        (
            "[^a.b] and [^a/b]\n\n[^a.b]: dot\n\n[^a/b]: slash",
            "<p><sup id=\"fnref:a.b\"><a class=\"footnote-ref\" href=\"#fn:a.b\" role=\"doc-noteref\">1</a></sup> and <sup id=\"fnref:a/b\"><a class=\"footnote-ref\" href=\"#fn:a/b\" role=\"doc-noteref\">2</a></sup></p>
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"fn:a.b\"><p>dot&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:a.b\" role=\"doc-backlink\">↩</a></p></li>
<li class=\"footnote\" id=\"fn:a/b\"><p>slash&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:a/b\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
            "[]",
        ),
    ];

    for (string, expected, config) in cases {
        let html = convert(&converter(config), string);

        assert_eq!(trim(&html), expected, "{string}");
    }
}

#[test]
fn testFootnotesWithCustomOptions() {
    let config = r#"{
        "backref_class": "custom-backref",
        "backref_symbol": "↩ 🦄️ <3 You",
        "container_add_hr": false,
        "container_class": "custom-notes",
        "enable_inline_footnotes": false,
        "ref_class": "custom-ref",
        "ref_id_prefix": "fnref:",
        "footnote_class": "custom-footnote",
        "footnote_id_prefix": "fn:"
    }"#;

    // dataProviderForTestFootnotesWithCustomOptions()
    let cases = [
        (
            "Here[^note1]\n\n[^note1]: There",
            "<p>Here<sup id=\"fnref:note1\"><a class=\"custom-ref\" href=\"#fn:note1\" role=\"doc-noteref\">1</a></sup></p>\n<div class=\"custom-notes\" role=\"doc-endnotes\"><ol><li class=\"custom-footnote\" id=\"fn:note1\"><p>There&nbsp;<a class=\"custom-backref\" rev=\"footnote\" href=\"#fnref:note1\" role=\"doc-backlink\">↩ 🦄️ &lt;3 You</a></p></li></ol></div>",
        ),
        (
            "_Here_[^note1]\n\n[^note1]: **There**",
            "<p><em>Here</em><sup id=\"fnref:note1\"><a class=\"custom-ref\" href=\"#fn:note1\" role=\"doc-noteref\">1</a></sup></p>\n<div class=\"custom-notes\" role=\"doc-endnotes\"><ol><li class=\"custom-footnote\" id=\"fn:note1\"><p><strong>There</strong>&nbsp;<a class=\"custom-backref\" rev=\"footnote\" href=\"#fnref:note1\" role=\"doc-backlink\">↩ 🦄️ &lt;3 You</a></p></li></ol></div>",
        ),
        (
            "Disabled inline notes^[note1]",
            "<p>Disabled inline notes^[note1]</p>",
        ),
    ];

    for (input, expected) in cases {
        let html = convert(&converter(config), input);

        assert_eq!(trim(&html), expected, "{input}");
    }
}

#[test]
fn testFootnotesWithEmptySymbol() {
    let converter = converter(r#"{"backref_symbol": ""}"#);

    let input = "Here[^note1]\n\n[^note1]: There";
    let expected = "<p>Here<sup id=\"fnref:note1\"><a class=\"footnote-ref\" href=\"#fn:note1\" role=\"doc-noteref\">1</a></sup></p>\n<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"fn:note1\"><p>There&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:note1\" role=\"doc-backlink\"></a></p></li></ol></div>";

    assert_eq!(trim(&convert(&converter, input)), expected);
}

#[test]
fn testRepeatedCaseVariantReferencesGetDistinctSuffixes() {
    let html = convert(
        &converter("[]"),
        "A[^A] B[^A] C[^a] D[^a]\n\n[^A]: Upper\n\n[^a]: Lower",
    );

    assert_eq!(html.matches("id=\"fnref:a__2\"").count(), 1, "{html}");
    assert_eq!(html.matches("id=\"fnref:a__3\"").count(), 1, "{html}");
}

/// `dataForTestCodeSpansBindMoreTightlyThanFootnotes()`: the name, the
/// input, the paragraph and the note.
const CODE_SPANS_BIND_MORE_TIGHTLY: &[(&str, &str, &str, Option<&str>)] = &[
    (
        "reference closes inside code",
        "[^`x] <b> `\n\n[^`x]: note",
        "<p>[^<code>x] &lt;b&gt; </code></p>",
        None,
    ),
    (
        "multibyte reference closes inside code",
        "é[^é`é] <b> `\n\n[^é`é]: note",
        "<p>é[^é<code>é] &lt;b&gt; </code></p>",
        None,
    ),
    (
        "later code span in reference holds the bracket",
        "[^`a`b``c] <b> ``\n\n[^`a`b``c]: note",
        "<p>[^<code>a</code>b<code>c] &lt;b&gt; </code></p>",
        None,
    ),
    (
        "reference containing a whole code span",
        "a[^`b`] c\n\n[^`b`]: note",
        "<p>a(ref) c</p>",
        Some("note"),
    ),
    (
        "code span in a reference in a different letter case",
        "a[^`B`] c\n\n[^`b`]: note",
        "<p>a(ref) c</p>",
        Some("note"),
    ),
    (
        "reference closes inside code with a later bracket",
        "[^`x] <b> ` ]\n\n[^`x]: note",
        "<p>[^<code>x] &lt;b&gt; </code> ]</p>",
        None,
    ),
    (
        "reference in a different letter case closes inside code",
        "[^`X] <b> `\n\n[^`x]: note",
        "<p>[^<code>X] &lt;b&gt; </code></p>",
        None,
    ),
    (
        "reference with an unclosed backtick",
        "a[^`b] c\n\n[^`b]: note",
        "<p>a(ref) c</p>",
        Some("note"),
    ),
    (
        "reference with an escaped backtick",
        "a[^\\`b] c`\n\n[^\\`b]: note",
        "<p>a(ref) c`</p>",
        Some("note"),
    ),
    (
        "inline note closes inside code",
        "a^[b `c] <b> `",
        "<p>a^[b <code>c] &lt;b&gt; </code></p>",
        None,
    ),
    (
        "inline note continues after code",
        "a^[b `c] <b> ` d] e",
        "<p>a(ref) e</p>",
        Some("b `c] &lt;b&gt; ` d"),
    ),
    (
        "multibyte inline note continues after code",
        "é^[é `é] <b> ` é] é",
        "<p>é(ref) é</p>",
        Some("é `é] &lt;b&gt; ` é"),
    ),
    (
        "opening bracket in code is not part of a pair",
        "a^[b `[` [c] d] e",
        "<p>a(ref) e</p>",
        Some("b `[` [c] d"),
    ),
    (
        "unpaired bracket followed by code",
        "a^[b [c `d] <b>` e] f",
        "<p>a(ref) f</p>",
        Some("b [c `d] &lt;b&gt;` e"),
    ),
    (
        "inline note with an unclosed backtick",
        "a^[b `c] d",
        "<p>a(ref) d</p>",
        Some("b `c"),
    ),
    (
        "inline note with an escaped backtick",
        "a^[b \\`c] d`",
        "<p>a(ref) d`</p>",
        Some("b \\`c"),
    ),
    (
        "backtick in an autolink",
        "a^[b <http://c/`d>] `e`",
        "<p>a(ref) <code>e</code></p>",
        Some("b &lt;http://c/`d&gt;"),
    ),
    (
        "backtick in an email autolink",
        "a^[b <c`d@e.f>] `g`",
        "<p>a(ref) <code>g</code></p>",
        Some("b &lt;c`d@e.f&gt;"),
    ),
    (
        "backtick in an HTML tag",
        "a^[b <i title=\"`\">c</i>] `d`",
        "<p>a(ref) <code>d</code></p>",
        Some("b &lt;i title=&quot;`&quot;&gt;c&lt;/i&gt;"),
    ),
    (
        "backtick in a link destination",
        "a^[b [c](/d`e) f] `g`",
        "<p>a(ref) <code>g</code></p>",
        Some("b [c](/d`e) f"),
    ),
    (
        "backtick in a link title",
        "a^[b [c](/d \"`\") f] `g`",
        "<p>a(ref) <code>g</code></p>",
        Some("b [c](/d &quot;`&quot;) f"),
    ),
    (
        "backtick in an autolink in a reference",
        "a[^<http://b/`c>] `d`\n\n[^<http://b/`c>]: note",
        "<p>a(ref) <code>d</code></p>",
        Some("note"),
    ),
    (
        "closing bracket in an autolink in a reference",
        "a[^<http://b]c>] d\n\n[^<http://b]: note",
        "<p>a[^<a href=\"http://b%5Dc\">http://b]c</a>] d</p>",
        None,
    ),
    (
        "closing bracket in an autolink",
        "a^[b <http://c/]d> e] f",
        "<p>a(ref) f</p>",
        Some("b &lt;http://c/]d&gt; e"),
    ),
    (
        "closing bracket in an HTML tag",
        "a^[b <i title=\"]\">c</i>] d",
        "<p>a(ref) d</p>",
        Some("b &lt;i title=&quot;]&quot;&gt;c&lt;/i&gt;"),
    ),
    (
        "code span after a backtick in an HTML tag",
        "a^[b <i title=\"`\"> `] <b>` c",
        "<p>a^[b <i title=\"`\"> <code>] &lt;b&gt;</code> c</p>",
        None,
    ),
    (
        "backtick in an HTML tag before a later note",
        "^[ <i title=\"`\"> [a], ^[b] `c`",
        "<p>(ref), (ref) <code>c</code></p>",
        Some("b"),
    ),
    (
        "code span that an earlier note was scanned past",
        "^[[] [a](/b``)^[c ``[d] <b>`` e",
        "<p>(ref) <a href=\"/b%60%60\">a</a>^[c <code>[d] &lt;b&gt;</code> e</p>",
        Some("["),
    ),
    (
        "bracket pair in a note that an earlier note was scanned past",
        "a^[b [c](`d) e `^[f [g] h] i` j",
        "<p>a(ref)(<code>d) e </code>(ref) i` j</p>",
        Some("f [g] h"),
    ),
    (
        "inline note after an escaped one",
        "\\^[a ^[b] c",
        "<p>^[a (ref) c</p>",
        Some("b"),
    ),
    (
        "inline note after one inside code",
        "`^[a` ^[b] c",
        "<p><code>^[a</code> (ref) c</p>",
        Some("b"),
    ),
];

/// `preg_replace('/<sup.*?<\/sup>/', '(ref)', $html)`.
fn replace_references(html: &str) -> String {
    preg::replace(r"/<sup.*?<\/sup>/", "(ref)", html).unwrap()
}

fn with_extension(extension: impl ExtensionInterface + 'static) -> MarkdownConverter {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(FootnoteExtension)).unwrap();
    environment.add_extension(share(extension)).unwrap();
    MarkdownConverter::new(environment)
}

#[test]
fn testCodeSpansBindMoreTightlyThanFootnotes() {
    for (name, input, expected_paragraph, expected_note) in CODE_SPANS_BIND_MORE_TIGHTLY {
        let html = replace_references(&convert(&converter("[]"), input));

        assert_eq!(html.lines().next(), Some(*expected_paragraph), "{name}");
        match expected_note {
            None => assert!(!html.contains("class=\"footnotes\""), "{name}: {html}"),
            Some(note) => assert!(
                html.contains(&format!("<p>{note}&nbsp;<a class=\"footnote-backref\"")),
                "{name}: {html}"
            ),
        }
    }
}

#[test]
fn testTransparentDelimitersAroundCodeSpansAndFootnotes() {
    let html = replace_references(&convert(
        &with_extension(StrikethroughExtension),
        "a**~~b^[c `~~]**` d] `~~**` e~~**f",
    ));

    assert!(
        html.starts_with("<p>a<strong><del>b(ref) <code>~~**</code> e</del></strong>f</p>\n"),
        "{html}"
    );
}

#[test]
fn testAutolinkedUrlAfterFootnoteInLinkText() {
    let html = replace_references(&convert(
        &with_extension(AutolinkExtension),
        "[a^[b `]` c] http://example.com/?d=e](/f)",
    ));

    assert!(
        html.starts_with("<p><a href=\"/f\">a(ref) http://example.com/?d=e</a></p>\n"),
        "{html}"
    );
}

#[rstest]
#[case::path(
    "See http://a.b/c[^1]",
    "<p>See <a href=\"http://a.b/c\">http://a.b/c</a>(ref)</p>"
)]
#[case::query(
    "See http://a.b/?c=1[^1].",
    "<p>See <a href=\"http://a.b/?c=1\">http://a.b/?c=1</a>(ref).</p>"
)]
#[case::query_with_brackets(
    "See http://a.b/?c[]=1&d[e]=2[^1]",
    "<p>See <a href=\"http://a.b/?c[]=1&amp;d[e]=2\">http://a.b/?c[]=1&amp;d[e]=2</a>(ref)</p>"
)]
#[case::www(
    "www.a.b/?c=1[^1]",
    "<p><a href=\"http://www.a.b/?c=1\">www.a.b/?c=1</a>(ref)</p>"
)]
#[case::after_non_ascii_text(
    "请看http://a.b/?c=1[^1]",
    "<p>请看<a href=\"http://a.b/?c=1\">http://a.b/?c=1</a>(ref)</p>"
)]
#[case::two_footnotes(
    "http://a.b/?c=1[^1][^2]",
    "<p><a href=\"http://a.b/?c=1\">http://a.b/?c=1</a>(ref)(ref)</p>"
)]
#[case::two_urls(
    "http://a.b/?c=1[^1] http://a.b/?c=2[^2]",
    "<p><a href=\"http://a.b/?c=1\">http://a.b/?c=1</a>(ref) <a href=\"http://a.b/?c=2\">http://a.b/?c=2</a>(ref)</p>"
)]
#[case::link_text(
    "[see http://a.b/?c=1[^1]](/u)",
    "<p><a href=\"/u\">see http://a.b/?c=1(ref)</a></p>"
)]
#[case::link_text_query_with_brackets(
    "[see http://a.b/?c[d]=1[^1]](/u)",
    "<p><a href=\"/u\">see http://a.b/?c[d]=1(ref)</a></p>"
)]
#[case::unmatched_bracket(
    "[see http://a.b/?c=1[^1]",
    "<p>[see <a href=\"http://a.b/?c=1\">http://a.b/?c=1</a>(ref)</p>"
)]
fn testFootnoteAfterAutolinkedUrl(#[case] string: &str, #[case] expected: &str) {
    let html = replace_references(&convert(
        &with_extension(AutolinkExtension),
        &format!("{string}\n\n[^1]: first\n\n[^2]: second"),
    ));

    assert!(
        html.starts_with(&format!("{expected}\n<div class=\"footnotes\"")),
        "{html}"
    );
    assert!(html.contains("first"), "{html}");
}

#[test]
fn testApostropheAfterFootnote() {
    let html = replace_references(&convert(
        &with_extension(SmartPunctExtension),
        "a^[b `]` c]'s d' e",
    ));

    assert!(html.starts_with("<p>a(ref)’s d’ e</p>\n"), "{html}");
}

#[test]
fn testScannedBracketsAreNotReusedInLaterParagraphs() {
    let html = replace_references(&convert(
        &converter("[]"),
        "^[a <b title=\"]\">x] y\n\n^[a <b> `c] d` e] f",
    ));

    assert!(
        html.starts_with("<p>(ref) y</p>\n<p>(ref) f</p>\n"),
        "{html}"
    );
}

/// Upstream lowers `pcre.backtrack_limit` for this; the limit of this port's
/// engine cannot be set.
#[test]
fn testCodeSpanAfterVeryLongReferenceLabel() {
    let html = convert(
        &converter("[]"),
        &format!("[^{}`x] <b> `", "\\a".repeat(20000)),
    );

    assert!(!html.contains("<b>"));
}

#[rstest]
#[case::blank_line_before_the_next_item(
    "- a\n- [^1]: n\n\n- b\n",
    "<ul>\n<li>\n<p>a</p>\n</li>\n<li></li>\n<li>\n<p>b</p>\n</li>\n</ul>\n"
)]
#[case::blank_line_before_the_next_block_of_the_item(
    "- [^1]: n\n\n  b\n",
    "<ul>\n<li>\n<p>b</p>\n</li>\n</ul>\n"
)]
#[case::blank_line_after_an_empty_footnote(
    "- [^1]:\n\n- b\n",
    "<ul>\n<li></li>\n<li>\n<p>b</p>\n</li>\n</ul>\n"
)]
#[case::blank_line_after_a_footnote_ending_with_a_list(
    "- [^1]: n\n\n      - x\n\n- b\n",
    "<ul>\n<li></li>\n<li>\n<p>b</p>\n</li>\n</ul>\n"
)]
#[case::blank_line_after_a_footnote_in_a_footnote(
    "- [^1]: [^2]: m\n\n- b\n",
    "<ul>\n<li></li>\n<li>\n<p>b</p>\n</li>\n</ul>\n"
)]
#[case::blank_line_after_a_footnote_in_a_nested_list(
    "- a\n  - [^1]: n\n\n- c\n",
    "<ul>\n<li>\n<p>a</p>\n<ul>\n<li></li>\n</ul>\n</li>\n<li>\n<p>c</p>\n</li>\n</ul>\n"
)]
#[case::blank_line_before_the_next_block_of_a_description(
    "T\n: [^1]: n\n\n  b\n",
    "<dl>\n<dt>T</dt>\n<dd><p>b</p></dd>\n</dl>\n"
)]
#[case::no_blank_line(
    "- a\n- [^1]: n\n- b\n",
    "<ul>\n<li>a</li>\n<li></li>\n<li>b</li>\n</ul>\n"
)]
#[case::no_blank_line_after_a_lazy_continuation_line(
    "- [^1]: n\nlazy\n- b\n",
    "<ul>\n<li></li>\n<li>b</li>\n</ul>\n"
)]
#[case::blank_line_inside_the_footnote_only(
    "- [^1]: n\n\n      m\n- b\n",
    "<ul>\n<li></li>\n<li>b</li>\n</ul>\n"
)]
#[case::blank_line_after_the_last_item(
    "- a\n- [^1]: n\n\n",
    "<ul>\n<li>a</li>\n<li></li>\n</ul>\n"
)]
fn testBlankLineAfterFootnoteMakesListLoose(#[case] input: &str, #[case] expected_list: &str) {
    assert_eq!(
        convert(&with_extension(DescriptionListExtension), input),
        expected_list
    );
}

#[rstest]
#[case::one_line("[^1]: a", 3)]
#[case::trailing_blank_lines("[^1]: a\n\n\n", 3)]
#[case::followed_by_another_block("[^1]: a\n\n# b\n", 3)]
#[case::several_paragraphs("[^1]: a\n\n    b\n    c\n\n", 6)]
#[case::nested_blocks("[^1]: a\n\n    > - b\n    > - c\n\nd\n", 6)]
#[case::empty("[^1]:\n\nb\n", 3)]
fn testFootnoteLineRange(#[case] definition: &str, #[case] expected_end_line: i64) {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(FootnoteExtension)).unwrap();

    let document = MarkdownParser::new(environment)
        .parse(format!("Here[^1]\n\n{definition}").as_bytes())
        .unwrap();
    let footnote = Query::new()
        .r#where(vec![Query::r#type(FOOTNOTE)])
        .find_one(&document)
        .unwrap();

    assert_eq!(footnote.start_line(), Some(3));
    assert_eq!(footnote.end_line(), Some(expected_end_line));
}

#[test]
fn testImageWithBracketInAttributesIsNotTakenForFootnote() {
    let html = convert(
        &with_extension(AttributesExtension),
        "![^{title=\"]\"}](/img.png)",
    );

    assert_eq!(trim(&html), "<p><img src=\"/img.png\" alt=\"^\" /></p>");
}

/// The anonymous image parser of the test.
#[derive(Debug)]
struct SizedImageParser;

impl Aware for SizedImageParser {}

impl InlineParserInterface for SizedImageParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::regex(r"!\[([^\]]*)\]\((\S+) =\d+x\d+\)")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let length = inline_context.get_full_match_length();
        inline_context.get_cursor().advance_by(length, false);
        let [alt, url] = inline_context.get_sub_matches() else {
            panic!("{:?}", inline_context.get_matches());
        };
        let image = Link::image(url.as_str(), Some(alt), None)?;
        inline_context.get_container().append_child(&image)?;

        Ok(true)
    }
}

#[test]
fn testOtherParsersCanHandleImagesFirst() {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(FootnoteExtension)).unwrap();
    environment
        .add_inline_parser(share(SizedImageParser), 20)
        .unwrap();

    let html = convert(
        &MarkdownConverter::new(environment),
        "![^_^](/img.png =10x20)",
    );

    assert_eq!(trim(&html), "<p><img src=\"/img.png\" alt=\"^_^\" /></p>");
}
