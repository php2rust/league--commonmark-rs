//! The parts of nette/schema 1.4 that league/config and the bundled
//! extensions use.
//!
//! `Expect::type()` and its shortcuts (`string()`,
//! `int()`, `bool()`, `array()`, `null()`, `arrayOf()`, `listOf()`),
//! `Expect::anyOf()`, `Expect::structure()`, with `default()`,
//! `required()`, `nullable()`, `min()`, `max()`, `deprecated()`,
//! `mergeDefaults()`, `before()` and `assert()`, and the `Processor` that
//! validates a value against them. The messages are nette's.
//!
//! nette/schema is not a separate port: league/config only builds its
//! schemas and passes them to the processor, so this module holds the
//! used parts.
//!
//! Upstream: none

use std::mem;

use php2rs_compatibility_tools::value::numeric::var_export_float;
use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

/// A schema (`Nette\Schema\Schema`).
#[derive(Debug, Clone)]
pub enum Schema {
    /// `Elements\Type` (and its `StringType`, `NumberType`, `ArrayType`).
    Type(TypeSchema),
    /// `Elements\AnyOf`.
    AnyOf(AnyOf),
    /// `Elements\Structure`.
    Structure(Structure),
}

/// A `before()` handler: the value before it is normalized.
pub type BeforeFn = fn(Value) -> Value;

/// An `assert()` handler: whether the completed value is valid.
pub type AssertFn = fn(&Value) -> bool;

/// What is common to all schemas (`Elements\Base`).
#[derive(Debug, Clone, Default)]
struct Base {
    required: bool,
    default: Value,
    deprecated: Option<String>,
    before: Option<BeforeFn>,
    asserts: Vec<(AssertFn, Option<String>)>,
}

/// `Elements\Type`: a value of a type expression such as `int`,
/// `string|string[]|bool` or a class name.
#[derive(Debug, Clone)]
pub struct TypeSchema {
    base: Base,
    r#type: String,
    items: Option<Box<Schema>>,
    items_key: Option<Box<Schema>>,
    range: (Option<f64>, Option<f64>),
    merge: bool,
}

/// An entry of `Expect::anyOf()`: a value or a schema.
#[derive(Debug, Clone)]
pub enum AnyOfItem {
    /// A value that must be identical (`===`).
    Value(Value),
    /// A schema that must accept the value.
    Schema(Schema),
}

/// `Elements\AnyOf`.
#[derive(Debug, Clone)]
pub struct AnyOf {
    base: Base,
    set: Vec<AnyOfItem>,
}

/// `Elements\Structure`: an array with the given items.
#[derive(Debug, Clone)]
pub struct Structure {
    base: Base,
    items: Vec<(String, Schema)>,
}

/// `Nette\Schema\Expect`.
#[derive(Debug, Clone, Copy)]
pub struct Expect;

impl Expect {
    /// `Expect::type($type)`.
    pub fn r#type(r#type: &str) -> Schema {
        let default = if r#type.contains("[]") || r#type == "list" || r#type == "array" {
            Value::Array(PhpArray::new())
        } else {
            Value::Null
        };
        Schema::Type(TypeSchema {
            base: Base {
                default,
                ..Base::default()
            },
            r#type: r#type.to_owned(),
            items: None,
            items_key: None,
            range: (None, None),
            merge: true,
        })
    }

    /// `Expect::string()`.
    pub fn string() -> Schema {
        Self::r#type("string")
    }

    /// `Expect::int()`.
    pub fn int() -> Schema {
        Self::r#type("int")
    }

    /// `Expect::bool()`.
    pub fn bool() -> Schema {
        Self::r#type("bool")
    }

    /// `Expect::null()`.
    pub fn null() -> Schema {
        Self::r#type("null")
    }

    /// `Expect::array($default)` (with a default that holds no schema).
    pub fn array(default: PhpArray) -> Schema {
        Self::r#type("array").default(Value::Array(default))
    }

    /// `Expect::arrayOf($valueType)`.
    pub fn array_of(value_type: Schema) -> Schema {
        Self::r#type("array").items(value_type)
    }

    /// `Expect::arrayOf($valueType, $keyType)`.
    pub fn array_of_keyed(value_type: Schema, key_type: Schema) -> Schema {
        Self::r#type("array").items_keyed(value_type, key_type)
    }

    /// `Expect::listOf($type)`.
    pub fn list_of(r#type: Schema) -> Schema {
        Self::r#type("list").items(r#type)
    }

    /// `Expect::anyOf(...$set)`.
    pub fn any_of(set: Vec<AnyOfItem>) -> Schema {
        Schema::AnyOf(AnyOf {
            base: Base::default(),
            set,
        })
    }

    /// `Expect::anyOf(...$values)` of plain values.
    pub fn any_of_values<V: Into<Value>>(values: impl IntoIterator<Item = V>) -> Schema {
        Self::any_of(
            values
                .into_iter()
                .map(|v| AnyOfItem::Value(v.into()))
                .collect(),
        )
    }

    /// `Expect::structure($shape)`.
    pub fn structure<K: Into<String>>(shape: impl IntoIterator<Item = (K, Schema)>) -> Schema {
        Schema::Structure(Structure {
            base: Base {
                required: true,
                ..Base::default()
            },
            items: shape.into_iter().map(|(k, s)| (k.into(), s)).collect(),
        })
    }
}

