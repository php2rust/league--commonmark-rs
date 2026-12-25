//! `DisallowedRawHtmlExtension`: GFM's tag filter, which escapes the
//! opening `<` of some raw HTML tags.
//!
//! Upstream: league/commonmark src/Extension/DisallowedRawHtml/DisallowedRawHtmlExtension.php src/Extension/DisallowedRawHtml/DisallowedRawHtmlRenderer.php

#![expect(
    clippy::disallowed_types,
    reason = "the renderers are shared like PHP objects by the environment"
)]

use std::rc::Rc;

use php2rs_compatibility_tools::regex::preg_quote;
use php2rs_compatibility_tools::value::{PhpArray, Value, ops};

use crate::config::{Configuration, Expect, ReadOnlyConfiguration};
use crate::environment::{Aware, Environment, ExtensionInterface};
use crate::exception::Result;
use crate::extension::common_mark::node::block::html_block::HTML_BLOCK;
use crate::extension::common_mark::node::inline::HTML_INLINE;
use crate::extension::common_mark::renderer::block::HtmlBlockRenderer;
use crate::extension::common_mark::renderer::inline::HtmlInlineRenderer;
use crate::node::Node;
use crate::renderer::{
    ChildNodeRendererInterface, ConfigurationSlot, NodeRendererInterface, SharedNodeRenderer,
};
use crate::util::html_element::Html;
use crate::util::preg;

/// `DisallowedRawHtmlExtension::DEFAULT_DISALLOWED_TAGS`.
const DEFAULT_DISALLOWED_TAGS: [&str; 9] = [
    "title",
    "textarea",
    "style",
    "xmp",
    "iframe",
    "noembed",
    "noframes",
    "script",
    "plaintext",
];

/// `DisallowedRawHtmlExtension`.
#[derive(Debug, Default, Clone, Copy)]
pub struct DisallowedRawHtmlExtension;

impl ExtensionInterface for DisallowedRawHtmlExtension {
    fn configure_schema(&self, builder: &mut Configuration) {
        let mut defaults = PhpArray::new();
        for tag in DEFAULT_DISALLOWED_TAGS {
            let _ = defaults.push(Value::from(tag));
        }
        builder.add_schema(
            "disallowed_raw_html",
            Expect::structure([(
                "disallowed_tags",
                Expect::list_of(Expect::string())
                    .default(defaults)
                    .merge_defaults(false),
            )]),
        );
    }

    fn register(&self, environment: &Environment) -> Result<()> {
        environment.add_renderer(
            HTML_BLOCK,
            Rc::new(DisallowedRawHtmlRenderer::new(Rc::new(
                HtmlBlockRenderer::default(),
            ))),
            50,
        )?;
        environment.add_renderer(
            HTML_INLINE,
            Rc::new(DisallowedRawHtmlRenderer::new(Rc::new(
                HtmlInlineRenderer::default(),
            ))),
            50,
        )?;
        Ok(())
    }
}

/// `DisallowedRawHtmlRenderer`: escapes the disallowed tags in what the
/// inner renderer gives.
#[derive(Debug)]
pub struct DisallowedRawHtmlRenderer {
    inner_renderer: SharedNodeRenderer,
    config: ConfigurationSlot,
}

impl DisallowedRawHtmlRenderer {
    /// `new DisallowedRawHtmlRenderer($innerRenderer)`.
    pub fn new(inner_renderer: SharedNodeRenderer) -> Self {
        Self {
            inner_renderer,
            config: ConfigurationSlot::default(),
        }
    }
}

const CLASS: &str = "League\\CommonMark\\Extension\\DisallowedRawHtml\\DisallowedRawHtmlRenderer";

/// `htmlspecialchars($string, ENT_NOQUOTES)`.
fn htmlspecialchars_noquotes(string: &str) -> String {
    let mut escaped = String::with_capacity(string.len());
    for c in string.chars() {
        match c {
            '&' => escaped.push_str("&amp;"),
            '<' => escaped.push_str("&lt;"),
            '>' => escaped.push_str("&gt;"),
            _ => escaped.push(c),
        }
    }
    escaped
}

impl Aware for DisallowedRawHtmlRenderer {
    fn set_configuration(&self, configuration: &ReadOnlyConfiguration) -> Result<()> {
        self.config.set(configuration);
        self.inner_renderer.set_configuration(configuration)
    }
}

impl NodeRendererInterface for DisallowedRawHtmlRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        let rendered = self
            .inner_renderer
            .render(node, child_renderer)?
            .map_or_else(String::new, |html| html.to_string());
        if rendered.is_empty() {
            return Ok(Some(Html::empty()));
        }

        let tags: Vec<String> = match self
            .config
            .get(CLASS, "disallowed_raw_html/disallowed_tags")?
        {
            Value::Array(tags) => tags
                .values()
                .map(|tag| {
                    ops::to_string(tag)
                        .map_or_else(|_| String::new(), |s| s.to_string_lossy().into_owned())
                })
                .collect(),
            Value::Null => Vec::new(),
            other => vec![
                ops::to_string(&other)
                    .map_or_else(|_| String::new(), |s| s.to_string_lossy().into_owned()),
            ],
        };
        if tags.is_empty() {
            return Ok(Some(rendered.into()));
        }

        // The tag name may also end the rendered HTML: the block parser accepts a bare
        // `<script` line, and browsers treat the following block as its attributes.
        let regex = format!(
            r"/<(\/?(?:{})(?:[\s\/>]|$))/i",
            tags.iter()
                .map(|tag| String::from_utf8_lossy(&preg_quote(tag.as_bytes(), None)).into_owned())
                .collect::<Vec<_>>()
                .join("|")
        );

        // Match these types of tags: <title> </title> <title x="sdf"> <title/> <title /> <title
        // A null here would let HtmlRenderer fall through to the unfiltered renderer
        Ok(Some(
            preg::replace(&regex, "&lt;$1", &rendered)
                .unwrap_or_else(|_| htmlspecialchars_noquotes(&rendered))
                .into(),
        ))
    }
}
