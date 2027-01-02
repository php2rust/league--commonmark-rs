//! The renderers of the CommonMark inlines.
//!
//! Upstream: league/commonmark src/Extension/CommonMark/Renderer/Inline/CodeRenderer.php src/Extension/CommonMark/Renderer/Inline/EmphasisRenderer.php src/Extension/CommonMark/Renderer/Inline/HtmlInlineRenderer.php src/Extension/CommonMark/Renderer/Inline/ImageRenderer.php src/Extension/CommonMark/Renderer/Inline/LinkRenderer.php src/Extension/CommonMark/Renderer/Inline/StrongRenderer.php

use php2rs_compatibility_tools::value::{Value, ops};

use super::block::set_attribute;
use crate::config::ReadOnlyConfiguration;
use crate::environment::Aware;
use crate::exception::Result;
use crate::extension::common_mark::node::inline::{
    CODE, EMPHASIS, HTML_INLINE, IMAGE, LINK, Link, STRONG,
};
use crate::node::Node;
use crate::node::inline::Newline;
use crate::renderer::{
    ChildNodeRendererInterface, ConfigurationSlot, NodeRendererInterface, XmlNodeRendererInterface,
    xml_tag,
};
use crate::util::html_element::{
    AttributeValue, Closing, Html, HtmlElement, attributes_from_array,
};
use crate::util::{html_filter, regex_helper, xml};

/// `CodeRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct CodeRenderer;

impl Aware for CodeRenderer {}