impl Schema {
    const fn base(&self) -> &Base {
        match self {
            Self::Type(t) => &t.base,
            Self::AnyOf(a) => &a.base,
            Self::Structure(s) => &s.base,
        }
    }

    const fn base_mut(&mut self) -> &mut Base {
        match self {
            Self::Type(t) => &mut t.base,
            Self::AnyOf(a) => &mut a.base,
            Self::Structure(s) => &mut s.base,
        }
    }

    /// `default($value)`. A structure has no default (nette throws), so it
    /// is left as it is.
    #[must_use]
    pub fn default(mut self, value: impl Into<Value>) -> Self {
        if !matches!(self, Self::Structure(_)) {
            self.base_mut().default = value.into();
        }
        self
    }

    /// `required()`.
    #[must_use]
    pub const fn required(mut self) -> Self {
        self.base_mut().required = true;
        self
    }

    /// `deprecated($message)` (the default message is `The item %path% is
    /// deprecated.`).
    #[must_use]
    pub fn deprecated(mut self, message: Option<&str>) -> Self {
        self.base_mut().deprecated = Some(
            message
                .unwrap_or("The item %path% is deprecated.")
                .to_owned(),
        );
        self
    }

    /// `nullable()`.
    #[must_use]
    pub fn nullable(mut self) -> Self {
        match &mut self {
            Self::Type(t) => t.r#type = format!("null|{}", t.r#type),
            Self::AnyOf(a) => a.set.push(AnyOfItem::Value(Value::Null)),
            Self::Structure(_) => {}
        }
        self
    }

    /// `min($min)`.
    #[must_use]
    pub const fn min(mut self, min: f64) -> Self {
        if let Self::Type(t) = &mut self {
            t.range.0 = Some(min);
        }
        self
    }

    /// `max($max)`.
    #[must_use]
    pub const fn max(mut self, max: f64) -> Self {
        if let Self::Type(t) = &mut self {
            t.range.1 = Some(max);
        }
        self
    }

    /// `items($valueType)`.
    #[must_use]
    pub fn items(mut self, value_type: Self) -> Self {
        if let Self::Type(t) = &mut self {
            t.items = Some(Box::new(value_type));
        }
        self
    }

    /// `items($valueType, $keyType)`.
    #[must_use]
    pub fn items_keyed(mut self, value_type: Self, key_type: Self) -> Self {
        if let Self::Type(t) = &mut self {
            t.items = Some(Box::new(value_type));
            t.items_key = Some(Box::new(key_type));
        }
        self
    }

    /// `before($handler)`: `handler` changes the value before it is
    /// normalized.
    #[must_use]
    pub fn before(mut self, handler: BeforeFn) -> Self {
        self.base_mut().before = Some(handler);
        self
    }

    /// `assert($handler, $description)`: the completed value must pass
    /// `handler`.
    #[must_use]
    pub fn assert(mut self, handler: AssertFn, description: Option<&str>) -> Self {
        self.base_mut()
            .asserts
            .push((handler, description.map(str::to_owned)));
        self
    }

    /// `mergeDefaults($state)`.
    #[must_use]
    pub const fn merge_defaults(mut self, state: bool) -> Self {
        if let Self::Type(t) = &mut self {
            t.merge = state;
        }
        self
    }

