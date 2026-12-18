//! Upstream: league/commonmark tests/unit/Extension/Footnote/Renderer/FootnoteBackrefRendererTest.php

use commonmark::environment::Aware;
use commonmark::extension::footnote::{FootnoteBackref, FootnoteBackrefRenderer};
use commonmark::node::Node;
use commonmark::reference::Reference;
use commonmark::renderer::NodeRendererInterface;
use php_value::Value;

use super::create_configuration;
use crate::unit::renderer::fake_child_node_renderer::FakeChildNodeRenderer;

fn render(config: &str, footnote_backref: &Node) -> String {
    let renderer = FootnoteBackrefRenderer::default();
    renderer
        .set_configuration(&create_configuration(config))
        .unwrap();

    renderer
        .render(footnote_backref, &FakeChildNodeRenderer::default())
        .unwrap()
        .unwrap()
        .to_string()
}

#[test]
fn testDefaultAttributes() {
    let fake_reference = Reference::new("label", "dest", "title");
    let footnote_backref = FootnoteBackref::node(fake_reference);

    let output = render("[]", &footnote_backref);

    assert!(output.contains("class=\"footnote-backref\""), "{output}");
    assert!(output.contains("rev=\"footnote\""), "{output}");
    assert!(output.contains("role=\"doc-backlink\""), "{output}");
}

#[test]
fn testCustomClassAddedViaAST() {
    let fake_reference = Reference::new("label", "dest", "title");
    let footnote_backref = FootnoteBackref::node(fake_reference);

    footnote_backref
        .data_mut()
        .set("attributes/class", Value::from("custom class"))
        .unwrap();

    let output = render("[]", &footnote_backref);

    assert!(
        output.contains("class=\"custom class footnote-backref\""),
        "{output}"
    );
}

#[test]
fn testClassConfiguration() {
    let fake_reference = Reference::new("label", "dest", "title");
    let footnote_backref = FootnoteBackref::node(fake_reference);

    let output = render(
        r#"{"footnote": {"backref_class": "my-custom-class"}}"#,
        &footnote_backref,
    );

    assert!(output.contains("class=\"my-custom-class\""), "{output}");
}
