//! The footnote renderers.
//!
//! Upstream: league/commonmark src/Extension/Footnote/Renderer/FootnoteBackrefRenderer.php src/Extension/Footnote/Renderer/FootnoteContainerRenderer.php src/Extension/Footnote/Renderer/FootnoteRefRenderer.php src/Extension/Footnote/Renderer/FootnoteRenderer.php

use php2rs_compatibility_tools::value::{Value, ops};

use super::node::{
    FOOTNOTE, FOOTNOTE_BACKREF, FOOTNOTE_CONTAINER, FOOTNOTE_REF, Footnote, FootnoteBackref,
    FootnoteRef,
};
use crate::config::ReadOnlyConfiguration;
use crate::environment::Aware;
use crate::exception::Result;
use crate::node::Node;
use crate::reference::Reference;
use crate::renderer::{
    ChildNodeRendererInterface, ConfigurationSlot, NodeRendererInterface, XmlNodeRendererInterface,
};
use crate::util::html_element::{Closing, Html, HtmlElement, attributes_from_array};
use crate::util::mb;

/// `FootnoteBackrefRenderer::DEFAULT_SYMBOL`.
pub const DEFAULT_SYMBOL: &str = "↩";

/// `(string) $value`.
fn to_string(value: &Value) -> String {
    ops::to_string(value).map_or_default(|s| s.to_string_lossy().into_owned())
}

