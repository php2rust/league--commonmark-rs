//! The parts of the Attributes extension that other extensions use.
//!
//! Upstream: league/commonmark src/Extension/Attributes/Util/AttributesHelper.php

use php_value::{Key, PhpArray, Value, ops};

use crate::util::mb;

/// `AttributesHelper::classList($class)`: the class names of a `class`
/// attribute value.
pub fn class_list(class: &Value) -> Vec<Value> {
    match class {
        Value::String(_) => {
            let class = ops::to_string(class)
                .map_or_else(|_| String::new(), |s| s.to_string_lossy().into_owned());
            mb::trim(&class)
                .split(' ')
                .filter(|name| !name.is_empty() && *name != "0")
                .map(Value::from)
                .collect()
        }
        Value::Array(values) => values.values().cloned().collect(),
        Value::Null => Vec::new(),
        other => vec![other.clone()],
    }
}

/// `AttributesHelper::mergeAttributes($attributes1, $attributes2)` for two
/// attribute arrays: the `class` values are joined, the other attributes of
/// the second array win.
pub fn merge_attributes(attributes1: &PhpArray, attributes2: &PhpArray) -> PhpArray {
    let class_key = Key::from("class");
    let mut attributes = PhpArray::new();
    let mut classes: Option<Vec<Value>> = None;
    for arg in [attributes1, attributes2] {
        let mut arg = arg.clone();
        if let Some(class) = arg.get(&class_key).filter(|value| !value.is_null()) {
            classes
                .get_or_insert_with(Vec::new)
                .extend(class_list(class));
            let _ = arg.remove(&class_key);
        }
        if classes.is_some() && !attributes.contains_key(&class_key) {
            attributes.insert(class_key.clone(), Value::Null);
        }
        array_merge(&mut attributes, &arg);
    }

    if let Some(classes) = classes {
        let joined = classes
            .iter()
            .map(|class| {
                ops::to_string(class)
                    .map_or_else(|_| String::new(), |s| s.to_string_lossy().into_owned())
            })
            .collect::<Vec<_>>()
            .join(" ");
        attributes.insert(class_key, Value::from(joined));
    }

    attributes
}

/// `array_merge($into, $from)`: string keys are replaced, integer keys are
/// appended.
fn array_merge(into: &mut PhpArray, from: &PhpArray) {
    for (key, value) in from.iter() {
        match key {
            Key::Int(_) => {
                let _ = into.push(value.clone());
            }
            Key::Str(_) => into.insert(key.clone(), value.clone()),
        }
    }
}