    fn normalize(&self, value: Value, context: &mut Context) -> Value {
        let value = match self.base().before {
            Some(before) => before(value),
            None => value,
        };
        match self {
            Self::Type(t) => match value {
                Value::Array(array) => match &t.items {
                    Some(items) => {
                        let mut res = PhpArray::new();
                        for (key, val) in array.iter() {
                            context.path.push(key_string(key));
                            res.insert(key.clone(), items.normalize(val.clone(), context));
                            context.path.pop();
                        }
                        Value::Array(res)
                    }
                    None => Value::Array(array),
                },
                other => other,
            },
            Self::AnyOf(_) => value,
            Self::Structure(s) => match value {
                Value::Array(mut array) => {
                    for (key, schema) in &s.items {
                        let k = Key::from(key.as_str());
                        if let Some(val) = array.get(&k).cloned() {
                            context.path.push(key.clone());
                            array.insert(k, schema.normalize(val, context));
                            context.path.pop();
                        }
                    }
                    Value::Array(array)
                }
                other => other,
            },
        }
    }

    fn complete(&self, value: Value, context: &mut Context) -> Value {
        let errors = context.errors.len();
        let value = self.complete_value(value, context);
        if context.errors.len() == errors {
            self.base()
                .run_asserts(value, matches!(self, Self::Structure(_)), context)
        } else {
            value
        }
    }

    fn complete_value(&self, value: Value, context: &mut Context) -> Value {
        match self {
            Self::Type(t) => t.complete(value, context),
            Self::AnyOf(a) => {
                a.base.deprecation(context);
                let errors = context.errors.len();
                let value = a.find_alternative(value, context);
                if context.errors.len() == errors {
                    value
                } else {
                    Value::Null
                }
            }
            Self::Structure(s) => s.complete(value, context),
        }
    }

    fn complete_default(&self, context: &mut Context) -> Value {
        match self {
            Self::Structure(s) => {
                // A structure is required, so its default is the
                // completed empty structure (without the deprecation).
                let mut quiet = s.clone();
                quiet.base.deprecated = None;
                let errors = context.errors.len();
                let value = quiet.complete(Value::Array(PhpArray::new()), context);
                if context.errors.len() == errors {
                    s.base.run_asserts(value, true, context)
                } else {
                    value
                }
            }
            Self::Type(TypeSchema { base, .. }) | Self::AnyOf(AnyOf { base, .. }) => {
                if base.required {
                    context.add_error("The mandatory item %path% is missing.", Vars::default());
                    return Value::Null;
                }
                base.default.clone()
            }
        }
    }
}

impl Base {
    /// The `assert()` transforms: the first failing one adds an error and
    /// the value becomes `null`. A structure's value is a `stdClass` by
    /// then (nette casts it before the transforms).
    fn run_asserts(&self, value: Value, is_structure: bool, context: &mut Context) -> Value {
        for (i, (handler, description)) in self.asserts.iter().enumerate() {
            if handler(&value) {
                continue;
            }
            let expected = description.clone().unwrap_or_else(|| format!("#{i}"));
            let message = if description.is_some() {
                "Failed assertion '%assertion%' for %label% %path% with value %value%."
            } else {
                "Failed assertion %assertion% for %label% %path% with value %value%."
            };
            context.add_error(
                message,
                Vars {
                    value_text: is_structure.then(|| "object stdClass".to_owned()),
                    value: Some(value),
                    assertion: Some(expected),
                    ..Vars::default()
                },
            );
            return Value::Null;
        }
        value
    }

    fn deprecation(&self, context: &mut Context) {
        if let Some(message) = &self.deprecated {
            context.add_warning(message, Vars::default());
        }
    }
}

