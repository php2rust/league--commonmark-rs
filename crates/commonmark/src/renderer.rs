//! Rendering: the node renderer interfaces and the HTML renderer.
//!
//! Upstream: league/commonmark src/Renderer/NodeRendererInterface.php src/Renderer/ChildNodeRendererInterface.php src/Renderer/DocumentRendererInterface.php src/Renderer/MarkdownRendererInterface.php src/Renderer/HtmlDecorator.php src/Xml/XmlNodeRendererInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "renderers are shared like PHP objects by the environment and decorators"
)]

pub mod block;
pub mod html_renderer;
pub mod inline;

use std::cell::RefCell;
use std::fmt;
use std::rc::Rc;

use php2rs_compatibility_tools::value::{Value, ops};

pub use self::html_renderer::HtmlRenderer;
use crate::config::ReadOnlyConfiguration;
use crate::environment::{Aware, WeakEnvironment};
use crate::exception::{Error, Result};
use crate::node::Node;
use crate::output::RenderedContent;
use crate::util::html_element::{AttributeValue, Closing, Html, HtmlElement};

/// `NodeRendererInterface` (with the optional `XmlNodeRendererInterface`).
pub trait NodeRendererInterface: Aware + fmt::Debug {
    /// `render($node, $childRenderer)`: the markup (`\Stringable|string`),
    /// or `None` (`null`) to let the next renderer try.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` if the wrong type of Node is provided,
    /// or the error of a child renderer.
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>>;

    /// The renderer as an `XmlNodeRendererInterface`, when it is one.
    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        None
    }
}

/// A node renderer as the environment keeps it.
pub type SharedNodeRenderer = Rc<dyn NodeRendererInterface>;

/// `XmlNodeRendererInterface`.
pub trait XmlNodeRendererInterface {
    /// `getXmlTagName($node)`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` if the wrong type of Node is provided.
    fn get_xml_tag_name(&self, node: &Node) -> Result<String>;

    /// `getXmlAttributes($node)`: names and scalar values.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` if the wrong type of Node is provided.
    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>>;
}

/// `ChildNodeRendererInterface`.
pub trait ChildNodeRendererInterface {
    /// `renderNodes($nodes)`.
    ///
    /// # Errors
    ///
    /// `NoMatchingRendererException`, or the error of a renderer.
    fn render_nodes(&self, nodes: &[Node]) -> Result<String>;

    /// `getBlockSeparator()`.
    ///
    /// # Errors
    ///
    /// When the option cannot be read.
    fn get_block_separator(&self) -> Result<String>;

    /// `getInnerSeparator()`.
    ///
    /// # Errors
    ///
    /// When the option cannot be read.
    fn get_inner_separator(&self) -> Result<String>;
}

/// `DocumentRendererInterface` (`MarkdownRendererInterface`).
pub trait DocumentRendererInterface {
    /// `renderDocument($document)`.
    ///
    /// # Errors
    ///
    /// The error of a renderer or an event listener.
    fn render_document(&self, document: &Node) -> Result<RenderedContent>;
}

/// `HtmlDecorator`: wraps what another renderer returns in an element.
#[derive(Debug)]
pub struct HtmlDecorator {
    inner: SharedNodeRenderer,
    tag: String,
    attributes: Vec<(String, AttributeValue)>,
    self_closing: bool,
}

impl HtmlDecorator {
    /// `new HtmlDecorator($inner, $tag, $attributes, $selfClosing)`.
    pub fn new(
        inner: SharedNodeRenderer,
        tag: &str,
        attributes: Vec<(String, AttributeValue)>,
        self_closing: bool,
    ) -> Self {
        Self {
            inner,
            tag: tag.to_owned(),
            attributes,
            self_closing,
        }
    }
}

impl Aware for HtmlDecorator {
    fn set_environment(&self, environment: &WeakEnvironment) {
        self.inner.set_environment(environment);
    }

    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.inner.set_configuration(configuration)
    }
}

impl NodeRendererInterface for HtmlDecorator {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        let Some(contents) = self.inner.render(node, child_renderer)? else {
            return Ok(None);
        };
        let closing = if self.self_closing {
            Closing::SelfClosing
        } else {
            Closing::Normal
        };
        Ok(Some(
            HtmlElement::new(&self.tag, self.attributes.clone(), contents, closing).into(),
        ))
    }
}

/// A string option of the configuration (`(string)` of its value).
pub(crate) fn string_option(configuration: &ReadOnlyConfiguration, key: &str) -> Result<String> {
    let value = configuration.get(key)?;
    Ok(ops::to_string(&value).map_or_default(|s| s.to_string_lossy().into_owned()))
}

/// Implements `XmlNodeRendererInterface` for a renderer whose XML element
/// has a fixed name and no attributes.
macro_rules! xml_tag {
    ($type:ty, $tag:literal) => {
        impl $crate::renderer::XmlNodeRendererInterface for $type {
            fn get_xml_tag_name(
                &self,
                _node: &$crate::node::Node,
            ) -> $crate::exception::Result<String> {
                Ok($tag.to_owned())
            }

            fn get_xml_attributes(
                &self,
                _node: &$crate::node::Node,
            ) -> $crate::exception::Result<Vec<(String, Value)>> {
                Ok(Vec::new())
            }
        }
    };
}

pub(crate) use xml_tag;

/// A configuration a renderer receives through [`Aware`], read later.
#[derive(Debug, Default)]
pub struct ConfigurationSlot(RefCell<Option<ReadOnlyConfiguration>>);

impl ConfigurationSlot {
    /// Keeps `configuration`.
    pub fn set(&self, configuration: &ReadOnlyConfiguration) {
        *self.0.borrow_mut() = Some(configuration.clone());
    }

    /// `$this->config->get($key)`.
    ///
    /// # Errors
    ///
    /// PHP's `Error` when no configuration was given (`$class` names the
    /// class), or when the option cannot be read.
    pub fn get(&self, class: &str, key: &str) -> Result<Value> {
        let config = self.0.borrow();
        let config = config.as_ref().ok_or_else(|| Error::Php {
            class: "Error",
            message: format!(
                "Typed property {class}::$config must not be accessed before initialization"
            ),
        })?;
        config.get(key)
    }
}
