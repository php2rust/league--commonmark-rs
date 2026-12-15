//! Upstream: league/commonmark tests/unit/Renderer/Block/HtmlDecoratorTest.php

use commonmark::renderer::{HtmlDecorator, NodeRendererInterface};
use commonmark::share;
use commonmark::util::html_element::AttributeValue;

use crate::unit::renderer::fake_child_node_renderer::{
    FakeChildNodeRenderer, StubRenderer, other_block,
};

#[test]
fn testRender() {
    let inner = share(StubRenderer::new(Some("INNER CONTENTS")));
    let decorator = HtmlDecorator::new(
        inner,
        "div",
        vec![
            ("class".to_owned(), AttributeValue::from("foo")),
            ("id".to_owned(), AttributeValue::from("bar")),
        ],
        true,
    );
    let result = decorator
        .render(&other_block(false), &FakeChildNodeRenderer::default())
        .unwrap()
        .unwrap();
    assert_eq!(
        result.to_string(),
        r#"<div class="foo" id="bar">INNER CONTENTS</div>"#
    );
}
