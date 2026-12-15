//! `HtmlRenderer`: renders a document with the environment's renderers.
//!
//! Upstream: league/commonmark src/Renderer/HtmlRenderer.php src/Renderer/NoMatchingRendererException.php

use super::{ChildNodeRendererInterface, DocumentRendererInterface, string_option};
use crate::environment::EnvironmentRef;
use crate::event::{DocumentPreRenderEvent, DocumentRenderedEvent};
use crate::exception::{Error, Result};
use crate::node::Node;
use crate::output::RenderedContent;
use crate::util::html_element::Html;

/// `HtmlRenderer`.
#[derive(Debug, Clone)]
pub struct HtmlRenderer {
    environment: EnvironmentRef,
}

impl HtmlRenderer {
    /// `new HtmlRenderer($environment)`.
    pub const fn new(environment: EnvironmentRef) -> Self {
        Self { environment }
    }

    fn render_node(&self, node: &Node) -> Result<Html> {
        let class_chain = node.value().class_chain();
        let renderers = self.environment.get_renderers_for_class(class_chain)?;

        for renderer in renderers {
            if let Some(result) = renderer.render(node, self)? {
                return Ok(result);
            }
        }

        Err(Error::NoMatchingRenderer(format!(
            "Unable to find corresponding renderer for node type {}",
            node.class()
        )))
    }
}

impl DocumentRendererInterface for HtmlRenderer {
    fn render_document(&self, document: &Node) -> Result<RenderedContent> {
        self.environment
            .dispatch(&mut DocumentPreRenderEvent::new(document.clone(), "html"))?;

        let output =
            RenderedContent::new(document.clone(), self.render_node(document)?.to_string());

        let mut event = DocumentRenderedEvent::new(output);
        self.environment.dispatch(&mut event)?;

        Ok(event.into_output())
    }
}

impl ChildNodeRendererInterface for HtmlRenderer {
    fn render_nodes(&self, nodes: &[Node]) -> Result<String> {
        let mut output = String::new();

        let mut is_first_item = true;

        for node in nodes {
            if !is_first_item && node.is_block() {
                output.push_str(&self.get_block_separator()?);
            }

            output.push_str(&self.render_node(node)?.to_string());

            is_first_item = false;
        }

        Ok(output)
    }

    fn get_block_separator(&self) -> Result<String> {
        string_option(
            &self.environment.get_configuration(),
            "renderer/block_separator",
        )
    }

    fn get_inner_separator(&self) -> Result<String> {
        string_option(
            &self.environment.get_configuration(),
            "renderer/inner_separator",
        )
    }
}