impl TypeSchema {
    fn complete(&self, mut value: Value, context: &mut Context) -> Value {
        if matches!(value, Value::Null)
            && matches!(self.base.default, Value::Array(_))
            && !is(&Value::Null, &self.r#type)
            && context.keep_null_at.as_ref() != Some(&context.path)
        {
            value = Value::Array(PhpArray::new());
        }
        self.base.deprecation(context);
        let errors = context.errors.len();
        validate_type(&value, &self.r#type, context);
        if context.errors.len() == errors {
            validate_range(&value, self.range, context);
        }
        if context.errors.len() == errors
            && let (Value::Array(array), Some(items)) = (&value, &self.items)
        {
            let mut res = PhpArray::new();
            for (key, val) in array.iter() {
                context.path.push(key_string(key));
                context.is_key = true;
                let key_errors = context.errors.len();
                if let Some(items_key) = &self.items_key {
                    let key_value = match key {
                        Key::Int(i) => Value::Int(*i),
                        Key::Str(s) => Value::String(s.clone()),
                    };
                    items_key.complete(key_value, context);
                }
                context.is_key = false;
                let key_ok = context.errors.len() == key_errors;
                let val = items.complete(val.clone(), context);
                if key_ok {
                    res.insert(key.clone(), val);
                }
                context.path.pop();
            }
            value = Value::Array(res);
        }
        if context.errors.len() == errors && self.merge && !matches!(value, Value::Null) {
            value = merge(value, self.base.default.clone());
        }
        if context.errors.len() == errors {
            value
        } else {
            Value::Null
        }
    }
}

impl AnyOf {
    fn find_alternative(&self, value: Value, context: &mut Context) -> Value {
        let has_null = self
            .set
            .iter()
            .any(|i| matches!(i, AnyOfItem::Value(Value::Null)));
        let keep_null_at = if matches!(value, Value::Null) && has_null {
            Some(context.path.clone())
        } else {
            context.keep_null_at.clone()
        };
        let mut expecteds: Vec<String> = Vec::new();
        let mut inner_errors = Vec::new();
        for item in &self.set {
            match item {
                AnyOfItem::Schema(schema) => {
                    let mut dolly = Context {
                        is_key: context.is_key,
                        path: context.path.clone(),
                        keep_null_at: keep_null_at.clone(),
                        ..Context::default()
                    };
                    let normalized = schema.normalize(value.clone(), &mut dolly);
                    let res = schema.complete(normalized, &mut dolly);
                    if dolly.errors.is_empty() {
                        context.warnings.append(&mut dolly.warnings);
                        return res;
                    }
                    for error in dolly.errors {
                        match error.vars.expected.clone() {
                            Some(expected)
                                if error.path == context.path && !expected.is_empty() =>
                            {
                                expecteds.push(expected);
                            }
                            _ => inner_errors.push(error),
                        }
                    }
                }
                AnyOfItem::Value(item) => {
                    if item.identical(&value) {
                        return value;
                    }
                    expecteds.push(format_value(item));
                }
            }
        }
        if inner_errors.is_empty() {
            let mut unique: Vec<String> = Vec::new();
            for expected in expecteds {
                if !unique.contains(&expected) {
                    unique.push(expected);
                }
            }
            context.add_error(
                "The %label% %path% expects to be %expected%, %value% given.",
                Vars {
                    value: Some(value),
                    expected: Some(unique.join("|")),
                    ..Vars::default()
                },
            );
        } else {
            context.errors.append(&mut inner_errors);
        }
        Value::Null
    }
}

impl Structure {
    fn complete(&self, value: Value, context: &mut Context) -> Value {
        let value = if matches!(value, Value::Null)
            && context.keep_null_at.as_ref() != Some(&context.path)
        {
            Value::Array(PhpArray::new())
        } else {
            value
        };
        self.base.deprecation(context);
        let errors = context.errors.len();
        validate_type(&value, "array", context);
        let Value::Array(mut array) = value else {
            return Value::Null;
        };
        if context.errors.len() != errors {
            return Value::Null;
        }
        let keys: Vec<String> = self.items.iter().map(|(k, _)| k.clone()).collect();
        let extra: Vec<String> = array
            .keys()
            .map(key_string)
            .filter(|k| !keys.contains(k))
            .collect();
        for key in extra {
            let hint = get_suggestion(&keys, &key);
            let message = if hint.is_some() {
                "Unexpected item %path%, did you mean '%hint%'?"
            } else {
                "Unexpected item %path%."
            };
            context.add_error(
                message,
                Vars {
                    hint,
                    ..Vars::default()
                },
            );
            if let Some(error) = context.errors.last_mut() {
                error.path.push(key);
            }
        }
        for (key, schema) in &self.items {
            context.path.push(key.clone());
            let k = Key::from(key.as_str());
            if let Some(val) = array.get(&k).cloned() {
                array.insert(k, schema.complete(val, context));
            } else {
                let default = schema.complete_default(context);
                array.insert(k, default);
            }
            context.path.pop();
        }
        if context.errors.len() == errors {
            Value::Array(array)
        } else {
            Value::Null
        }
    }
}

/// `Helpers::merge($value, $base)`.
fn merge(value: Value, base: Value) -> Value {
    match (value, base) {
        (Value::Array(value), Value::Array(mut base)) => {
            let mut index = 0;
            for (key, val) in value.iter() {
                if key.as_int() == Some(index) {
                    // `$base[] = $val` cannot fail on an array built here.
                    let _ = base.push(val.clone());
                    index += 1;
                } else {
                    let old = base.get(key).cloned().unwrap_or_default();
                    base.insert(key.clone(), merge(val.clone(), old));
                }
            }
            Value::Array(base)
        }
        (Value::Null, base @ Value::Array(_)) => base,
        (value, _) => value,
    }
}

fn key_string(key: &Key) -> String {
    String::from_utf8_lossy(&key.bytes()).into_owned()
}

/// `Validators::is($value, $expected)`.
fn is(value: &Value, expected: &str) -> bool {
    expected.split('|').any(|item| {
        if let Some(inner) = item.strip_suffix("[]") {
            return match value {
                Value::Array(array) => array.iter().all(|(_, v)| is(v, inner)),
                _ => false,
            };
        }
        let item = match item.strip_prefix('?') {
            Some(_) if matches!(value, Value::Null) => return true,
            Some(rest) => rest,
            None => item,
        };
        match item {
            "array" => matches!(value, Value::Array(_)),
            "list" => matches!(value, Value::Array(a) if a.is_list()),
            "bool" => matches!(value, Value::Bool(_)),
            "float" => matches!(value, Value::Float(_)),
            "int" => matches!(value, Value::Int(_)),
            "null" => matches!(value, Value::Null),
            "string" => matches!(value, Value::String(_)),
            "scalar" => {
                matches!(
                    value,
                    Value::Bool(_) | Value::Int(_) | Value::Float(_) | Value::String(_)
                )
            }
            "number" => matches!(value, Value::Int(_) | Value::Float(_)),
            "mixed" => true,
            // `is_callable()` of an object: a `Closure`, or an object with
            // `__invoke()` (which its `instanceof` check reports).
            // A string or a pair only needs the syntax of a callable.
            "callable" => match value {
                Value::Object(o) => o.class() == "Closure" || o.instance_of("__invoke"),
                Value::String(_) => value.is_truthy(),
                Value::Array(pair) if pair.len() == 2 => {
                    matches!(
                        pair.get(&Key::Int(0)),
                        Some(Value::String(_) | Value::Object(_))
                    ) && matches!(pair.get(&Key::Int(1)), Some(Value::String(_)))
                }
                _ => false,
            },
            class => {
                matches!(value, Value::Object(o) if o.class() == class || o.instance_of(class))
            }
        }
    })
}

/// `Helpers::validateType()`.
fn validate_type(value: &Value, expected: &str, context: &mut Context) {
    if !is(value, expected) {
        let expected = expected.replace('|', " or ").replace(':', " in range ");
        context.add_error(
            "The %label% %path% expects to be %expected%, %value% given.",
            Vars {
                value: Some(value.clone()),
                expected: Some(expected),
                ..Vars::default()
            },
        );
    }
}

fn format_bound(bound: Option<f64>) -> String {
    bound.map_or_else(String::new, |b| {
        if b.fract() == 0.0 && b.abs() < 1e15 {
            // Whole bounds come from int arguments.
            #[expect(clippy::cast_possible_truncation, reason = "a whole number below 1e15")]
            let int = b as i64;
            int.to_string()
        } else {
            b.to_string()
        }
    })
}

/// `Helpers::validateRange()`.
#[expect(
    clippy::cast_precision_loss,
    reason = "lengths and ints compared as PHP numbers"
)]
fn validate_range(value: &Value, range: (Option<f64>, Option<f64>), context: &mut Context) {
    let in_range =
        |n: f64| range.0.is_none_or(|min| n >= min) && range.1.is_none_or(|max| n <= max);
    let expected = format!("{}..{}", format_bound(range.0), format_bound(range.1));
    match value {
        Value::Array(_) | Value::String(_) => {
            let (length, label) = match value {
                Value::Array(a) => (a.len(), "items"),
                Value::String(s) => (s.as_bytes().len(), "bytes"),
                _ => return,
            };
            if !in_range(length as f64) {
                context.add_error(
                    &format!(
                        "The length of %label% %path% expects to be in range %expected%, %length% {label} given."
                    ),
                    Vars {
                        value: Some(value.clone()),
                        expected: Some(expected),
                        length: Some(length),
                        ..Vars::default()
                    },
                );
            }
        }
        Value::Int(i) if !in_range(*i as f64) => context.add_error(
            "The %label% %path% expects to be in range %expected%, %value% given.",
            Vars {
                value: Some(value.clone()),
                expected: Some(expected),
                ..Vars::default()
            },
        ),
        Value::Float(f) if !in_range(*f) => context.add_error(
            "The %label% %path% expects to be in range %expected%, %value% given.",
            Vars {
                value: Some(value.clone()),
                expected: Some(expected),
                ..Vars::default()
            },
        ),
        _ => {}
    }
}

