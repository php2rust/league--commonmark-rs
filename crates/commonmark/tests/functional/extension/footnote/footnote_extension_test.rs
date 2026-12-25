//! Upstream: league/commonmark tests/functional/Extension/Footnote/FootnoteExtensionTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::footnote::FootnoteExtension;
use php2rs_league_commonmark::share;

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
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"fn:note1\" role=\"doc-endnote\"><p>There&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:note1\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
            "[]",
        ),
        (
            "Here[^note1]\n\n[^note1]: There",
            "<p>Here<sup id=\"customfnref:note1\"><a class=\"footnote-ref\" href=\"#customfn:note1\" role=\"doc-noteref\">1</a></sup></p>
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"customfn:note1\" role=\"doc-endnote\"><p>There&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#customfnref:note1\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
            r#"{"ref_id_prefix": "customfnref:", "footnote_id_prefix": "customfn:"}"#,
        ),
        // The configured prefixes are emitted verbatim in the ids, so the
        // links must use them verbatim too
        (
            "Here[^note1]\n\n[^note1]: There",
            "<p>Here<sup id=\"Fnref:note1\"><a class=\"footnote-ref\" href=\"#Fn:note1\" role=\"doc-noteref\">1</a></sup></p>
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"Fn:note1\" role=\"doc-endnote\"><p>There&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#Fnref:note1\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
            r#"{"ref_id_prefix": "Fnref:", "footnote_id_prefix": "Fn:"}"#,
        ),
        // Labels are still lowercased on both halves of each link
        (
            "Here[^Note1]\n\n[^Note1]: There",
            "<p>Here<sup id=\"fnref:note1\"><a class=\"footnote-ref\" href=\"#fn:note1\" role=\"doc-noteref\">1</a></sup></p>
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"fn:note1\" role=\"doc-endnote\"><p>There&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:note1\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
            "[]",
        ),
        // Only the first definition of a label is used, and the others are
        // removed
        (
            "Here[^note1]\n\n[^note1]: First\n\n[^note1]: Second",
            "<p>Here<sup id=\"fnref:note1\"><a class=\"footnote-ref\" href=\"#fn:note1\" role=\"doc-noteref\">1</a></sup></p>
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"fn:note1\" role=\"doc-endnote\"><p>First&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:note1\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
            "[]",
        ),
        // Labels are not key paths, so one label being a prefix of another
        // is harmless
        (
            "[^a] and [^a.b]\n\n[^a]: note a\n\n[^a.b]: note ab",
            "<p><sup id=\"fnref:a\"><a class=\"footnote-ref\" href=\"#fn:a\" role=\"doc-noteref\">1</a></sup> and <sup id=\"fnref:a.b\"><a class=\"footnote-ref\" href=\"#fn:a.b\" role=\"doc-noteref\">2</a></sup></p>
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"fn:a\" role=\"doc-endnote\"><p>note a&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:a\" role=\"doc-backlink\">↩</a></p></li>
<li class=\"footnote\" id=\"fn:a.b\" role=\"doc-endnote\"><p>note ab&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:a.b\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
            "[]",
        ),
        // "." and "/" are interchangeable key path delimiters, so these
        // must stay distinct
        (
            "[^a.b] and [^a/b]\n\n[^a.b]: dot\n\n[^a/b]: slash",
            "<p><sup id=\"fnref:a.b\"><a class=\"footnote-ref\" href=\"#fn:a.b\" role=\"doc-noteref\">1</a></sup> and <sup id=\"fnref:a/b\"><a class=\"footnote-ref\" href=\"#fn:a/b\" role=\"doc-noteref\">2</a></sup></p>
<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"fn:a.b\" role=\"doc-endnote\"><p>dot&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:a.b\" role=\"doc-backlink\">↩</a></p></li>
<li class=\"footnote\" id=\"fn:a/b\" role=\"doc-endnote\"><p>slash&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:a/b\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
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
            "<p>Here<sup id=\"fnref:note1\"><a class=\"custom-ref\" href=\"#fn:note1\" role=\"doc-noteref\">1</a></sup></p>\n<div class=\"custom-notes\" role=\"doc-endnotes\"><ol><li class=\"custom-footnote\" id=\"fn:note1\" role=\"doc-endnote\"><p>There&nbsp;<a class=\"custom-backref\" rev=\"footnote\" href=\"#fnref:note1\" role=\"doc-backlink\">↩ 🦄️ &lt;3 You</a></p></li></ol></div>",
        ),
        (
            "_Here_[^note1]\n\n[^note1]: **There**",
            "<p><em>Here</em><sup id=\"fnref:note1\"><a class=\"custom-ref\" href=\"#fn:note1\" role=\"doc-noteref\">1</a></sup></p>\n<div class=\"custom-notes\" role=\"doc-endnotes\"><ol><li class=\"custom-footnote\" id=\"fn:note1\" role=\"doc-endnote\"><p><strong>There</strong>&nbsp;<a class=\"custom-backref\" rev=\"footnote\" href=\"#fnref:note1\" role=\"doc-backlink\">↩ 🦄️ &lt;3 You</a></p></li></ol></div>",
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
    let expected = "<p>Here<sup id=\"fnref:note1\"><a class=\"footnote-ref\" href=\"#fn:note1\" role=\"doc-noteref\">1</a></sup></p>\n<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"fn:note1\" role=\"doc-endnote\"><p>There&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:note1\" role=\"doc-backlink\" /></p></li></ol></div>";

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
