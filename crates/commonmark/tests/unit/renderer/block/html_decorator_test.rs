//! Upstream: league/commonmark tests/unit/Renderer/Block/HtmlDecoratorTest.php

use std::cell::{Cell, RefCell};

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::config::ReadOnlyConfiguration;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::{Aware, Environment, EnvironmentRef, WeakEnvironment};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::common_mark::node::block::html_block::HTML_BLOCK;
use php2rs_league_commonmark::extension::common_mark::node::inline::{IMAGE, LINK};
use php2rs_league_commonmark::extension::common_mark::renderer::block::HtmlBlockRenderer;
use php2rs_league_commonmark::extension::common_mark::renderer::inline::{
    ImageRenderer, LinkRenderer,
};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::inline::TEXT;
use php2rs_league_commonmark::renderer::{
    ChildNodeRendererInterface, HtmlDecorator, NodeRendererInterface, SharedNodeRenderer,
};
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::util::html_element::{AttributeValue, Html};

use crate::support::{convert, json_array};
use crate::unit::renderer::fake_child_node_renderer::{
    CallbackRenderer, FakeChildNodeRenderer, StubRenderer, other_block,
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

/// `new HtmlDecorator($inner, $tag)`.
fn decorate(inner: SharedNodeRenderer, tag: &str) -> SharedNodeRenderer {
    share(HtmlDecorator::new(inner, tag, vec![], false))
}

/// An environment with the options (JSON) and the CommonMark core extension.
fn environment(config: &str) -> EnvironmentRef {
    let environment = Environment::new(&json_array(config)).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
}

#[test]
fn testConfigurationIsPassedToTheWrappedRenderer() {
    let environment = environment(r#"{"allow_unsafe_links": false}"#);
    environment
        .add_renderer(LINK, decorate(share(LinkRenderer::default()), "span"), 10)
        .unwrap();
    environment
        .add_renderer(
            IMAGE,
            decorate(decorate(share(ImageRenderer::default()), "span"), "div"),
            10,
        )
        .unwrap();

    let converter = MarkdownConverter::new(environment);

    assert_eq!(
        convert(&converter, "[a](javascript:void) ![b](/b.png)"),
        "<p><span><a>a</a></span> <div><span><img src=\"/b.png\" alt=\"b\" /></span></div></p>\n"
    );
}

/// The anonymous renderer that keeps its environment.
#[derive(Debug, Default)]
struct EnvironmentAwareRenderer {
    environment: RefCell<Option<WeakEnvironment>>,
}

impl Aware for EnvironmentAwareRenderer {
    fn set_environment(&self, environment: &WeakEnvironment) {
        *self.environment.borrow_mut() = Some(environment.clone());
    }
}

impl NodeRendererInterface for EnvironmentAwareRenderer {
    fn render(
        &self,
        _node: &Node,
        _child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Ok(Some(Html::from("")))
    }
}

#[test]
fn testEnvironmentIsPassedToTheWrappedRenderer() {
    let inner = share(EnvironmentAwareRenderer::default());

    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_renderer(TEXT, decorate(decorate(inner.clone(), "span"), "div"), 0)
        .unwrap();

    let injected = inner.environment.borrow().as_ref().unwrap().upgrade();
    assert!(EnvironmentRef::ptr_eq(&injected.unwrap(), &environment));
}

#[test]
fn testWrappedRendererUsesTheLastConfigurationItWasGiven() {
    let strict_environment = environment(r#"{"html_input": "escape"}"#);
    let strict: ReadOnlyConfiguration = strict_environment.get_configuration();
    let environment = environment(r#"{"html_input": "allow"}"#);

    let inner = share(HtmlBlockRenderer::default());
    inner.set_configuration(&strict).unwrap();
    environment
        .add_renderer(HTML_BLOCK, decorate(inner.clone(), "div"), 10)
        .unwrap();
    let converter = MarkdownConverter::new(environment);

    assert_eq!(convert(&converter, "<hr>"), "<div><hr></div>\n");

    inner.set_configuration(&strict).unwrap();

    assert_eq!(convert(&converter, "<hr>"), "<div>&lt;hr&gt;</div>\n");
}

#[test]
fn testRenderDistinguishesNullFromAnEmptyString() {
    let called = Cell::new(false);
    let inner = share(CallbackRenderer(
        move |_: &Node, _: &dyn ChildNodeRendererInterface| {
            Ok(called.replace(true).then(|| Html::from("")))
        },
    ));

    let decorator = HtmlDecorator::new(inner, "div", vec![], false);
    let node = other_block(false);
    let child_renderer = FakeChildNodeRenderer::default();

    assert!(decorator.render(&node, &child_renderer).unwrap().is_none());
    assert_eq!(
        decorator
            .render(&node, &child_renderer)
            .unwrap()
            .unwrap()
            .to_string(),
        "<div></div>"
    );
}
