//! Upstream: league/commonmark tests/unit/Extension/Footnote/Renderer/FootnoteBackrefRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::environment::Aware;
use php2rs_league_commonmark::extension::footnote::{FootnoteBackref, FootnoteBackrefRenderer};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::reference::Reference;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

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

#[test]
fn testEmptySymbolStillClosesTheLink() {
    let fake_reference = Reference::new("label", "dest", "title");
    let footnote_backref = FootnoteBackref::node(fake_reference);

    let output = render(r#"{"footnote": {"backref_symbol": ""}}"#, &footnote_backref);

    assert!(output.ends_with("role=\"doc-backlink\"></a>"), "{output}");
}
