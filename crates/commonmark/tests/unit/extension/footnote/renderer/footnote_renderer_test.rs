//! Upstream: league/commonmark tests/unit/Extension/Footnote/Renderer/FootnoteRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::environment::Aware;
use php2rs_league_commonmark::extension::footnote::{Footnote, FootnoteRenderer};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::reference::Reference;
use php2rs_league_commonmark::renderer::NodeRendererInterface;
use php2rs_league_commonmark::util::html_element::HtmlElement;

use super::create_configuration;
use crate::unit::renderer::fake_child_node_renderer::{FakeChildNodeRenderer, attribute, element};

fn render(config: &str, footnote: &Node) -> HtmlElement {
    let renderer = FootnoteRenderer::default();
    renderer
        .set_configuration(&create_configuration(config))
        .unwrap();

    element(renderer.render(footnote, &FakeChildNodeRenderer::default()))
}

#[test]
fn testDefaultAttributes() {
    let fake_reference = Reference::new("label", "dest", "title");
    let footnote = Footnote::node(fake_reference);

    let output = render("[]", &footnote);

    assert_eq!(attribute(&output, "class"), Some("footnote"));
    assert_eq!(attribute(&output, "id"), Some("fn:label"));
    assert_eq!(attribute(&output, "role"), Some("doc-endnote"));
}

#[test]
fn testCustomClassAddedViaAST() {
    let fake_reference = Reference::new("label", "dest", "title");
    let footnote = Footnote::node(fake_reference);

    footnote
        .data_mut()
        .set("attributes/class", Value::from("custom class"))
        .unwrap();

    let output = render("[]", &footnote);

    assert_eq!(attribute(&output, "class"), Some("custom class footnote"));
}

#[test]
fn testClassConfiguration() {
    let fake_reference = Reference::new("label", "dest", "title");
    let footnote = Footnote::node(fake_reference);

    let output = render(
        r#"{"footnote": {"footnote_class": "my-custom-class"}}"#,
        &footnote,
    );

    assert_eq!(attribute(&output, "class"), Some("my-custom-class"));
}

#[test]
fn testIdPrefixConfiguration() {
    let fake_reference = Reference::new("label", "dest", "title");
    let footnote = Footnote::node(fake_reference);

    let output = render(
        r#"{"footnote": {"footnote_id_prefix": "custom-"}}"#,
        &footnote,
    );

    assert_eq!(attribute(&output, "id"), Some("custom-label"));
}
