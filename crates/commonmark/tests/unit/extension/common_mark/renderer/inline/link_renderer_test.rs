//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Inline/LinkRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::environment::Aware;
use php2rs_league_commonmark::extension::common_mark::node::inline::Link;
use php2rs_league_commonmark::extension::common_mark::renderer::inline::LinkRenderer;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::{assert_error, json};
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, attribute, create_configuration, element, other_inline,
};

/// `setUp()`, then the configuration `values`.
fn renderer(values: &str) -> LinkRenderer {
    let renderer = LinkRenderer::default();
    renderer
        .set_configuration(&create_configuration("{}"))
        .unwrap();
    renderer
        .set_configuration(&create_configuration(values))
        .unwrap();
    renderer
}

#[test]
fn testRenderWithTitle() {
    let inline = Link::node(
        "http://example.com/foo.html",
        Some("::label::"),
        Some("::title::".to_owned()),
    )
    .unwrap();
    inline
        .data_mut()
        .set(
            "attributes",
            json(r#"{"id": "::id::", "title": "::title2::", "href": "::href2::"}"#),
        )
        .unwrap();
    let result = element(renderer("{}").render(&inline, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "a");
    assert!(
        attribute(&result, "href")
            .unwrap()
            .contains("http://example.com/foo.html")
    );
    assert!(attribute(&result, "title").unwrap().contains("::title::"));
    assert!(result.get_contents_as_string().contains("::children::"));
    assert!(attribute(&result, "id").unwrap().contains("::id::"));
}

#[test]
fn testRenderWithoutTitle() {
    let inline = Link::node("http://example.com/foo.html", Some("::label::"), None).unwrap();
    let result = element(renderer("{}").render(&inline, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "a");
    assert!(
        attribute(&result, "href")
            .unwrap()
            .contains("http://example.com/foo.html")
    );
    assert_eq!(attribute(&result, "title"), None);
    assert!(result.get_contents_as_string().contains("::children::"));
}

#[test]
fn testRenderAllowUnsafeLink() {
    let inline = Link::node("javascript:void(0)", None, None).unwrap();
    let result = element(
        renderer(r#"{"allow_unsafe_links": true}"#)
            .render(&inline, &FakeChildNodeRenderer::default()),
    );
    assert!(
        attribute(&result, "href")
            .unwrap()
            .contains("javascript:void(0)")
    );
}

#[test]
fn testRenderDisallowUnsafeLink() {
    let inline = Link::node("javascript:void(0)", None, None).unwrap();
    let result = element(
        renderer(r#"{"allow_unsafe_links": false}"#)
            .render(&inline, &FakeChildNodeRenderer::default()),
    );
    assert_eq!(attribute(&result, "href"), None);
    assert_eq!(result.to_string(), "<a></a>");
}

#[test]
fn testRenderDisallowUnsafeLinkIgnoresHrefAttribute() {
    let inline = Link::node("javascript:void(0)", None, None).unwrap();
    inline
        .data_mut()
        .set("attributes/id", Value::from("foo"))
        .unwrap();
    inline
        .data_mut()
        .set("attributes/href", Value::from("https://example.com"))
        .unwrap();

    let result = element(
        renderer(r#"{"allow_unsafe_links": false}"#)
            .render(&inline, &FakeChildNodeRenderer::default()),
    );
    assert_eq!(result.to_string(), "<a id=\"foo\"></a>");
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        renderer("{}").render(&other_inline(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}

#[test]
fn testRenderWithExternalTarget() {
    let inline = Link::node(
        "http://example.com/foo.html",
        Some("::label::"),
        Some("::title::".to_owned()),
    )
    .unwrap();
    inline
        .data_mut()
        .set("attributes/target", Value::from("_blank"))
        .unwrap();
    let result = element(renderer("{}").render(&inline, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "a");
    assert!(
        attribute(&result, "href")
            .unwrap()
            .contains("http://example.com/foo.html")
    );
    assert!(attribute(&result, "rel").unwrap().contains("noopener"));
    assert!(attribute(&result, "rel").unwrap().contains("noreferrer"));
}
