//! `Dflydev\DotAccessData\Data`: an array read and written by paths such
//! as `attributes/class` or `a.b.c`.
//!
//! Upstream: dflydev/dot-access-data src/Data.php src/DataInterface.php src/Util.php src/Exception/DataException.php src/Exception/InvalidPathException.php src/Exception/MissingPathException.php

use php2rs_compatibility_tools::value::{Key, PhpArray, Value};

use crate::exception::{Error, Result};

/// How [`Data::import`] merges (`DataInterface::REPLACE` ...).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// `DataInterface::PRESERVE = 0`: keep the existing values.
    Preserve,
    /// `DataInterface::REPLACE = 1`: replace them.
    Replace,
    /// `DataInterface::MERGE = 2`: replace them, but concatenate lists.
    Merge,
}

/// `Data`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Data {
    data: PhpArray,
}

/// `keyToPathArray()`.
fn key_to_path_array(path: &str) -> Result<Vec<Key>> {
    if path.is_empty() {
        return Err(Error::InvalidPath(
            "Path cannot be an empty string".to_owned(),
        ));
    }

    Ok(path
        .replace('/', ".")
        .split('.')
        .map(|k| Key::from_bytes(k.as_bytes()))
        .collect())
}

/// `formatPath()`.
fn format_path(path: &[Key]) -> String {
    path.iter()
        .map(|k| String::from_utf8_lossy(&k.bytes()).into_owned())
        .collect::<Vec<_>>()
        .join(" » ")
}

/// `isset($array[$key])`.
fn isset(array: &PhpArray, key: &Key) -> bool {
    array.get(key).is_some_and(|v| !matches!(v, Value::Null))
}

/// `$value[$key]` used as an array to write into: PHP turns a null into
/// an array; a scalar cannot be indexed.
fn as_array_mut(value: &mut Value) -> Result<&mut PhpArray> {
    if matches!(value, Value::Null) {
        *value = Value::Array(PhpArray::new());
    }
    match value {
        Value::Array(array) => Ok(array),
        _ => Err(Error::Php {
            class: "Error",
            message: "Cannot use a scalar value as an array".to_owned(),
        }),
    }
}

impl Data {
    /// `new Data($data)`.
    pub const fn new(data: PhpArray) -> Self {
        Self { data }
    }

    /// `append($key, $value)`: adds `value` to the list at `key`, turning
    /// a value there into a list first.
    pub fn append(&mut self, key: &str, value: Value) -> Result<()> {
        let mut key_path = key_to_path_array(key)?;
        let Some(end_key) = key_path.pop() else {
            return Ok(());
        };
        let mut current = &mut self.data;
        for current_key in key_path {
            if !isset(current, &current_key) {
                current.insert(current_key.clone(), Value::Array(PhpArray::new()));
            }
            let Some(next) = current.get_mut(&current_key) else {
                return Ok(());
            };
            current = as_array_mut(next)?;
        }

        if !isset(current, &end_key) {
            current.insert(end_key.clone(), Value::Array(PhpArray::new()));
        }
        let Some(slot) = current.get_mut(&end_key) else {
            return Ok(());
        };
        if !matches!(slot, Value::Array(_)) {
            // Promote this key to an array.
            *slot = Value::Array(PhpArray::list([slot.clone()]));
        }
        if let Value::Array(list) = slot {
            list.push(value).map_err(|_| Error::Php {
                class: "Error",
                message: "Cannot add element to the array as the next element is already occupied"
                    .to_owned(),
            })?;
        }
        Ok(())
    }

    /// `set($key, $value)`.
    pub fn set(&mut self, key: &str, value: Value) -> Result<()> {
        let mut key_path = key_to_path_array(key)?;
        let Some(end_key) = key_path.pop() else {
            return Ok(());
        };
        let full_path = key_to_path_array(key)?;
        let mut current = &mut self.data;
        for current_key in key_path {
            if !isset(current, &current_key) {
                current.insert(current_key.clone(), Value::Array(PhpArray::new()));
            }
            let Some(next) = current.get_mut(&current_key) else {
                return Ok(());
            };
            let Value::Array(array) = next else {
                return Err(Error::Data(format!(
                    "Key path \"{}\" within \"{}\" cannot be indexed into (is not an array)",
                    String::from_utf8_lossy(&current_key.bytes()),
                    format_path(&full_path)
                )));
            };
            current = array;
        }
        current.insert(end_key, value);
        Ok(())
    }

