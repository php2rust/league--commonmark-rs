//! Upstream: league/commonmark tests/unit/Util/Html5EntityDecoderTest.php

use php2rs_league_commonmark::util::html5_entity_decoder::{
    Html5EntityDecoder, html_entity_decode_html5,
};
use rstest::rstest;

use crate::support::read_data;

#[rstest]
#[case("&copy;", "©")]
#[case("&copy", "&copy")]
#[case("&MadeUpEntity;", "&MadeUpEntity;")]
#[case("&#35;", "#")]
#[case("&AElig;", "Æ")]
#[case("&Dcaron;", "Ď")]
fn testEntityToChar(#[case] entity: &str, #[case] decoded: &str) {
    assert_eq!(Html5EntityDecoder::decode(entity), decoded);
}

#[rstest]
#[case("&#0;", "\u{FFFD}")]
#[case("&#x0;", "\u{FFFD}")]
#[case("&#48;", "0")]
#[case("&#xD7FF;", "\u{D7FF}")]
#[case("&#xD800;", "\u{FFFD}")]
#[case("&#55296;", "\u{FFFD}")]
#[case("&#xDBFF;", "\u{FFFD}")]
#[case("&#xDC00;", "\u{FFFD}")]
#[case("&#xDFFF;", "\u{FFFD}")]
#[case("&#57344;", "\u{E000}")]
#[case("&#x1F600;", "\u{1F600}")]
#[case("&#x2FFFF;", "\u{2FFFF}")]
#[case("&#x30000;", "\u{30000}")]
#[case("&#xE0041;", "\u{E0041}")]
#[case("&#1114111;", "\u{10FFFF}")]
#[case("&#x10FFFF;", "\u{10FFFF}")]
#[case("&#x110000;", "\u{FFFD}")]
#[case("&#9999999;", "\u{FFFD}")]
#[case("&#x1000000000000F000;", "\u{FFFD}")]
fn testNumericReferences(#[case] entity: &str, #[case] decoded: &str) {
    assert_eq!(Html5EntityDecoder::decode(entity), decoded);
}

/// Upstream checks PHP's `html_entity_decode(.., ENT_QUOTES | ENT_HTML5)`
/// against the WHATWG `entities.json`; this port checks its stand-in for
/// it. Only the references with a trailing `;` count.
#[test]
fn testAllHtml5EntityReferences() {
    let data: serde_json::Value =
        serde_json::from_str(&read_data("unit/util/entities.json")).unwrap();
    let failures: Vec<String> = data
        .as_object()
        .unwrap()
        .iter()
        .filter(|(entity, _)| entity.ends_with(';'))
        .filter(|(entity, info)| {
            html_entity_decode_html5(entity) != info["characters"].as_str().unwrap()
        })
        .map(|(entity, _)| entity.clone())
        .collect();
    assert_eq!(failures, Vec::<String>::new());
}
