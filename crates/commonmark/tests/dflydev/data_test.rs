//! Upstream: dflydev/dot-access-data tests/DataTest.php
//!
//! `$data[$key]` (`ArrayAccess`) is `get_or($key, null)`, `set()`, `has()`
//! and `remove()`, as upstream's offset methods call them.

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::dot_access_data::{Data, Mode};
use php2rs_league_commonmark::exception::Error;

use crate::support::{assert_error, json, json_array};

fn get_sample_data() -> PhpArray {
    json_array(
        r#"{
            "a": "A",
            "b": {"b": "B", "c": ["C1", "C2", "C3"], "d": {"d1": "D1", "d2": "D2", "d3": "D3"}},
            "c": ["c1", "c2", "c3"],
            "f": {"g": {"h": "FGH"}},
            "h": {"i": "I"},
            "i": {"j": "J"},
            "n": null,
            "n2": {"n": null}
        }"#,
    )
}

fn s(value: &str) -> Value {
    Value::from(value)
}

#[track_caller]
fn run_sample_data_tests(data: &Data) {
    assert_eq!(data.get("a").unwrap(), s("A"));
    assert_eq!(data.get("b.b").unwrap(), s("B"));
    assert_eq!(data.get("b/b").unwrap(), s("B"));
    assert_eq!(data.get("b.c").unwrap(), json(r#"["C1", "C2", "C3"]"#));
    assert_eq!(data.get("b/c").unwrap(), json(r#"["C1", "C2", "C3"]"#));
    assert_eq!(data.get("b.d.d3").unwrap(), s("D3"));
    assert_eq!(data.get("b/d/d3").unwrap(), s("D3"));
    assert_eq!(data.get("c").unwrap(), json(r#"["c1", "c2", "c3"]"#));
    assert_eq!(data.get("c.0").unwrap(), s("c1"));
    assert_eq!(data.get("c/1").unwrap(), s("c2"));
    assert_eq!(
        data.get_or("foo", Value::Null).unwrap(),
        Value::Null,
        "Foo should not exist"
    );
    assert_eq!(data.get_or("f.g.h.i", Value::Null).unwrap(), Value::Null);
    assert_eq!(data.get_or("f/g/h/i", Value::Null).unwrap(), Value::Null);
    assert_eq!(
        data.get_or("foo", s("default-value-1")).unwrap(),
        s("default-value-1"),
        "Return default value"
    );
    assert_eq!(
        data.get_or("f.g.h.i", s("default-value-2")).unwrap(),
        s("default-value-2")
    );
    assert_eq!(
        data.get_or("f/g/h/i", s("default-value-2")).unwrap(),
        s("default-value-2")
    );
    assert_eq!(data.get("n").unwrap(), Value::Null);
    assert_eq!(data.get("n2/n").unwrap(), Value::Null);

    assert_error(
        data.get_or("", s("broken")),
        "Dflydev\\DotAccessData\\Exception\\InvalidPathException",
        "Path cannot be an empty string",
    );
}

#[test]
fn testAppend() {
    let mut data = Data::new(get_sample_data());

    data.append("a", s("B")).unwrap();
    data.append("c", s("c4")).unwrap();
    data.append("b.c", s("C4")).unwrap();
    data.append("b/d/d3", s("D3b")).unwrap();
    data.append("b.d.d4", s("D")).unwrap();
    data.append("e", s("E")).unwrap();
    data.append("f/a", s("b")).unwrap();
    data.append("h.i", s("I2")).unwrap();
    data.append("i/k/l", s("L")).unwrap();
    data.append("n", s("N")).unwrap();
    data.append("n2/n", s("N")).unwrap();

    assert_eq!(data.get("a").unwrap(), json(r#"["A", "B"]"#));
    assert_eq!(data.get("c").unwrap(), json(r#"["c1", "c2", "c3", "c4"]"#));
    assert_eq!(data.get("c.3").unwrap(), s("c4"));
    assert_eq!(
        data.get("b.c").unwrap(),
        json(r#"["C1", "C2", "C3", "C4"]"#)
    );
    assert_eq!(data.get("b.d.d3").unwrap(), json(r#"["D3", "D3b"]"#));
    assert_eq!(data.get("b.d.d4").unwrap(), json(r#"["D"]"#));
    assert_eq!(data.get("e").unwrap(), json(r#"["E"]"#));
    assert_eq!(data.get("f.a").unwrap(), json(r#"["b"]"#));
    assert_eq!(data.get("h.i").unwrap(), json(r#"["I", "I2"]"#));
    assert_eq!(data.get("i.k.l").unwrap(), json(r#"["L"]"#));
    assert_eq!(data.get("n").unwrap(), json(r#"["N"]"#));
    assert_eq!(data.get("n2/n").unwrap(), json(r#"["N"]"#));

    assert_error(
        data.append("", s("broken")),
        "Dflydev\\DotAccessData\\Exception\\InvalidPathException",
        "Path cannot be an empty string",
    );
}

#[test]
fn testSet() {
    let mut data = Data::default();

    assert_eq!(data.get_or("a", Value::Null).unwrap(), Value::Null);
    assert_eq!(data.get_or("b/c", Value::Null).unwrap(), Value::Null);
    assert_eq!(data.get_or("d.e", Value::Null).unwrap(), Value::Null);
    assert_eq!(data.get_or("c.3", Value::Null).unwrap(), Value::Null);

    data.set("a", s("A")).unwrap();
    data.set("b/c", s("C")).unwrap();
    data.set("d.e", json(r#"{"f": "F", "g": "G"}"#)).unwrap();
    data.set("c.3", s("c4")).unwrap();

    assert_eq!(data.get("a").unwrap(), s("A"));
    assert_eq!(data.get("b").unwrap(), json(r#"{"c": "C"}"#));
    assert_eq!(data.get("b.c").unwrap(), s("C"));
    assert_eq!(data.get("d/e/f").unwrap(), s("F"));
    assert_eq!(
        data.get("d").unwrap(),
        json(r#"{"e": {"f": "F", "g": "G"}}"#)
    );
    assert_eq!(data.get("c.3").unwrap(), s("c4"));

    data.set("a", Value::Null).unwrap();
    assert!(
        data.has("a").unwrap(),
        "Data should exist with a null value"
    );
    assert_eq!(
        data.get("a").unwrap(),
        Value::Null,
        "Data should exist with a null value"
    );

    assert_error(
        data.set("", s("broken")),
        "Dflydev\\DotAccessData\\Exception\\InvalidPathException",
        "Path cannot be an empty string",
    );
}

#[test]
fn testSetClobberStringInPath() {
    let mut data = Data::default();

    data.set("a.b.c", s("Should not be able to write to a.b.c.d.e"))
        .unwrap();

    let result = data.set("a.b.c.d.e", s("broken"));
    assert!(
        matches!(&result, Err(e) if e.is_instance_of("Dflydev\\DotAccessData\\Exception\\DataException"))
    );
    assert_error(
        result,
        "Dflydev\\DotAccessData\\Exception\\DataException",
        "Key path \"c\" within \"a » b » c » d » e\" cannot be indexed into (is not an array)",
    );
}

#[test]
fn testRemove() {
    let mut data = Data::new(get_sample_data());

    data.remove("a").unwrap();
    data.remove("b.c").unwrap();
    data.remove("b/d/d3").unwrap();
    data.remove("d").unwrap();
    data.remove("d.e.f").unwrap();
    data.remove("empty.path").unwrap();
    data.remove("c.2").unwrap();

    assert!(!data.has("a").unwrap());
    assert_eq!(data.get_or("a", Value::Null).unwrap(), Value::Null);
    assert!(!data.has("b/c").unwrap());
    assert_eq!(data.get_or("b/c", Value::Null).unwrap(), Value::Null);
    assert!(!data.has("b.d.d3").unwrap());
    assert_eq!(data.get_or("b.d.d3", Value::Null).unwrap(), Value::Null);
    assert_eq!(data.get("b.d.d2").unwrap(), s("D2"));
    assert!(!data.has("c.2").unwrap());
    assert_eq!(data.get_or("c.2", Value::Null).unwrap(), Value::Null);

    assert_error(
        data.remove(""),
        "Dflydev\\DotAccessData\\Exception\\InvalidPathException",
        "Path cannot be an empty string",
    );
}

#[test]
fn testGet() {
    let data = Data::new(get_sample_data());

    run_sample_data_tests(&data);
}

#[test]
fn testGetWhenValueDoesNotExist() {
    let data = Data::new(get_sample_data());

    // With a default parameter given:
    assert_eq!(data.get_or("foo.bar", s("DEFAULT")).unwrap(), s("DEFAULT"));
    assert_eq!(
        data.get_or("foo.bar", Value::Bool(false)).unwrap(),
        Value::Bool(false)
    );
    assert_eq!(data.get_or("foo/bar", Value::Null).unwrap(), Value::Null);

    // Without a default parameter:
    let result = data.get("foo.bar");
    assert!(
        matches!(&result, Err(e) if e.is_instance_of("Dflydev\\DotAccessData\\Exception\\DataException"))
    );
    assert_error(
        result,
        "Dflydev\\DotAccessData\\Exception\\MissingPathException",
        "No data exists at the given path: \"foo » bar\"",
    );
}

const EXISTENT_KEYS: [&str; 13] = [
    "a", "i", "b.d", "b/d", "f.g.h", "f/g/h", "h.i", "h/i", "b.d.d1", "b/d/d1", "n", "n2/n", "c.1",
];
const NOT_EXISTENT_KEYS: [&str; 10] = [
    "p",
    "b.b1",
    "b/b1",
    "b.c.C1",
    "b/c/C1",
    "h.i.I",
    "h/i/I",
    "b.d.d1.D1",
    "b/d/d1/D1",
    "c.4",
];

#[test]
fn testHas() {
    let data = Data::new(get_sample_data());

    for existent_key in EXISTENT_KEYS {
        assert!(data.has(existent_key).unwrap(), "{existent_key}");
    }

    for not_existent_key in NOT_EXISTENT_KEYS {
        assert!(!data.has(not_existent_key).unwrap(), "{not_existent_key}");
    }

    assert_error(
        data.has(""),
        "Dflydev\\DotAccessData\\Exception\\InvalidPathException",
        "Path cannot be an empty string",
    );
}

fn wrapped_data() -> Data {
    let mut sample = PhpArray::new();
    sample.insert("sampleData", Value::Array(get_sample_data()));
    let mut wrapped = PhpArray::new();
    wrapped.insert("wrapped", Value::Array(sample));
    Data::new(wrapped)
}

#[test]
fn testGetData() {
    let data = wrapped_data().get_data("wrapped.sampleData").unwrap();

    run_sample_data_tests(&data);
}

#[test]
fn testGetDataOnNonArrayValue() {
    let data = Data::new(json_array(r#"{"foo": "bar"}"#));

    assert_error(
        data.get_data("foo"),
        "Dflydev\\DotAccessData\\Exception\\DataException",
        "Value at \"foo\" could not be represented as a DataInterface",
    );
}

#[test]
fn testImport() {
    let mut data = Data::default();
    data.import(&get_sample_data(), Mode::Replace);

    run_sample_data_tests(&data);
}

#[test]
fn testImportData() {
    let mut data = Data::default();
    data.import_data(&Data::new(get_sample_data()), Mode::Replace);

    run_sample_data_tests(&data);
}

#[test]
fn testExport() {
    let data = Data::new(get_sample_data());

    assert_eq!(data.export(), get_sample_data());
}

#[test]
fn testOffsetExists() {
    let data = Data::new(get_sample_data());

    for existent_key in EXISTENT_KEYS
        .iter()
        .map(|k| if *k == "c.1" { "c.2" } else { k })
    {
        assert!(data.has(existent_key).unwrap(), "{existent_key}");
    }

    for not_existent_key in NOT_EXISTENT_KEYS {
        assert!(!data.has(not_existent_key).unwrap(), "{not_existent_key}");
    }
}

#[test]
fn testOffsetGet() {
    let data = wrapped_data().get_data("wrapped.sampleData").unwrap();
    let get = |key: &str| data.get_or(key, Value::Null).unwrap();

    assert_eq!(get("a"), s("A"));
    assert_eq!(get("b.b"), s("B"));
    assert_eq!(get("b/b"), s("B"));
    assert_eq!(get("b.c"), json(r#"["C1", "C2", "C3"]"#));
    assert_eq!(get("b/c"), json(r#"["C1", "C2", "C3"]"#));
    assert_eq!(get("b.d.d3"), s("D3"));
    assert_eq!(get("b/d/d3"), s("D3"));
    assert_eq!(get("c"), json(r#"["c1", "c2", "c3"]"#));
    assert_eq!(get("c.2"), s("c3"));
    assert_eq!(get("foo"), Value::Null, "Foo should not exist");
    assert_eq!(get("f.g.h.i"), Value::Null);
    assert_eq!(get("f/g/h/i"), Value::Null);
    assert_eq!(get("n"), Value::Null);
    assert_eq!(get("n2/n"), Value::Null);
}

#[test]
fn testOffsetSet() {
    let mut data = Data::default();

    assert_eq!(data.get_or("a", Value::Null).unwrap(), Value::Null);
    assert_eq!(data.get_or("b.c", Value::Null).unwrap(), Value::Null);
    assert_eq!(data.get_or("d.e", Value::Null).unwrap(), Value::Null);

    data.set("a", s("A")).unwrap();
    data.set("b/c", s("C")).unwrap();
    data.set("d.e", json(r#"{"f": "F", "g": "G"}"#)).unwrap();
    data.set("foo", Value::Null).unwrap();
    data.set("x.1", s("foo")).unwrap();

    let get = |data: &Data, key: &str| data.get_or(key, Value::Null).unwrap();
    assert_eq!(get(&data, "a"), s("A"));
    assert_eq!(get(&data, "b"), json(r#"{"c": "C"}"#));
    assert_eq!(get(&data, "b.c"), s("C"));
    assert_eq!(get(&data, "d/e/f"), s("F"));
    assert_eq!(get(&data, "d"), json(r#"{"e": {"f": "F", "g": "G"}}"#));
    assert_eq!(get(&data, "foo"), Value::Null);
    assert_eq!(get(&data, "x"), json(r#"{"1": "foo"}"#));
    assert_eq!(get(&data, "x.1"), s("foo"));

    assert_error(
        data.set("", s("broken")),
        "Dflydev\\DotAccessData\\Exception\\InvalidPathException",
        "Path cannot be an empty string",
    );
}

#[test]
fn testOffsetUnset() {
    let mut data = Data::new(get_sample_data());

    for key in ["a", "b/c", "b.d.d3", "d", "d.e.f", "empty.path", "c.2"] {
        data.remove(key).unwrap();
    }

    let get = |data: &Data, key: &str| data.get_or(key, Value::Null).unwrap();
    assert_eq!(get(&data, "a"), Value::Null);
    assert_eq!(get(&data, "b.c"), Value::Null);
    assert_eq!(get(&data, "b/d/d3"), Value::Null);
    assert_eq!(get(&data, "b.d.d2"), s("D2"));
    assert_eq!(get(&data, "c.2"), Value::Null);

    assert!(data.has("n").unwrap());
    assert_eq!(data.get("n").unwrap(), Value::Null);
    data.remove("n").unwrap();
    assert!(!data.has("n").unwrap());

    assert!(data.has("n2/n").unwrap());
    assert_eq!(data.get("n2/n").unwrap(), Value::Null);
    data.remove("n2/n").unwrap();
    assert!(!data.has("n2/n").unwrap());

    let result: Result<(), Error> = data.remove("");
    assert_error(
        result,
        "Dflydev\\DotAccessData\\Exception\\InvalidPathException",
        "Path cannot be an empty string",
    );
}