    /// `remove($key)`.
    pub fn remove(&mut self, key: &str) -> Result<()> {
        let mut key_path = key_to_path_array(key)?;
        let Some(end_key) = key_path.pop() else {
            return Ok(());
        };
        let mut current = &mut self.data;
        for current_key in key_path {
            if !isset(current, &current_key) {
                return Ok(());
            }
            let Some(next) = current.get_mut(&current_key) else {
                return Ok(());
            };
            current = as_array_mut(next)?;
        }
        current.remove(&end_key);
        Ok(())
    }

    /// The value at `key`, `None` when the path does not exist.
    fn find(&self, key_path: &[Key]) -> Option<&Value> {
        let mut current: Option<&Value> = None;
        let mut array = &self.data;
        for current_key in key_path {
            if let Some(value) = current {
                let Value::Array(a) = value else {
                    return None;
                };
                array = a;
            }
            current = Some(array.get(current_key)?);
        }
        current
    }

    /// `get($key)` without a default: the value (`null` when it is null),
    /// or a `MissingPathException`.
    pub fn get(&self, key: &str) -> Result<Value> {
        let key_path = key_to_path_array(key)?;
        self.find(&key_path)
            .cloned()
            .ok_or_else(|| Error::MissingPath {
                path: key.to_owned(),
                message: format!(
                    "No data exists at the given path: \"{}\"",
                    format_path(&key_path)
                ),
            })
    }

    /// `get($key, $default)`: `default` when the path does not exist or
    /// holds null.
    pub fn get_or(&self, key: &str, default: Value) -> Result<Value> {
        let key_path = key_to_path_array(key)?;
        Ok(match self.find(&key_path) {
            Some(Value::Null) | None => default,
            Some(value) => value.clone(),
        })
    }

    /// `has($key)`.
    pub fn has(&self, key: &str) -> Result<bool> {
        let key_path = key_to_path_array(key)?;
        Ok(self.find(&key_path).is_some())
    }

    /// `getData($key)`.
    pub fn get_data(&self, key: &str) -> Result<Self> {
        let value = self.get(key)?;
        if let Value::Array(array) = &value
            && is_assoc(array)
        {
            return Ok(Self::new(array.clone()));
        }

        Err(Error::Data(format!(
            "Value at \"{}\" could not be represented as a DataInterface",
            format_path(&key_to_path_array(key)?)
        )))
    }

    /// `import($data, $mode)`.
    pub fn import(&mut self, data: &PhpArray, mode: Mode) {
        let merged = merge_assoc_array(
            &Value::Array(self.data.clone()),
            &Value::Array(data.clone()),
            mode,
        );
        if let Value::Array(array) = merged {
            self.data = array;
        }
    }

    /// `importData($data, $mode)`.
    pub fn import_data(&mut self, data: &Self, mode: Mode) {
        self.import(&data.data, mode);
    }

    /// `export()`.
    pub fn export(&self) -> PhpArray {
        self.data.clone()
    }
}

/// `Util::isAssoc($arr)`: empty, or every key is a string.
pub fn is_assoc(array: &PhpArray) -> bool {
    array.is_empty() || array.keys().all(|k| matches!(k, Key::Str(_)))
}

/// `Util::isList($value)`.
fn is_list(value: &Value) -> bool {
    matches!(value, Value::Array(a) if a.is_list())
}

/// `Util::mergeAssocArray($to, $from, $mode)`.
pub fn merge_assoc_array(to: &Value, from: &Value, mode: Mode) -> Value {
    if mode == Mode::Merge
        && is_list(to)
        && is_list(from)
        && let (Value::Array(to), Value::Array(from)) = (to, from)
    {
        // array_merge() of two lists: the values of both, renumbered.
        return Value::Array(PhpArray::list(to.values().chain(from.values()).cloned()));
    }

    if let (Value::Array(to), Value::Array(from)) = (to, from) {
        let mut to = to.clone();
        for (k, v) in from.iter() {
            if isset(&to, k) {
                let merged = to.get(k).map_or_else(
                    || v.clone(),
                    |existing| merge_assoc_array(existing, v, mode),
                );
                to.insert(k.clone(), merged);
            } else {
                to.insert(k.clone(), v.clone());
            }
        }

        return Value::Array(to);
    }

    if mode == Mode::Preserve {
        to.clone()
    } else {
        from.clone()
    }
}