/// `Nette\Utils\Helpers::getSuggestion()`: the closest key by a weighted
/// edit distance (insert 10, replace 11, delete 10).
fn get_suggestion(possibilities: &[String], value: &str) -> Option<String> {
    #[expect(clippy::cast_precision_loss, reason = "short keys")]
    #[expect(clippy::suboptimal_flops, reason = "PHP rounds each operation")]
    let mut min = (value.len() as f64 / 4.0 + 1.0) * 10.0 + 0.1;
    let mut best = None;
    let mut seen: Vec<&String> = Vec::new();
    for item in possibilities {
        if seen.contains(&item) {
            continue;
        }
        seen.push(item);
        if item != value {
            #[expect(clippy::cast_precision_loss, reason = "short keys")]
            let len = levenshtein(item.as_bytes(), value.as_bytes()) as f64;
            if len < min {
                min = len;
                best = Some(item.clone());
            }
        }
    }
    best
}

/// `levenshtein($a, $b, 10, 11, 10)`.
fn levenshtein(a: &[u8], b: &[u8]) -> usize {
    const INSERT: usize = 10;
    const REPLACE: usize = 11;
    const DELETE: usize = 10;
    let mut previous: Vec<usize> = (0..=b.len()).map(|j| j * INSERT).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut current = vec![(i + 1) * DELETE];
        for (j, cb) in b.iter().enumerate() {
            let replace = previous[j] + if ca == cb { 0 } else { REPLACE };
            let insert = current[j] + INSERT;
            let delete = previous[j + 1] + DELETE;
            current.push(replace.min(insert).min(delete));
        }
        previous = current;
    }
    previous[b.len()]
}

