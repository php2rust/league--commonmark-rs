//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Renderer/Inline/ImageRendererTest.php

use php2rs_league_commonmark::environment::Aware;
use php2rs_league_commonmark::extension::common_mark::node::inline::{HtmlInline, Image};
use php2rs_league_commonmark::extension::common_mark::renderer::inline::ImageRenderer;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::renderer::NodeRendererInterface;

use crate::support::{assert_error, json};
use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, attribute, create_configuration, element, other_inline,
};

/// `setUp()`, then the configuration `values`.
fn renderer(values: &str) -> ImageRenderer {
    let renderer = ImageRenderer::default();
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
    let inline = Image::image(
        "http://example.com/foo.jpg",
        Some("::label::"),
        Some("::title::".to_owned()),
    )
    .unwrap();
    inline
        .data_mut()
        .set(
            "attributes",
            json(r#"{"id": "::id::", "title": "::title2::", "label": "::label2::", "alt": "::alt2::"}"#),
        )
        .unwrap();
    let result = element(renderer("{}").render(&inline, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "img");
    assert!(
        attribute(&result, "src")
            .unwrap()
            .contains("http://example.com/foo.jpg")
    );
    assert!(attribute(&result, "src").unwrap().contains("foo.jpg"));
    assert!(attribute(&result, "alt").unwrap().contains("::label::"));
    assert!(attribute(&result, "title").unwrap().contains("::title::"));
    assert!(attribute(&result, "id").unwrap().contains("::id::"));
}

#[test]
fn testRenderWithoutTitle() {
    let inline = Image::image("http://example.com/foo.jpg", Some("::label::"), None).unwrap();
    let result = element(renderer("{}").render(&inline, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "img");
    assert!(
        attribute(&result, "src")
            .unwrap()
            .contains("http://example.com/foo.jpg")
    );
    assert!(attribute(&result, "alt").unwrap().contains("::label::"));
    assert_eq!(attribute(&result, "title"), None);
}

#[test]
fn testRenderWithInlineChildrenForAltText() {
    let inline = Image::image("http://example.com/foo.jpg", None, None).unwrap();
    inline
        .append_child(&Text::node("an \"image\" with "))
        .unwrap();
    inline
        .append_child(&HtmlInline::node("<escapable characters>"))
        .unwrap();
    inline.append_child(&Text::node(" in the & title")).unwrap();
    let result = element(renderer("{}").render(&inline, &FakeChildNodeRenderer::default()));

    assert_eq!(result.get_tag_name(), "img");
    assert!(
        attribute(&result, "src")
            .unwrap()
            .contains("http://example.com/foo.jpg")
    );
    assert!(
        attribute(&result, "alt")
            .unwrap()
            .contains("an \"image\" with <escapable characters> in the & title")
    );
    assert_eq!(attribute(&result, "title"), None);
    assert_eq!(
        result.to_string(),
        r#"<img src="http://example.com/foo.jpg" alt="an &quot;image&quot; with &lt;escapable characters&gt; in the &amp; title" />"#
    );
}

#[test]
fn testRenderAllowUnsafeLink() {
    let inline = Image::image("javascript:void(0)", None, None).unwrap();
    let result = element(
        renderer(r#"{"allow_unsafe_links": true}"#)
            .render(&inline, &FakeChildNodeRenderer::default()),
    );
    assert!(
        attribute(&result, "src")
            .unwrap()
            .contains("javascript:void(0)")
    );
}

#[test]
fn testRenderDisallowUnsafeLink() {
    let inline = Image::image("javascript:void(0)", None, None).unwrap();
    let result = element(
        renderer(r#"{"allow_unsafe_links": false}"#)
            .render(&inline, &FakeChildNodeRenderer::default()),
    );
    assert_eq!(attribute(&result, "src"), Some(""));
}

#[test]
fn testRenderWithInvalidType() {
    assert_error(
        renderer("{}").render(&other_inline(false), &FakeChildNodeRenderer::default()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
