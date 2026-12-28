//! Upstream: league/commonmark tests/unit/Extension/Footnote/Renderer/FootnoteRefRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::environment::Aware;
use php2rs_league_commonmark::extension::footnote::{FootnoteRef, FootnoteRefRenderer};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::reference::Reference;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use super::create_configuration;
use crate::unit::renderer::fake_child_node_renderer::FakeChildNodeRenderer;

fn render(config: &str, footnote_ref: &Node) -> String {
    let renderer = FootnoteRefRenderer::default();
    renderer
        .set_configuration(&create_configuration(config))
        .unwrap();

    renderer
        .render(footnote_ref, &FakeChildNodeRenderer::default())
        .unwrap()
        .unwrap()
        .to_string()
}

#[test]
fn testDefaultAttributes() {
    let fake_reference = Reference::new("label", "dest", "title");
    let footnote_ref = FootnoteRef::node(fake_reference, None);

    let output = render("[]", &footnote_ref);

    assert!(output.contains("id=\"fnref:label\""), "{output}");
    assert!(output.contains("class=\"footnote-ref\""), "{output}");
    assert!(output.contains("role=\"doc-noteref\""), "{output}");
}

#[test]
fn testCustomClassAddedViaAST() {
    let fake_reference = Reference::new("label", "dest", "title");
    let footnote_ref = FootnoteRef::node(fake_reference, None);

    footnote_ref
        .data_mut()
        .set("attributes/class", Value::from("custom class"))
        .unwrap();

    let output = render("[]", &footnote_ref);

    assert!(
        output.contains("class=\"custom class footnote-ref\""),
        "{output}"
    );
}

#[test]
fn testClassConfiguration() {
    let fake_reference = Reference::new("label", "dest", "title");
    let footnote_ref = FootnoteRef::node(fake_reference, None);

    let output = render(
        r#"{"footnote": {"ref_class": "my-custom-class"}}"#,
        &footnote_ref,
    );

    assert!(output.contains("class=\"my-custom-class\""), "{output}");
}

#[test]
fn testIdPrefixConfiguration() {
    let fake_reference = Reference::new("label", "dest", "title");
    let footnote_ref = FootnoteRef::node(fake_reference, None);

    let output = render(
        r#"{"footnote": {"ref_id_prefix": "custom-"}}"#,
        &footnote_ref,
    );

    assert!(output.contains("id=\"custom-label\""), "{output}");
}