/// `Helpers::formatValue()`.
fn format_value(value: &Value) -> String {
    match value {
        Value::Object(o) => format!("object {}", o.class()),
        Value::String(s) => {
            let s = s.to_string_lossy();
            format!("'{}'", truncate(&s, 15, "..."))
        }
        Value::Bool(b) => b.to_string(),
        Value::Int(i) => i.to_string(),
        Value::Float(f) => var_export_float(*f),
        other => other.debug_type(),
    }
}

/// `Strings::truncate($s, $maxLen, $append)`.
fn truncate(s: &str, max_len: usize, append: &str) -> String {
    let length = s.chars().count();
    if length <= max_len {
        return s.to_owned();
    }
    let max_len = max_len - append.chars().count();
    if max_len < 1 {
        return append.to_owned();
    }
    // `#^.{1,max}(?=[\s\x00-/:-@\[-`{-~])#us`: the longest prefix of at
    // most `max_len` characters followed by a space or punctuation.
    let chars: Vec<char> = s.chars().collect();
    let is_break =
        |c: char| c.is_whitespace() || matches!(c, '\0'..='/' | ':'..='@' | '['..='`' | '{'..='~');
    for end in (1..=max_len.min(chars.len() - 1)).rev() {
        if is_break(chars[end]) {
            return chars[..end].iter().collect::<String>() + append;
        }
    }
    chars[..max_len].iter().collect::<String>() + append
}

/// The variables of a message.
#[derive(Debug, Clone, Default)]
struct Vars {
    value: Option<Value>,
    /// The value as `%value%` shows it, where it is not a PHP value here.
    value_text: Option<String>,
    assertion: Option<String>,
    expected: Option<String>,
    hint: Option<String>,
    length: Option<usize>,
}

