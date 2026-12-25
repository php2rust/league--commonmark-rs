//! The CommonMark inline nodes.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Node/Inline/AbstractWebResource.php src/Extension/CommonMark/Node/Inline/Code.php src/Extension/CommonMark/Node/Inline/Emphasis.php src/Extension/CommonMark/Node/Inline/HtmlInline.php src/Extension/CommonMark/Node/Inline/Image.php src/Extension/CommonMark/Node/Inline/Link.php src/Extension/CommonMark/Node/Inline/Strong.php src/Node/Inline/DelimitedInterface.php

use std::cell::{Ref, RefMut};

use php2rs_compatibility_tools::value::Value;

use crate::exception::Result;
use crate::extension::mention::Mention;
use crate::node::inline::{ABSTRACT_STRING_CONTAINER, Text};
use crate::node::{
    ABSTRACT_INLINE, Node, NodeValue, RAW_MARKUP_CONTAINER_INTERFACE, STRING_CONTAINER_INTERFACE,
};

/// `League\CommonMark\Node\Inline\DelimitedInterface`.
pub const DELIMITED_INTERFACE: &str = "League\\CommonMark\\Node\\Inline\\DelimitedInterface";
/// `League\CommonMark\Extension\CommonMark\Node\Inline\AbstractWebResource`.
pub const ABSTRACT_WEB_RESOURCE: &str =
    "League\\CommonMark\\Extension\\CommonMark\\Node\\Inline\\AbstractWebResource";
/// `League\CommonMark\Extension\CommonMark\Node\Inline\Code`.
pub const CODE: &str = "League\\CommonMark\\Extension\\CommonMark\\Node\\Inline\\Code";
/// `League\CommonMark\Extension\CommonMark\Node\Inline\Emphasis`.
pub const EMPHASIS: &str = "League\\CommonMark\\Extension\\CommonMark\\Node\\Inline\\Emphasis";
/// `League\CommonMark\Extension\CommonMark\Node\Inline\HtmlInline`.
pub const HTML_INLINE: &str = "League\\CommonMark\\Extension\\CommonMark\\Node\\Inline\\HtmlInline";
/// `League\CommonMark\Extension\CommonMark\Node\Inline\Image`.
pub const IMAGE: &str = "League\\CommonMark\\Extension\\CommonMark\\Node\\Inline\\Image";
/// `League\CommonMark\Extension\CommonMark\Node\Inline\Link`.
pub const LINK: &str = "League\\CommonMark\\Extension\\CommonMark\\Node\\Inline\\Link";
/// `League\CommonMark\Extension\CommonMark\Node\Inline\Strong`.
pub const STRONG: &str = "League\\CommonMark\\Extension\\CommonMark\\Node\\Inline\\Strong";

/// The opening and closing delimiter of an inline made from delimiters
/// (`DelimitedInterface`).
pub trait Delimited {
    /// `getOpeningDelimiter()`.
    fn get_opening_delimiter(&self) -> &str;
    /// `getClosingDelimiter()`.
    fn get_closing_delimiter(&self) -> &str;
}

/// `Code`: inline code.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Code {
    /// `$literal`.
    pub literal: String,
}

impl Code {
    /// `new Code($contents)`.
    pub fn node(contents: impl Into<String>) -> Node {
        Node::new(Self {
            literal: contents.into(),
        })
    }
}

impl NodeValue for Code {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("literal", Value::from(self.literal.as_str()))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[CODE, ABSTRACT_STRING_CONTAINER, ABSTRACT_INLINE]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[STRING_CONTAINER_INTERFACE]
    }

    fn literal(&self) -> Option<&str> {
        Some(&self.literal)
    }

    fn set_literal(&mut self, literal: String) {
        self.literal = literal;
    }
}

/// `HtmlInline`: inline raw HTML.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HtmlInline {
    /// `$literal`.
    pub literal: String,
}

impl HtmlInline {
    /// `new HtmlInline($contents)`.
    pub fn node(contents: impl Into<String>) -> Node {
        Node::new(Self {
            literal: contents.into(),
        })
    }
}

impl NodeValue for HtmlInline {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("literal", Value::from(self.literal.as_str()))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[HTML_INLINE, ABSTRACT_STRING_CONTAINER, ABSTRACT_INLINE]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[STRING_CONTAINER_INTERFACE, RAW_MARKUP_CONTAINER_INTERFACE]
    }

    fn literal(&self) -> Option<&str> {
        Some(&self.literal)
    }

    fn set_literal(&mut self, literal: String) {
        self.literal = literal;
    }
}

/// `Emphasis`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Emphasis {
    delimiter: String,
}