impl NodeRendererInterface for CodeRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(CODE, node)?;

        let attrs = attributes_from_array(&node.attributes());

        Ok(Some(
            HtmlElement::new(
                "code",
                attrs,
                xml::escape(&node.literal().unwrap_or_default()),
                Closing::Normal,
            )
            .into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

xml_tag!(CodeRenderer, "code");

/// `EmphasisRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct EmphasisRenderer;

impl Aware for EmphasisRenderer {}

impl NodeRendererInterface for EmphasisRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(EMPHASIS, node)?;

        let attrs = attributes_from_array(&node.attributes());

        Ok(Some(
            HtmlElement::new(
                "em",
                attrs,
                child_renderer.render_nodes(&node.children())?,
                Closing::Normal,
            )
            .into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

xml_tag!(EmphasisRenderer, "emph");

/// `HtmlInlineRenderer`.
#[derive(Debug, Default)]
pub struct HtmlInlineRenderer {
    config: ConfigurationSlot,
}

impl Aware for HtmlInlineRenderer {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl NodeRendererInterface for HtmlInlineRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(HTML_INLINE, node)?;

        let html_input = self.config.get(
            "League\\CommonMark\\Extension\\CommonMark\\Renderer\\Inline\\HtmlInlineRenderer",
            "html_input",
        )?;

        let html_input =
            ops::to_string(&html_input).map_or_default(|s| s.to_string_lossy().into_owned());
        Ok(Some(
            html_filter::filter(&node.literal().unwrap_or_default(), &html_input)?.into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

xml_tag!(HtmlInlineRenderer, "html_inline");

/// The URL and title of a link or image node.
fn web_resource(node: &Node) -> (String, Option<String>) {
    Link::of(node).map_or_default(|link| (link.url.clone(), link.get_title().map(str::to_owned)))
}

/// `! $this->config->get('allow_unsafe_links') &&
/// RegexHelper::isLinkPotentiallyUnsafe($url)`.
fn is_forbidden(config: &ConfigurationSlot, class: &str, url: &str) -> Result<bool> {
    let forbid_unsafe_links = !config.get(class, "allow_unsafe_links")?.is_truthy();
    Ok(forbid_unsafe_links && regex_helper::is_link_potentially_unsafe(url)?)
}

/// `ImageRenderer`.
#[derive(Debug, Default)]
pub struct ImageRenderer {
    config: ConfigurationSlot,
}

const IMAGE_RENDERER: &str =
    "League\\CommonMark\\Extension\\CommonMark\\Renderer\\Inline\\ImageRenderer";

impl ImageRenderer {
    fn get_alt_text(node: &Node) -> String {
        let mut alt_text = String::new();

        for n in node.iterator(0) {
            if n.is_string_container() {
                alt_text.push_str(&n.literal().unwrap_or_default());
            } else if n.is::<Newline>() {
                alt_text.push('\n');
            }
        }

        alt_text
    }
}

impl Aware for ImageRenderer {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl NodeRendererInterface for ImageRenderer {
    fn render(
        &self,
        node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(IMAGE, node)?;

        let mut attrs = attributes_from_array(&node.attributes());
        let (url, title) = web_resource(node);

        if is_forbidden(&self.config, IMAGE_RENDERER, &url)? {
            set_attribute(&mut attrs, "src", "");
        } else {
            set_attribute(&mut attrs, "src", url);
        }

        set_attribute(&mut attrs, "alt", Self::get_alt_text(node));

        if let Some(title) = title {
            set_attribute(&mut attrs, "title", title);
        }

        Ok(Some(
            HtmlElement::new("img", attrs, "", Closing::SelfClosing).into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for ImageRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("image".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        Node::assert_instance_of(IMAGE, node)?;
        let (url, title) = web_resource(node);

        Ok(vec![
            ("destination".to_owned(), Value::from(url)),
            ("title".to_owned(), Value::from(title.unwrap_or_default())),
        ])
    }
}

/// `LinkRenderer`.
#[derive(Debug, Default)]
pub struct LinkRenderer {
    config: ConfigurationSlot,
}

const LINK_RENDERER: &str =
    "League\\CommonMark\\Extension\\CommonMark\\Renderer\\Inline\\LinkRenderer";

impl Aware for LinkRenderer {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        Ok(())
    }
}

impl NodeRendererInterface for LinkRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(LINK, node)?;

        let mut attrs = attributes_from_array(&node.attributes());
        let (url, title) = web_resource(node);

        if is_forbidden(&self.config, LINK_RENDERER, &url)? {
            attrs.retain(|(key, _)| key != "href");
        } else {
            set_attribute(&mut attrs, "href", url);
        }

        if let Some(title) = title {
            set_attribute(&mut attrs, "title", title);
        }

        let target_blank = attrs.iter().any(|(key, value)| {
            key == "target" && *value == AttributeValue::Str("_blank".to_owned())
        });
        if target_blank && !attrs.iter().any(|(key, _)| key == "rel") {
            set_attribute(&mut attrs, "rel", "noopener noreferrer");
        }

        Ok(Some(
            HtmlElement::new(
                "a",
                attrs,
                child_renderer.render_nodes(&node.children())?,
                Closing::Normal,
            )
            .into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

impl XmlNodeRendererInterface for LinkRenderer {
    fn get_xml_tag_name(&self, _node: &Node) -> Result<String> {
        Ok("link".to_owned())
    }

    fn get_xml_attributes(&self, node: &Node) -> Result<Vec<(String, Value)>> {
        Node::assert_instance_of(LINK, node)?;
        let (url, title) = web_resource(node);

        Ok(vec![
            ("destination".to_owned(), Value::from(url)),
            ("title".to_owned(), Value::from(title.unwrap_or_default())),
        ])
    }
}

/// `StrongRenderer`.
#[derive(Debug, Default, Clone, Copy)]
pub struct StrongRenderer;

impl Aware for StrongRenderer {}

impl NodeRendererInterface for StrongRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(STRONG, node)?;

        let attrs = attributes_from_array(&node.attributes());

        Ok(Some(
            HtmlElement::new(
                "strong",
                attrs,
                child_renderer.render_nodes(&node.children())?,
                Closing::Normal,
            )
            .into(),
        ))
    }

    fn as_xml(&self) -> Option<&dyn XmlNodeRendererInterface> {
        Some(self)
    }
}

xml_tag!(StrongRenderer, "strong");
