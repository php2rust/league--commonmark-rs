//! `HtmlElement` and the rendered markup renderers return
//! (`\Stringable|string`).
//!
//! Upstream: league/commonmark src/Util/HtmlElement.php

use std::fmt;

use php2rs_compatibility_tools::value::{PhpArray, Value, ops};

use super::xml;

/// An attribute's value: `true` writes the bare name, `false` leaves the
/// attribute out, a string is escaped into `name="value"`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttributeValue {
    /// `true` or `false`.
    Bool(bool),
    /// A string.
    Str(String),
}

impl From<&str> for AttributeValue {
    fn from(value: &str) -> Self {
        Self::Str(value.to_owned())
    }
}

impl From<String> for AttributeValue {
    fn from(value: String) -> Self {
        Self::Str(value)
    }
}

impl From<bool> for AttributeValue {
    fn from(value: bool) -> Self {
        Self::Bool(value)
    }
}

impl From<Vec<String>> for AttributeValue {
    /// An array value: its unique values joined by spaces.
    fn from(values: Vec<String>) -> Self {
        let mut unique: Vec<String> = Vec::with_capacity(values.len());
        for value in values {
            if !unique.contains(&value) {
                unique.push(value);
            }
        }
        Self::Str(unique.join(" "))
    }
}

impl From<&[&str]> for AttributeValue {
    fn from(values: &[&str]) -> Self {
        values
            .iter()
            .map(|v| (*v).to_owned())
            .collect::<Vec<_>>()
            .into()
    }
}

/// Rendered markup: a string, an element, or a list of them (what
/// renderers return and what an element contains).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Html {
    /// A string, written as it is.
    Text(String),
    /// An element.
    Element(Box<HtmlElement>),
    /// A list, written one after the other (`implode('', ...)`).
    List(Vec<Self>),
}

impl Html {
    /// `''`.
    pub const fn empty() -> Self {
        Self::Text(String::new())
    }

    /// Whether it is the string `''` (`=== ''`).
    pub const fn is_empty_string(&self) -> bool {
        matches!(self, Self::Text(t) if t.is_empty())
    }
}

impl fmt::Display for Html {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Text(text) => f.write_str(text),
            Self::Element(element) => element.fmt(f),
            Self::List(items) => items.iter().try_for_each(|item| item.fmt(f)),
        }
    }
}

impl From<&str> for Html {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

impl From<String> for Html {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<HtmlElement> for Html {
    fn from(value: HtmlElement) -> Self {
        Self::Element(Box::new(value))
    }
}

impl From<Vec<Self>> for Html {
    fn from(value: Vec<Self>) -> Self {
        Self::List(value)
    }
}

/// `HtmlElement`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HtmlElement {
    tag_name: String,
    attributes: Vec<(String, AttributeValue)>,
    contents: Html,
    self_closing: bool,
}

/// Whether an element is written as `<tag />` when it has no contents.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Closing {
    /// `<tag></tag>`.
    Normal,
    /// `<tag />` (`<input>` for an input).
    SelfClosing,
}

impl HtmlElement {
    /// `new HtmlElement($tagName, $attributes, $contents, $selfClosing)`.
    pub fn new(
        tag_name: &str,
        attributes: impl IntoIterator<Item = (String, AttributeValue)>,
        contents: impl Into<Html>,
        closing: Closing,
    ) -> Self {
        let mut element = Self {
            tag_name: tag_name.to_owned(),
            attributes: Vec::new(),
            contents: Html::empty(),
            self_closing: closing == Closing::SelfClosing,
        };
        for (name, value) in attributes {
            element.set_attribute(&name, value);
        }
        element.set_contents(contents);
        element
    }

    /// `new HtmlElement($tagName)`.
    pub fn tag(tag_name: &str) -> Self {
        Self::new(tag_name, [], Html::empty(), Closing::Normal)
    }

    /// `getTagName()`.
    pub fn get_tag_name(&self) -> &str {
        &self.tag_name
    }

    /// `getAllAttributes()`.
    pub fn get_all_attributes(&self) -> &[(String, AttributeValue)] {
        &self.attributes
    }

    /// `getAttribute($key)`.
    pub fn get_attribute(&self, key: &str) -> Option<&AttributeValue> {
        self.attributes
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    /// `setAttribute($key, $value)`.
    pub fn set_attribute(&mut self, key: &str, value: impl Into<AttributeValue>) -> &mut Self {
        let value = value.into();
        if let Some(slot) = self.attributes.iter_mut().find(|(k, _)| k == key) {
            slot.1 = value;
        } else {
            self.attributes.push((key.to_owned(), value));
        }
        self
    }

    /// `getContents(false)`.
    pub const fn get_contents(&self) -> &Html {
        &self.contents
    }

    /// `getContents(true)`.
    pub fn get_contents_as_string(&self) -> String {
        self.contents.to_string()
    }

    /// `setContents($contents)`.
    pub fn set_contents(&mut self, contents: impl Into<Html>) -> &mut Self {
        self.contents = contents.into();
        self
    }
}

impl fmt::Display for HtmlElement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "<{}", self.tag_name)?;

        for (key, value) in &self.attributes {
            match value {
                AttributeValue::Bool(true) => write!(f, " {key}")?,
                AttributeValue::Bool(false) => {}
                AttributeValue::Str(value) => write!(f, " {key}=\"{}\"", xml::escape(value))?,
            }
        }

        if !self.contents.is_empty_string() {
            write!(f, ">{}</{}>", self.contents, self.tag_name)
        } else if self.self_closing && self.tag_name == "input" {
            f.write_str(">")
        } else if self.self_closing {
            f.write_str(" />")
        } else {
            write!(f, "></{}>", self.tag_name)
        }
    }
}

/// The attributes of a node's `attributes` data (`array<string,
/// string|string[]|bool>`), as `new HtmlElement()` takes them.
pub fn attributes_from_array(attributes: &PhpArray) -> Vec<(String, AttributeValue)> {
    attributes
        .iter()
        .map(|(key, value)| {
            let name = String::from_utf8_lossy(&key.bytes()).into_owned();
            let value = match value {
                Value::Bool(flag) => AttributeValue::Bool(*flag),
                Value::Array(values) => values
                    .iter()
                    .map(|(_, v)| php_string(v))
                    .collect::<Vec<_>>()
                    .into(),
                other => AttributeValue::Str(php_string(other)),
            };
            (name, value)
        })
        .collect()
}

fn php_string(value: &Value) -> String {
    ops::to_string(value).map_or_default(|s| s.to_string_lossy().into_owned())
}
