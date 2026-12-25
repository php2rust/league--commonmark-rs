//! `League\Config\Configuration`: options validated against schemas, read
//! by dotted or slashed paths (`renderer/soft_break`).
//!
//! A configuration is shared by the environment and the parsers and
//! renderers it configures, so it lives behind [`SharedConfiguration`];
//! [`ReadOnlyConfiguration`] is the reader handed to them.
//!
//! Upstream: league/config src/Configuration.php src/ReadOnlyConfiguration.php src/ConfigurationInterface.php src/ConfigurationAwareInterface.php src/ConfigurationProviderInterface.php src/ConfigurationBuilderInterface.php src/MutableConfigurationInterface.php src/SchemaBuilderInterface.php src/Exception/InvalidConfigurationException.php src/Exception/UnknownOptionException.php src/Exception/ValidationException.php src/Exception/ConfigurationExceptionInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "the configuration is shared like a PHP object: the environment, its parsers and renderers read the same one"
)]

pub mod schema;

use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::fmt::Write as _;
use std::rc::Rc;

use php2rs_compatibility_tools::value::{Key, PhpArray, Value, numeric};

pub use self::schema::{AnyOfItem, Expect, Processor, Schema};
use crate::dot_access_data::{Data, Mode};
use crate::exception::{Error, Result};

/// `Configuration`.
#[derive(Debug, Default)]
pub struct Configuration {
    user_config: Data,
    config_schemas: Vec<(String, Schema)>,
    final_config: Data,
    cache: HashMap<String, Value>,
}

/// A configuration shared by its owner and its readers.
pub type SharedConfiguration = Rc<RefCell<Configuration>>;

impl Configuration {
    /// `new Configuration($baseSchemas)`.
    pub fn new<K: Into<String>>(base_schemas: impl IntoIterator<Item = (K, Schema)>) -> Self {
        Self {
            config_schemas: base_schemas
                .into_iter()
                .map(|(k, s)| (k.into(), s))
                .collect(),
            ..Self::default()
        }
    }

    /// The configuration as a shared handle, for [`reader`].
    pub fn into_shared(self) -> SharedConfiguration {
        Rc::new(RefCell::new(self))
    }

    /// `addSchema($key, $schema)`.
    pub fn add_schema(&mut self, key: &str, schema: Schema) {
        self.invalidate();
        if let Some(entry) = self.config_schemas.iter_mut().find(|(k, _)| k == key) {
            entry.1 = schema;
        } else {
            self.config_schemas.push((key.to_owned(), schema));
        }
    }

    /// `merge($config)`.
    pub fn merge(&mut self, config: &PhpArray) {
        self.invalidate();
        self.user_config.import(config, Mode::Replace);
    }

    /// `set($key, $value)`.
    ///
    /// # Errors
    ///
    /// `UnknownOptionException` when the path cannot be set.
    pub fn set(&mut self, key: &str, value: impl Into<Value>) -> Result<()> {
        self.invalidate();
        self.user_config
            .set(key, value.into())
            .map_err(|e| Error::UnknownOption {
                path: key.to_owned(),
                message: e.message().to_owned(),
            })
    }

    /// `get($key)`.
    ///
    /// # Errors
    ///
    /// `UnknownOptionException` for an unknown option, `ValidationException`
    /// when the option's value does not match its schema.
    pub fn get(&mut self, key: &str) -> Result<Value> {
        if let Some(value) = self.cache.get(key) {
            return Ok(value.clone());
        }
        let unknown = |e: Error| match e {
            Error::InvalidPath(message) | Error::MissingPath { message, .. } => {
                Error::UnknownOption {
                    path: key.to_owned(),
                    message,
                }
            }
            other => other,
        };
        self.build(&get_top_level_key(key).map_err(unknown)?)?;
        let value = self.final_config.get(key).map_err(unknown)?;
        self.cache.insert(key.to_owned(), value.clone());
        Ok(value)
    }

    /// `exists($key)`.
    ///
    /// # Errors
    ///
    /// `ValidationException` when the option's value does not match its
    /// schema (upstream does not catch it either).
    pub fn exists(&mut self, key: &str) -> Result<bool> {
        if self.cache.contains_key(key) {
            return Ok(true);
        }
        let Ok(top) = get_top_level_key(key) else {
            return Ok(false);
        };
        match self.build(&top) {
            Ok(()) => Ok(self.final_config.has(key).unwrap_or(false)),
            Err(Error::InvalidPath(_) | Error::UnknownOption { .. }) => Ok(false),
            Err(e) => Err(e),
        }
    }

