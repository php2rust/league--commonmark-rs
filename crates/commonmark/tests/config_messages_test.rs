//! The validation messages of league/config (nette/schema's texts),
//! replayed from `tests/data/config_messages.json` (recorded by
//! `scripts/record.sh config-messages`).
//!
//! Upstream: none

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::config::{Configuration, Expect, Schema};
use php2rs_league_commonmark::exception::Error;

use crate::support::json;

fn schema(name: &str) -> Schema {
    match name {
        "int" => Expect::int(),
        "int_required" => Expect::int().required(),
        "int_min0" => Expect::int().min(0.0).default(16),
        "string" => Expect::string(),
        "bool" => Expect::bool().default(true),
        "type_int" => Expect::r#type("int").default(i64::MAX),
        "union" => Expect::r#type("string|string[]|bool"),
        "list_of_string" => Expect::list_of(Expect::string()).default(PhpArray::new()),
        "array_of_string" => Expect::array_of(Expect::string()),
        "any_of" => Expect::any_of_values(["strip", "allow", "escape"]).default("allow"),
        "any_of_bool" => Expect::any_of_values([
            Value::Bool(false),
            Value::from("per_environment"),
            Value::from("per_document"),
        ]),
        "structure" => Expect::structure([
            ("block_separator", Expect::string().default("\n")),
            ("inner_separator", Expect::string().default("\n")),
            ("soft_break", Expect::string().default("\n")),
        ]),
        other => panic!("unknown schema {other}"),
    }
}

fn value(name: &str) -> Value {
    json(match name {
        "int" => "42",
        "negative" => "-3",
        "string" => r#""not an integer value""#,
        "long_string" => r#""a rather long string value, longer than fifteen""#,
        "bool" => "true",
        "false" => "false",
        "null" => "null",
        "float" => "1.5",
        "list" => r#"["a", "b"]"#,
        "list_with_int" => r#"["a", 3]"#,
        "map" => r#"{"a": "x"}"#,
        "structure_ok" => r#"{"soft_break": "<br>"}"#,
        "structure_typo" => r#"{"soft_brake": "<br>"}"#,
        "structure_bad" => r#"{"soft_break": 3}"#,
        "structure_far" => r#"{"zzzzzzzz": 1}"#,
        other => panic!("unknown value {other}"),
    })
}

#[test]
fn validation_messages_match_php() {
    let Value::Array(cases) = json(include_str!("data/config_messages.json")) else {
        panic!("not a list");
    };
    let mut failures = Vec::new();
    for (_, case) in cases.iter() {
        let Value::Array(case) = case else {
            panic!("not a case")
        };
        let get = |k: &str| case.get(&k.into()).cloned().unwrap_or_default();
        let schema_name = get("schema")
            .to_php_string()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let value_name = get("value")
            .to_php_string()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let mut config = Configuration::new([("opt", schema(&schema_name))]);
        if value_name != "(unset)" {
            config.set("opt", value(&value_name)).unwrap();
        }
        let actual = match config.get("opt") {
            Ok(result) => ("result", result),
            Err(Error::Validation { messages, .. }) => {
                let mut list = PhpArray::new();
                for m in messages {
                    let _ = list.push(Value::from(m));
                }
                ("messages", Value::Array(list))
            }
            Err(e) => panic!("{schema_name}/{value_name}: {e}"),
        };
        let expected = get(actual.0);
        if !expected.identical(&actual.1) && format!("{expected:?}") != format!("{:?}", actual.1) {
            failures.push(format!(
                "{schema_name}/{value_name}: expected {expected:?}, got {:?} {:?}",
                actual.0, actual.1
            ));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
