//! Helpers shared by the tests.
//!
//! Upstream: none

use std::fmt::Debug;
use std::fs;
use std::path::{Path, PathBuf};

use php2rs_compatibility_tools::value::json::decode_assoc;
use php2rs_compatibility_tools::value::{PhpArray, PhpObject, Value};
use php2rs_league_commonmark::converter::{CommonMarkConverter, MarkdownConverter};
use php2rs_league_commonmark::exception::Error;

/// The value of a JSON document, objects as arrays (`json_decode(.., true)`).
pub fn json(source: &str) -> Value {
    decode_assoc(source.as_bytes(), 512, false).unwrap()
}

/// The array of a JSON document.
pub fn json_array(source: &str) -> PhpArray {
    match json(source) {
        Value::Array(array) => array,
        other => panic!("not an array: {other:?}"),
    }
}

/// `expectException($class)` + `expectExceptionMessage($message)`: the
/// class matches and the message contains `message`.
#[track_caller]
pub fn assert_error<T: Debug>(result: Result<T, Error>, class: &str, message: &str) {
    match result {
        Ok(value) => panic!("expected {class}, got {value:?}"),
        Err(e) => {
            assert_eq!(e.class(), class, "{e}");
            assert!(
                e.message().contains(message),
                "{e}\ndoes not contain\n{message}"
            );
        }
    }
}

/// A `DateTimeImmutable` instance, where a test only needs some object.
#[derive(Debug)]
pub struct DateTimeImmutable;

impl PhpObject for DateTimeImmutable {
    fn class(&self) -> &'static str {
        "DateTimeImmutable"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

/// The path of a file under `tests/data`.
pub fn data_path(relative: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(relative)
}

/// `file_get_contents()` of a file under `tests/data`.
pub fn read_data(relative: &str) -> String {
    fs::read_to_string(data_path(relative)).unwrap()
}

/// `new CommonMarkConverter($config)` with the config as JSON.
pub fn common_mark_converter(config: &str) -> CommonMarkConverter {
    CommonMarkConverter::new(&json_array(config)).unwrap()
}

/// `(string) $converter->convert($input)`.
pub fn convert(converter: &MarkdownConverter, input: &str) -> String {
    converter.convert(input).unwrap().get_content().to_owned()
}

/// `\trim()`.
pub fn trim(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\n', '\r', '\0', '\u{b}'])
}