/// `Nette\Schema\Message`.
#[derive(Debug, Clone)]
struct Message {
    text: String,
    path: Vec<String>,
    is_key: bool,
    vars: Vars,
}

impl Message {
    /// `toString()`: the message with its `%variables%` filled in.
    fn to_message(&self) -> String {
        let label = if self.is_key { "key of item" } else { "item" };
        let path =
            (!self.path.is_empty()).then(|| format!("'{}'", self.path.join("\u{a0}›\u{a0}")));
        let value = self
            .vars
            .value_text
            .clone()
            .unwrap_or_else(|| format_value(self.vars.value.as_ref().unwrap_or(&Value::Null)));
        let mut out = String::new();
        let mut rest = self.text.as_str();
        // preg_replace_callback('~( ?)%(\w+)%~', ...)
        while let Some(start) = rest.find('%') {
            let after = &rest[start + 1..];
            let name_len = after
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(after.len());
            if name_len == 0 || !after[name_len..].starts_with('%') {
                out.push_str(&rest[..=start]);
                rest = after;
                continue;
            }
            let name = &after[..name_len];
            let (before, space) = rest[..start]
                .strip_suffix(' ')
                .map_or((&rest[..start], ""), |before| (before, " "));
            let replacement: Option<Option<String>> = match name {
                "label" => Some(Some(label.to_owned())),
                "path" => Some(path.clone()),
                "value" => Some(Some(value.clone())),
                "expected" => self.vars.expected.clone().map(Some),
                "hint" => Some(self.vars.hint.clone()),
                "assertion" => self.vars.assertion.clone().map(Some),
                "length" => self.vars.length.map(|l| Some(l.to_string())),
                _ => None,
            };
            out.push_str(before);
            match replacement {
                Some(Some(text)) => {
                    out.push_str(space);
                    out.push_str(&text);
                }
                Some(None) => {}
                None => {
                    out.push_str(space);
                    out.push('%');
                    out.push_str(name);
                    out.push('%');
                }
            }
            rest = &after[name_len + 1..];
        }
        out.push_str(rest);
        out
    }
}

/// `Nette\Schema\Context`.
#[derive(Debug, Clone, Default)]
struct Context {
    keep_null_at: Option<Vec<String>>,
    path: Vec<String>,
    is_key: bool,
    errors: Vec<Message>,
    warnings: Vec<Message>,
}

impl Context {
    fn add_error(&mut self, message: &str, vars: Vars) {
        let message = Message {
            text: message.to_owned(),
            path: self.path.clone(),
            is_key: self.is_key,
            vars,
        };
        self.errors.push(message);
    }

    fn add_warning(&mut self, message: &str, vars: Vars) {
        let message = Message {
            text: message.to_owned(),
            path: self.path.clone(),
            is_key: self.is_key,
            vars,
        };
        self.warnings.push(message);
    }
}

/// `Nette\Schema\ValidationException`: the messages of the errors.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    /// `getMessages()`.
    pub messages: Vec<String>,
}

/// `Nette\Schema\Processor`.
#[derive(Debug, Clone, Default)]
pub struct Processor {
    warnings: Vec<String>,
}

impl Processor {
    /// `new Processor()`.
    pub fn new() -> Self {
        Self::default()
    }

    /// `process($schema, $data)`: the normalized and completed value.
    ///
    /// # Errors
    ///
    /// A [`ValidationError`] when the data does not match the schema.
    pub fn process(&mut self, schema: &Schema, data: Value) -> Result<Value, ValidationError> {
        let mut context = Context::default();
        let data = schema.normalize(data, &mut context);
        let result = if context.errors.is_empty() {
            let data = schema.complete(data, &mut context);
            if context.errors.is_empty() {
                Ok(data)
            } else {
                Err(())
            }
        } else {
            Err(())
        };
        self.warnings = mem::take(&mut context.warnings)
            .iter()
            .map(Message::to_message)
            .collect();
        result.map_err(|()| ValidationError {
            messages: context.errors.iter().map(Message::to_message).collect(),
        })
    }

    /// `getWarnings()`: the deprecation messages of the last run.
    pub fn get_warnings(&self) -> &[String] {
        &self.warnings
    }
}