/// `htmlspecialchars($string)` (`ENT_QUOTES | ENT_SUBSTITUTE`).
fn htmlspecialchars(string: &str) -> String {
    let mut escaped = String::with_capacity(string.len());
    for c in string.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '"' => escaped.push_str("&quot;"),
            '\'' => escaped.push_str("&#039;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

/// The link to a footnote or a reference: the configured prefix is
/// emitted verbatim in the target's id, so only the label is lowercased.
fn href(destination: &str, href_prefix: &str) -> String {
    destination.strip_prefix(href_prefix).map_or_else(
        || mb::strtolower(destination),
        |label| format!("{href_prefix}{}", mb::strtolower(label)),
    )
}

/// The reference of a footnote node.
fn reference_of(node: &Node) -> Reference {
    if let Some(footnote) = node.downcast::<Footnote>() {
        return footnote.get_reference().clone();
    }
    if let Some(footnote_ref) = node.downcast::<FootnoteRef>() {
        return footnote_ref.get_reference().clone();
    }
    node.downcast::<FootnoteBackref>().map_or_else(
        || Reference::new("", "", ""),
        |backref| backref.get_reference().clone(),
    )
}

/// The `reference` attribute of a footnote node's XML element.
fn reference_attribute(class: &str, node: &Node) -> Result<Vec<(String, Value)>> {
    Node::assert_instance_of(class, node)?;

    Ok(vec![(
        "reference".to_owned(),
        Value::from(reference_of(node).get_label()),
    )])
}

/// `FootnoteBackrefRenderer`.
#[derive(Debug, Default)]
pub struct FootnoteBackrefRenderer {
    config: ConfigurationSlot,
}

const FOOTNOTE_BACKREF_RENDERER: &str =
    "League\\CommonMark\\Extension\\Footnote\\Renderer\\FootnoteBackrefRenderer";

impl Aware for FootnoteBackrefRenderer {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl NodeRendererInterface for FootnoteBackrefRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(FOOTNOTE_BACKREF, node)?;

        let get = |key: &str| self.config.get(FOOTNOTE_BACKREF_RENDERER, key);

        let mut attrs = node.data().get_data("attributes")?;

        attrs.append("class", get("footnote/backref_class")?)?;
        attrs.set("rev", Value::from("footnote"))?;

        // The configured prefix is emitted verbatim in the target's id, so
        // only lowercase the label.
        let destination = reference_of(node).get_destination().to_owned();
        let href_prefix = format!("#{}", to_string(&get("footnote/ref_id_prefix")?));
        attrs.set("href", Value::from(href(&destination, &href_prefix)))?;
        attrs.set("role", Value::from("doc-backlink"))?;

        let symbol = to_string(&get("footnote/backref_symbol")?);

        Ok(Some(Html::from(format!(
            "&nbsp;{}",
            HtmlElement::new(
                "a",
                attributes_from_array(&attrs.export()),
                htmlspecialchars(&symbol),
                Closing::SelfClosing,
            )
        ))))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for FootnoteBackrefRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("footnote_backref".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        reference_attribute(FOOTNOTE_BACKREF, node)
    }
}

/// `FootnoteContainerRenderer`.
#[derive(Debug, Default)]
pub struct FootnoteContainerRenderer {
    config: ConfigurationSlot,
}

const FOOTNOTE_CONTAINER_RENDERER: &str =
    "League\\CommonMark\\Extension\\Footnote\\Renderer\\FootnoteContainerRenderer";

impl Aware for FootnoteContainerRenderer {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl NodeRendererInterface for FootnoteContainerRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(FOOTNOTE_CONTAINER, node)?;

        let get = |key: &str| self.config.get(FOOTNOTE_CONTAINER_RENDERER, key);

        let mut attrs = node.data().get_data("attributes")?;

        attrs.append("class", get("footnote/container_class")?)?;
        attrs.set("role", Value::from("doc-endnotes"))?;

        let mut contents: Html = HtmlElement::new(
            "ol",
            [],
            child_renderer.render_nodes(&node.children())?,
            Closing::Normal,
        )
        .into();

        if get("footnote/container_add_hr")?.is_truthy() {
            contents = Html::from(vec![
                HtmlElement::new("hr", [], Html::empty(), Closing::SelfClosing).into(),
                contents,
            ]);
        }

        Ok(Some(
            HtmlElement::new(
                "div",
                attributes_from_array(&attrs.export()),
                contents,
                Closing::Normal,
            )
            .into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for FootnoteContainerRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("footnote_container".to_owned())
    }

    fn get_xml_attributes(&self, _node: &Node) -> Result<Vec<(String, Value)>> {
        Ok(Vec::new())
    }
}

/// `FootnoteRefRenderer`.
#[derive(Debug, Default)]
pub struct FootnoteRefRenderer {
    config: ConfigurationSlot,
}

const FOOTNOTE_REF_RENDERER: &str =
    "League\\CommonMark\\Extension\\Footnote\\Renderer\\FootnoteRefRenderer";

impl Aware for FootnoteRefRenderer {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl NodeRendererInterface for FootnoteRefRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(FOOTNOTE_REF, node)?;

        let get = |key: &str| self.config.get(FOOTNOTE_REF_RENDERER, key);

        let mut attrs = node.data().get_data("attributes")?;
        attrs.append("class", get("footnote/ref_class")?)?;

        // The configured prefix is emitted verbatim in the target's id, so
        // only lowercase the label.
        let reference = reference_of(node);
        let href_prefix = format!("#{}", to_string(&get("footnote/footnote_id_prefix")?));
        attrs.set(
            "href",
            Value::from(href(reference.get_destination(), &href_prefix)),
        )?;
        attrs.set("role", Value::from("doc-noteref"))?;

        let id_prefix = to_string(&get("footnote/ref_id_prefix")?);

        Ok(Some(
            HtmlElement::new(
                "sup",
                [(
                    "id".to_owned(),
                    format!("{id_prefix}{}", mb::strtolower(reference.get_label())).into(),
                )],
                HtmlElement::new(
                    "a",
                    attributes_from_array(&attrs.export()),
                    reference.get_title(),
                    Closing::Normal,
                ),
                Closing::SelfClosing,
            )
            .into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for FootnoteRefRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("footnote_ref".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        reference_attribute(FOOTNOTE_REF, node)
    }
}

/// `FootnoteRenderer`.
#[derive(Debug, Default)]
pub struct FootnoteRenderer {
    config: ConfigurationSlot,
}

const FOOTNOTE_RENDERER: &str =
    "League\\CommonMark\\Extension\\Footnote\\Renderer\\FootnoteRenderer";

impl Aware for FootnoteRenderer {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl NodeRendererInterface for FootnoteRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(FOOTNOTE, node)?;

        let get = |key: &str| self.config.get(FOOTNOTE_RENDERER, key);

        let mut attrs = node.data().get_data("attributes")?;
        attrs.append("class", get("footnote/footnote_class")?)?;
        attrs.set(
            "id",
            Value::from(format!(
                "{}{}",
                to_string(&get("footnote/footnote_id_prefix")?),
                mb::strtolower(reference_of(node).get_label())
            )),
        )?;
        attrs.set("role", Value::from("doc-endnote"))?;

        Ok(Some(
            HtmlElement::new(
                "li",
                attributes_from_array(&attrs.export()),
                child_renderer.render_nodes(&node.children())?,
                Closing::SelfClosing,
            )
            .into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for FootnoteRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("footnote".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        reference_attribute(FOOTNOTE, node)
    }
}