impl Emphasis {
    /// `new Emphasis($delimiter)` (the default is `_`).
    pub fn node(delimiter: Option<&str>) -> Node {
        Node::new(Self {
            delimiter: delimiter.unwrap_or("_").to_owned(),
        })
    }
}

impl Delimited for Emphasis {
    fn get_opening_delimiter(&self) -> &str {
        &self.delimiter
    }

    fn get_closing_delimiter(&self) -> &str {
        &self.delimiter
    }
}

impl NodeValue for Emphasis {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("delimiter", Value::from(self.delimiter.as_str()))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[EMPHASIS, ABSTRACT_INLINE]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[DELIMITED_INTERFACE]
    }
}

/// `Strong`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Strong {
    delimiter: String,
}

impl Strong {
    /// `new Strong($delimiter)` (the default is `**`).
    pub fn node(delimiter: Option<&str>) -> Node {
        Node::new(Self {
            delimiter: delimiter.unwrap_or("**").to_owned(),
        })
    }
}

impl Delimited for Strong {
    fn get_opening_delimiter(&self) -> &str {
        &self.delimiter
    }

    fn get_closing_delimiter(&self) -> &str {
        &self.delimiter
    }
}

impl NodeValue for Strong {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        vec![("delimiter", Value::from(self.delimiter.as_str()))]
    }

    fn class_chain(&self) -> &'static [&'static str] {
        &[STRONG, ABSTRACT_INLINE]
    }

    fn interfaces(&self) -> &'static [&'static str] {
        &[DELIMITED_INTERFACE]
    }
}

/// `Link`, and `Image` with `image` set: an `AbstractWebResource` with a
/// title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    /// `$url`.
    pub url: String,
    title: Option<String>,
    image: bool,
}

/// `Image`: the same properties as [`Link`].
pub type Image = Link;

impl Link {
    /// `new Link($url, $label, $title)`.
    pub fn node(
        url: impl Into<String>,
        label: Option<&str>,
        title: Option<String>,
    ) -> Result<Node> {
        Self::make(url.into(), label, title, false)
    }

    /// `new Image($url, $label, $title)`.
    pub fn image(
        url: impl Into<String>,
        label: Option<&str>,
        title: Option<String>,
    ) -> Result<Node> {
        Self::make(url.into(), label, title, true)
    }

    /// The properties of a `Link` (`new Link($url, null, $title)` without
    /// its node), for a class that extends `Link`.
    pub fn new(url: impl Into<String>, title: Option<String>) -> Self {
        Self {
            url: url.into(),
            title,
            image: false,
        }
    }

    /// The `Link` or `Image` properties of a node that is one, or that is
    /// of a class extending `Link` (`Mention`).
    pub fn of(node: &Node) -> Option<Ref<'_, Self>> {
        Ref::filter_map(node.value(), |value| {
            let value = value.as_any();
            value
                .downcast_ref::<Self>()
                .or_else(|| value.downcast_ref::<Mention>().map(Mention::link))
        })
        .ok()
    }

    /// [`Link::of`], to change them.
    pub fn of_mut(node: &Node) -> Option<RefMut<'_, Self>> {
        RefMut::filter_map(node.value_mut(), |value| {
            if value.as_any().is::<Self>() {
                value.as_any_mut().downcast_mut::<Self>()
            } else {
                value
                    .as_any_mut()
                    .downcast_mut::<Mention>()
                    .map(Mention::link_mut)
            }
        })
        .ok()
    }

    fn make(url: String, label: Option<&str>, title: Option<String>, image: bool) -> Result<Node> {
        let node = Node::new(Self { url, title, image });
        if let Some(label) = label
            && !label.is_empty()
        {
            node.append_child(&Text::node(label))?;
        }
        Ok(node)
    }

    /// Whether this is an `Image`.
    pub const fn is_image(&self) -> bool {
        self.image
    }

    /// `getTitle()`: `None` for an empty title.
    pub fn get_title(&self) -> Option<&str> {
        self.title.as_deref().filter(|t| !t.is_empty())
    }

    /// `setTitle($title)`.
    pub fn set_title(&mut self, title: Option<String>) {
        self.title = title;
    }
}

impl NodeValue for Link {
    fn properties(&self) -> Vec<(&'static str, Value)> {
        let mut properties = Vec::new();
        if let Some(title) = &self.title {
            properties.push(("title", Value::from(title.as_str())));
        }
        properties.push(("url", Value::from(self.url.as_str())));
        properties
    }

    fn class_chain(&self) -> &'static [&'static str] {
        if self.image {
            &[IMAGE, ABSTRACT_WEB_RESOURCE, ABSTRACT_INLINE]
        } else {
            &[LINK, ABSTRACT_WEB_RESOURCE, ABSTRACT_INLINE]
        }
    }
}
