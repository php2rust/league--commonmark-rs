//! Upstream: league/config tests/ConfigurationTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::config::{Configuration, Expect, reader};
use php2rs_league_commonmark::exception::Error;

use crate::support::{DateTimeImmutable, json, json_array};

const UNKNOWN_OPTION: &str = "League\\Config\\Exception\\UnknownOptionException";
const VALIDATION: &str = "League\\Config\\Exception\\ValidationException";

#[test]
fn testAddSchema() {
    let mut config = Configuration::default();

    match config.get("foo") {
        Err(Error::UnknownOption { path, .. }) => assert_eq!(path, "foo"),
        other => panic!(
            "An exception should be thrown since no options have been defined yet: {other:?}"
        ),
    }

    config.add_schema("foo", Expect::string().default("bar"));
    assert_eq!(config.get("foo").unwrap(), Value::from("bar"));

    config.add_schema("a", Expect::string().required());

    // Even though 'a' requires data, reading 'foo' should still work
    config.get("foo").unwrap();

    // But reading 'a' should fail
    assert_eq!(config.get("a").unwrap_err().class(), VALIDATION);

    // Overwrite the previous schema we added
    config.add_schema("a", Expect::int().default(42));

    assert_eq!(config.get("a").unwrap(), Value::Int(42));
}

