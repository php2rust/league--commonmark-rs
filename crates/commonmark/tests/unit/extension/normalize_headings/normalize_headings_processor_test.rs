//! Upstream: league/commonmark tests/unit/Extension/NormalizeHeadings/NormalizeHeadingsProcessorTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::environment::{Environment, EnvironmentRef};
use php2rs_league_commonmark::event::DocumentParsedEvent;
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::node::block::Heading;
use php2rs_league_commonmark::extension::normalize_headings::{
    NormalizeHeadingsExtension, NormalizeHeadingsProcessor,
};
use php2rs_league_commonmark::node::block::Document;
use php2rs_league_commonmark::node::node_iterator::FLAG_BLOCKS_ONLY;
use php2rs_league_commonmark::share;

use crate::support::json;

#[test]
fn testNormalization() {
    // provideNormalizationCases()
    let cases: [(&str, &str, &[i64], &[i64]); 9] = [
        (
            "skipped levels are repaired, keeping siblings together",
            "[]",
            &[1, 4, 4, 4, 1, 3],
            &[1, 2, 2, 2, 1, 2],
        ),
        (
            "already-valid headings are left alone",
            "[]",
            &[1, 2, 3, 4, 5, 6],
            &[1, 2, 3, 4, 5, 6],
        ),
        (
            "a deep first heading stays where the author put it",
            "[]",
            &[3, 5],
            &[3, 4],
        ),
        (
            "headings are clamped to the configured range",
            r#"{"min_level": 2, "max_level": 4}"#,
            &[1, 2, 3, 4, 5, 6],
            &[2, 3, 4, 4, 4, 4],
        ),
        (
            "headings deeper than max_level collapse into siblings",
            r#"{"max_level": 2}"#,
            &[1, 2, 3, 4],
            &[1, 2, 2, 2],
        ),
        (
            "an identical min and max flattens every heading",
            r#"{"min_level": 2, "max_level": 2}"#,
            &[1, 2, 3],
            &[2, 2, 2],
        ),
        (
            "rebasing moves a deep document up to min_level",
            r#"{"rebase_to_min_level": true}"#,
            &[3, 5],
            &[1, 2],
        ),
        (
            "rebasing moves a shallow document down to min_level",
            r#"{"min_level": 2, "rebase_to_min_level": true}"#,
            &[1, 2, 3],
            &[2, 3, 4],
        ),
        (
            "rebasing applies to every top-level heading, not just the first",
            r#"{"rebase_to_min_level": true}"#,
            &[2, 4, 2],
            &[1, 2, 1],
        ),
    ];
    for (name, config, levels, expected) in cases {
        assert_eq!(process(config, levels).unwrap(), expected, "{name}");
    }
}

#[test]
fn testThrowsExceptionWhenMinLevelExceedsMaxLevel() {
    let e = process(r#"{"min_level": 4, "max_level": 2}"#, &[3]).unwrap_err();
    assert!(
        e.is_instance_of("League\\Config\\Exception\\InvalidConfigurationException"),
        "{e}"
    );
}

/// Runs the processor over a document containing headings of the given levels, returning their new levels
fn process(config: &str, levels: &[i64]) -> Result<Vec<i64>> {
    let processor = NormalizeHeadingsProcessor::default();
    processor.set_environment_ref(&create_environment(config));

    let document = Document::node(None);
    for level in levels {
        document.append_child(&Heading::node(*level))?;
    }

    processor.invoke(&DocumentParsedEvent::new(document.clone()))?;

    Ok(document
        .iterator(FLAG_BLOCKS_ONLY)
        .filter_map(|node| node.downcast::<Heading>().map(|heading| heading.level))
        .collect())
}

/// `createEnvironment($config)`.
fn create_environment(config: &str) -> EnvironmentRef {
    let config = json(config);
    let mut values = PhpArray::new();
    if matches!(&config, Value::Array(array) if !array.is_empty()) {
        values.insert("normalize_headings", config);
    }
    let environment = Environment::new(&values).unwrap();
    environment
        .add_extension(share(NormalizeHeadingsExtension))
        .unwrap();
    environment
}
