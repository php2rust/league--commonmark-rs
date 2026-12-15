//! Helpers shared by the tests.
//!
//! Upstream: none

use std::fmt::Debug;

use commonmark::exception::Error;
use php_value::json::decode_assoc;
use php_value::{PhpArray, Value};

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

impl php_value::PhpObject for DateTimeImmutable {
    fn class(&self) -> &'static str {
        "DateTimeImmutable"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}