#[test]
fn testGet() {
    let mut config = Configuration::new([
        ("foo", Expect::string().default("bar")),
        ("required_number", Expect::int().required()),
        ("default_string", Expect::string().default("default")),
        (
            "nested",
            Expect::structure([("lucky_number", Expect::int().default(42))]),
        ),
        (
            "array",
            Expect::array_of(Expect::r#type("mixed")).deprecated(None),
        ),
    ]);

    config.merge(&json_array(
        r#"{"required_number": 3, "array": {"a": 1, "b": 2}}"#,
    ));

    // Test getting a single scalar element
    assert_eq!(config.get("required_number").unwrap(), Value::Int(3));

    // Test getting a single scalar element with a default value
    assert_eq!(config.get("foo").unwrap(), Value::from("bar"));

    // Test getting a single array element
    assert_eq!(config.get("array").unwrap(), json(r#"{"a": 1, "b": 2}"#));

    // Test getting a nested array element by path
    assert_eq!(config.get("array/b").unwrap(), Value::Int(2));
    assert_eq!(config.get("array.b").unwrap(), Value::Int(2));

    // Test getting a nested structure element by path
    assert_eq!(config.get("nested/lucky_number").unwrap(), Value::Int(42));
    assert_eq!(config.get("nested.lucky_number").unwrap(), Value::Int(42));
}

#[test]
fn testGetNonExistentPath() {
    let error = Configuration::default().get("does-not-exist").unwrap_err();
    assert_eq!(error.class(), UNKNOWN_OPTION);
    assert!(error.message().contains("does-not-exist"), "{error}");
}

#[test]
fn testGetWhenSchemaValidationFails() {
    let mut config = Configuration::default();
    config.add_schema("foo", Expect::int().required());
    config.add_schema("bar", Expect::int());

    match config.get("foo") {
        Err(Error::Validation { messages, .. }) => {
            assert_eq!(messages.len(), 1);
            assert!(
                messages[0].contains("item 'foo' is missing"),
                "{}",
                messages[0]
            );
        }
        other => panic!("A validation exception should have been thrown: {other:?}"),
    }

    config.set("bar", "not an integer value").unwrap();
    match config.get("bar") {
        Err(Error::Validation { messages, .. }) => {
            assert_eq!(messages.len(), 1);
            assert!(
                messages[0].contains("item 'bar' expects to be int"),
                "{}",
                messages[0]
            );
        }
        other => panic!("A validation exception should have been thrown: {other:?}"),
    }
}

#[test]
fn testExists() {
    let mut config = Configuration::new([
        ("str", Expect::string().default("")),
        ("int", Expect::int().default(0)),
        ("arr", Expect::array(PhpArray::new())),
        ("null", Expect::null()),
        (
            "nested",
            Expect::structure([("foo", Expect::r#type("int").nullable())]),
        ),
    ]);

    assert!(config.exists("str").unwrap());
    assert!(config.exists("int").unwrap());
    assert!(config.exists("arr").unwrap());
    assert!(config.exists("null").unwrap());
    assert!(config.exists("nested").unwrap());
    assert!(config.exists("nested/foo").unwrap());

    assert!(!config.exists("does-not-exist").unwrap());
    assert!(!config.exists("arr.0").unwrap());
    assert!(!config.exists("nested/bar").unwrap());
    assert!(!config.exists("nested/foo/bar").unwrap());

    // Re-test 'str' to check the cache
    assert!(config.exists("str").unwrap());

    // Test with an empty string
    assert!(!config.exists("").unwrap());
}

#[test]
fn testSet() {
    let mut config = Configuration::new([("foo", Expect::r#type("int|string"))]);

    config.set("foo", "bar").unwrap();
    assert_eq!(config.get("foo").unwrap(), Value::from("bar"));

    config.set("foo", 42).unwrap();
    assert_eq!(config.get("foo").unwrap(), Value::Int(42));

    config
        .set("foo", Value::new_object(DateTimeImmutable))
        .unwrap();
    assert_eq!(config.get("foo").unwrap_err().class(), VALIDATION);
}

#[test]
fn testSetNested() {
    let mut config = Configuration::new([(
        "a",
        Expect::structure([(
            "b",
            Expect::structure([("c", Expect::string().default("d"))]),
        )]),
    )]);

    config.set("a/b/c", "e").unwrap();
    assert_eq!(config.get("a/b/c").unwrap(), Value::from("e"));
    assert_eq!(config.get("a/b").unwrap(), json(r#"{"c": "e"}"#));
    assert_eq!(config.get("a").unwrap(), json(r#"{"b": {"c": "e"}}"#));

    config.set("a/b", json(r#"{"c": "f"}"#)).unwrap();
    assert_eq!(config.get("a/b/c").unwrap(), Value::from("f"));
    assert_eq!(config.get("a/b").unwrap(), json(r#"{"c": "f"}"#));
    assert_eq!(config.get("a").unwrap(), json(r#"{"b": {"c": "f"}}"#));

    config.set("a", json(r#"{"b": {"c": "g"}}"#)).unwrap();
    assert_eq!(config.get("a/b/c").unwrap(), Value::from("g"));
    assert_eq!(config.get("a/b").unwrap(), json(r#"{"c": "g"}"#));
    assert_eq!(config.get("a").unwrap(), json(r#"{"b": {"c": "g"}}"#));
}

#[test]
fn testSetInvalidType() {
    let mut config = Configuration::new([("foo", Expect::int())]);

    config.set("foo", "bar").unwrap();
    let error = config.get("foo").unwrap_err();
    assert_eq!(error.class(), VALIDATION);
    assert!(
        error.message().contains("item 'foo' expects to be int"),
        "{error}"
    );
}

#[test]
fn testSetUndefinedKeyDoesNotThrowException() {
    let mut config = Configuration::new([("foo", Expect::int().default(42))]);

    config.set("bar", 3).unwrap();
    assert_eq!(config.get("foo").unwrap(), Value::Int(42));
}

#[test]
fn testSetNestedWhenOptionNotNested() {
    let mut config = Configuration::new([("foo", Expect::int().default(42))]);

    config.set("foo", 3).unwrap();
    let error = config.set("foo.bar", 42).unwrap_err();
    assert_eq!(error.class(), UNKNOWN_OPTION);
    assert!(
        error.message().contains("cannot be indexed into"),
        "{error}"
    );
}

#[test]
fn testMerge() {
    let mut config = Configuration::new([
        ("foo", Expect::int().default(1)),
        ("bar", Expect::int().default(1)),
        (
            "baz",
            Expect::structure([
                ("a", Expect::int().default(1)),
                ("b", Expect::int().default(1)),
                ("c", Expect::int().default(1)),
            ]),
        ),
    ]);

    config.set("foo", 1).unwrap();
    config.merge(&json_array(r#"{"foo": 2, "baz": {"b": 2}}"#));

    assert_eq!(config.get("foo").unwrap(), Value::Int(2));
    assert_eq!(config.get("bar").unwrap(), Value::Int(1));
    assert_eq!(config.get("baz/a").unwrap(), Value::Int(1));
    assert_eq!(config.get("baz/b").unwrap(), Value::Int(2));
    assert_eq!(config.get("baz/c").unwrap(), Value::Int(1));

    config.merge(&json_array(r#"{"foo": 3, "baz": {"c": 3}}"#));

    assert_eq!(config.get("foo").unwrap(), Value::Int(3));
    assert_eq!(config.get("bar").unwrap(), Value::Int(1));
    assert_eq!(config.get("baz/a").unwrap(), Value::Int(1));
    assert_eq!(config.get("baz/b").unwrap(), Value::Int(2));
    assert_eq!(config.get("baz/c").unwrap(), Value::Int(3));
}

#[test]
fn testReader() {
    let config = Configuration::new([("foo", Expect::string().default("bar"))]).into_shared();

    let reader = reader(&config);

    assert_eq!(config.borrow_mut().get("foo").unwrap(), Value::from("bar"));
    assert_eq!(reader.get("foo").unwrap(), Value::from("bar"));
    assert!(reader.exists("foo").unwrap());

    config.borrow_mut().set("foo", "baz").unwrap();

    assert_eq!(config.borrow_mut().get("foo").unwrap(), Value::from("baz"));
    assert_eq!(reader.get("foo").unwrap(), Value::from("baz"));
    assert!(reader.exists("foo").unwrap());
}
