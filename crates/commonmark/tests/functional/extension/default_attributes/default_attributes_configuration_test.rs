//! Upstream: league/commonmark tests/functional/Extension/DefaultAttributes/DefaultAttributesConfigurationTest.php

use php2rs_compatibility_tools::regex::preg_quote;
use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::config::Configuration;
use php2rs_league_commonmark::environment::ExtensionInterface;
use php2rs_league_commonmark::extension::common_mark::node::inline::LINK;
use php2rs_league_commonmark::extension::default_attributes::DefaultAttributesExtension;
use php2rs_league_commonmark::node::block::PARAGRAPH;
use php2rs_league_commonmark::util::preg;

use crate::support::{json, json_array};

/// `$merges` as JSON, with `{link}` and `{paragraph}` standing for the
/// JSON-escaped class names.
fn class_json(source: &str) -> String {
    source
        .replace("{link}", &LINK.replace('\\', "\\\\"))
        .replace("{paragraph}", &PARAGRAPH.replace('\\', "\\\\"))
}

#[test]
fn testShapeIsNormalized() {
    // provideShapes()
    let link = r#"{"{link}": {"class": "btn"}}"#;
    let paragraph = r#"{"{paragraph}": {"class": "lead"}}"#;
    let both = r#"{"{link}": {"class": "btn"}, "{paragraph}": {"class": "lead"}}"#;
    let cases: [(&str, Vec<String>, &str, bool); 10] = [
        ("option absent", vec![], "[]", true),
        (
            "flat map",
            vec![format!(r#"{{"default_attributes": {link}}}"#)],
            link,
            false,
        ),
        (
            "structure with toggle",
            vec![format!(
                r#"{{"default_attributes": {{"attributes": {link}, "strict_callables": true}}}}"#
            )],
            link,
            true,
        ),
        (
            "structure without toggle",
            vec![format!(
                r#"{{"default_attributes": {{"attributes": {link}}}}}"#
            )],
            link,
            true,
        ),
        (
            "empty array",
            vec![r#"{"default_attributes": []}"#.to_owned()],
            "[]",
            true,
        ),
        (
            "toggle without attributes",
            vec![r#"{"default_attributes": {"strict_callables": true}}"#.to_owned()],
            "[]",
            true,
        ),
        // The raw config is accumulated across merges and only validated on read, so both shapes can
        // arrive at the normalizer as a single array holding node classes alongside reserved keys
        (
            "flat map merged with toggle",
            vec![
                format!(r#"{{"default_attributes": {link}}}"#),
                r#"{"default_attributes": {"strict_callables": true}}"#.to_owned(),
            ],
            link,
            true,
        ),
        (
            "flat map and toggle in one array",
            vec![
                r#"{"default_attributes": {"{link}": {"class": "btn"}, "strict_callables": true}}"#
                    .to_owned(),
            ],
            link,
            true,
        ),
        (
            "two flat maps",
            vec![
                format!(r#"{{"default_attributes": {link}}}"#),
                format!(r#"{{"default_attributes": {paragraph}}}"#),
            ],
            both,
            false,
        ),
        (
            "flat map merged with structure",
            vec![
                format!(r#"{{"default_attributes": {link}}}"#),
                format!(r#"{{"default_attributes": {{"attributes": {paragraph}}}}}"#),
            ],
            both,
            false,
        ),
    ];
    for (name, merges, expected_attributes, expected_strict_callables) in cases {
        let mut config = build_configuration(&merges);

        assert_eq!(
            config.get("default_attributes/attributes").unwrap(),
            json(&class_json(expected_attributes)),
            "{name}"
        );
        assert_eq!(
            config.get("default_attributes/strict_callables").unwrap(),
            Value::Bool(expected_strict_callables),
            "{name}"
        );
    }
}

#[test]
fn testExplicitAttributesWinOverStrayFlatKeys() {
    let mut config = build_configuration(&[
        r#"{"default_attributes": {"{link}": {"class": "from-flat"}}}"#.to_owned(),
        r#"{"default_attributes": {"attributes": {"{link}": {"class": "from-structure"}}}}"#
            .to_owned(),
    ]);

    assert_eq!(
        config.get("default_attributes/attributes").unwrap(),
        json(&class_json(r#"{"{link}": {"class": "from-structure"}}"#))
    );
}

#[test]
fn testInvalidAttributeMapIsRejected() {
    let mut config =
        build_configuration(&[r#"{"default_attributes": {"{link}": "not-an-array"}}"#.to_owned()]);

    let e = config.get("default_attributes").unwrap_err();
    assert_eq!(e.class(), "League\\Config\\Exception\\ValidationException");
    // The path separators are surrounded by non-breaking spaces
    let pattern = format!(
        "/default_attributes\\W+attributes\\W+{}' expects to be array/",
        String::from_utf8_lossy(&preg_quote(LINK.as_bytes(), Some(b'/')))
    );
    assert!(preg::is_match(&pattern, e.message()).unwrap(), "{e}");
}

/// An `attributes` which isn't an array has nothing to merge node classes into, and must still be
/// reported by the configuration layer rather than failing inside the normalizer.
#[test]
fn testInvalidAttributesValueIsRejected() {
    // provideInvalidAttributesValues(): on its own, alongside a node class
    for merge in [
        r#"{"attributes": "not-an-array"}"#,
        r#"{"attributes": "not-an-array", "{link}": {"class": "btn"}}"#,
    ] {
        let mut config = build_configuration(&[format!(r#"{{"default_attributes": {merge}}}"#)]);

        let e = config.get("default_attributes").unwrap_err();
        assert_eq!(e.class(), "League\\Config\\Exception\\ValidationException");
        assert!(
            preg::is_match(
                "/default_attributes\\W+attributes' expects to be array/",
                e.message()
            )
            .unwrap(),
            "{e}"
        );
    }
}

/// `buildConfiguration($merges)`.
fn build_configuration(merges: &[String]) -> Configuration {
    let mut config = Configuration::default();
    DefaultAttributesExtension.configure_schema(&mut config);

    for merge in merges {
        config.merge(&json_array(&class_json(merge)));
    }

    config
}
