//! Upstream: league/commonmark tests/unit/Extension/Footnote/Renderer/FootnoteContainerRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::environment::Aware;
use php2rs_league_commonmark::extension::footnote::{FootnoteContainer, FootnoteContainerRenderer};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::renderer::NodeRendererInterface;
use php2rs_league_commonmark::util::html_element::HtmlElement;

use super::create_configuration;
use crate::unit::renderer::fake_child_node_renderer::{FakeChildNodeRenderer, attribute, element};

fn render(config: &str, container: &Node) -> HtmlElement {
    let renderer = FootnoteContainerRenderer::default();
    renderer
        .set_configuration(&create_configuration(config))
        .unwrap();

    element(renderer.render(container, &FakeChildNodeRenderer::default()))
}

#[test]
fn testDefaultSettings() {
    let container = FootnoteContainer::node();

    let output = render("[]", &container);

    assert_eq!(attribute(&output, "class"), Some("footnotes"));
    assert_eq!(attribute(&output, "role"), Some("doc-endnotes"));

    assert!(output.get_contents_as_string().contains("<hr />"));
}

#[test]
fn testCustomClassAddedViaAST() {
    let container = FootnoteContainer::node();
    container
        .data_mut()
        .set("attributes/class", Value::from("custom class"))
        .unwrap();

    let output = render("[]", &container);

    assert_eq!(attribute(&output, "class"), Some("custom class footnotes"));
}

#[test]
fn testClassConfiguration() {
    let container = FootnoteContainer::node();

    let output = render(
        r#"{"footnote": {"container_class": "my-custom-class"}}"#,
        &container,
    );

    assert_eq!(attribute(&output, "class"), Some("my-custom-class"));
}

#[test]
fn testAddHRConfiguration() {
    let container = FootnoteContainer::node();

    let output = render(r#"{"footnote": {"container_add_hr": false}}"#, &container);

    assert!(!output.get_contents_as_string().contains("<hr />"));
}