    fn invalidate(&mut self) {
        self.cache.clear();
        self.final_config = Data::default();
    }

    fn build(&mut self, top_level_key: &str) -> Result<()> {
        if self.final_config.has(top_level_key).unwrap_or(false) {
            return Ok(());
        }
        let Some(schema) = self
            .config_schemas
            .iter()
            .find(|(k, _)| k == top_level_key)
            .map(|(_, s)| s.clone())
        else {
            return Err(Error::UnknownOption {
                path: top_level_key.to_owned(),
                message: format!("Missing config schema for \"{top_level_key}\""),
            });
        };
        let mut user_data = PhpArray::new();
        if let Ok(value) = self.user_config.get(top_level_key) {
            user_data.insert(Key::from(top_level_key), value);
        }
        let mut processor = Processor::new();
        let processed = processor
            .process(
                &Expect::structure([(top_level_key, schema)]),
                Value::Array(user_data),
            )
            .map_err(|e| Error::Validation {
                message: e.messages.first().cloned().unwrap_or_default(),
                messages: e.messages,
            })?;
        // Deprecation warnings go to `@trigger_error()`, which is silent.
        if let Value::Array(processed) = processed {
            self.final_config.import(&processed, Mode::Replace);
        }
        Ok(())
    }
}

/// `getTopLevelKey($path)`.
fn get_top_level_key(path: &str) -> Result<String> {
    if path.is_empty() {
        return Err(Error::InvalidPath(
            "Path cannot be an empty string".to_owned(),
        ));
    }
    let path = path.replace('/', ".");
    Ok(path.split('.').next().unwrap_or_default().to_owned())
}

/// `ReadOnlyConfiguration` (`ConfigurationInterface`): the reader of a
/// shared configuration.
#[derive(Clone)]
pub struct ReadOnlyConfiguration(SharedConfiguration);

impl fmt::Debug for ReadOnlyConfiguration {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("ReadOnlyConfiguration")
            .finish_non_exhaustive()
    }
}

impl ReadOnlyConfiguration {
    /// `new ReadOnlyConfiguration($config)`.
    pub const fn new(config: SharedConfiguration) -> Self {
        Self(config)
    }

    /// `get($key)`.
    ///
    /// # Errors
    ///
    /// As [`Configuration::get`].
    pub fn get(&self, key: &str) -> Result<Value> {
        self.0.borrow_mut().get(key)
    }

    /// `exists($key)`.
    ///
    /// # Errors
    ///
    /// As [`Configuration::exists`].
    pub fn exists(&self, key: &str) -> Result<bool> {
        self.0.borrow_mut().exists(key)
    }
}

/// `reader()`: a read-only view of a shared configuration.
pub fn reader(config: &SharedConfiguration) -> ReadOnlyConfiguration {
    ReadOnlyConfiguration::new(Rc::clone(config))
}

/// `InvalidConfigurationException::forConfigOption($option, $valueGiven,
/// $description)`.
pub fn invalid_configuration_for_option(
    option: &str,
    value_given: &Value,
    description: Option<&str>,
) -> Error {
    let debug = match value_given {
        Value::Object(o) => o.class().to_owned(),
        other => print_r(other, 0),
    };
    let mut message = format!("Invalid config option for \"{option}\": {debug}");
    if let Some(description) = description {
        let _ = write!(message, " ({description})");
    }
    Error::InvalidConfiguration(message)
}

/// `print_r($value, true)`.
fn print_r(value: &Value, indent: usize) -> String {
    match value {
        Value::Null | Value::Bool(false) => String::new(),
        Value::Bool(true) => "1".to_owned(),
        Value::Int(i) => i.to_string(),
        Value::Float(f) => numeric::float_to_string(*f),
        Value::String(s) => s.to_string_lossy().into_owned(),
        Value::Array(array) => {
            let pad = " ".repeat(indent);
            let mut out = format!("Array\n{pad}(\n");
            for (key, val) in array.iter() {
                let key = String::from_utf8_lossy(&key.bytes()).into_owned();
                let _ = writeln!(out, "{pad}    [{key}] => {}", print_r(val, indent + 8));
            }
            let _ = writeln!(out, "{pad})");
            out
        }
        Value::Object(o) => format!(
            "{} Object\n{}(\n{})\n",
            o.class(),
            " ".repeat(indent),
            " ".repeat(indent)
        ),
        Value::Resource(_) => "Resource".to_owned(),
    }
}
