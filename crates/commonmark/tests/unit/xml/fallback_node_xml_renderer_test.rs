//! Upstream: league/commonmark tests/unit/Xml/FallbackNodeXmlRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::extension::common_mark::node::block::Heading;
use php2rs_league_commonmark::extension::smart_punct::Quote;
use php2rs_league_commonmark::node::{ABSTRACT_BLOCK, ABSTRACT_INLINE, Node, NodeValue};
use php2rs_league_commonmark::renderer::XmlNodeRendererInterface;
use php2rs_league_commonmark::xml::FallbackNodeXmlRenderer;

#[test]
fn testIt() {
    let renderer = FallbackNodeXmlRenderer::default();

    let block = Heading::node(3);
    assert_eq!(
        renderer.get_xml_tag_name(&block).unwrap(),
        "custom_block_heading"
    );
    assert_eq!(
        renderer.get_xml_attributes(&block).unwrap(),
        [("level".to_owned(), Value::from(3))]
    );

    let inline = Quote::node("\"");
    assert_eq!(
        renderer.get_xml_tag_name(&inline).unwrap(),
        "custom_inline_quote"
    );
    assert_eq!(
        renderer.get_xml_attributes(&inline).unwrap(),
        [("literal".to_owned(), Value::from("\""))]
    );
}

/// The name PHP gives an anonymous class that extends `AbstractBlock`.
const ANONYMOUS_BLOCK: &str = "League\\CommonMark\\Node\\Block\\AbstractBlock@anonymous\0/tests/FallbackNodeXmlRendererTest.php:51$0";

/// The anonymous block of the test.
#[derive(Debug, Clone)]
struct AnonymousBlock;

impl NodeValue for AnonymousBlock {
    fn class_chain(&self) -> &'static [&'static str] {
        &[ANONYMOUS_BLOCK, ABSTRACT_BLOCK]
    }
}

/// The name PHP gives an anonymous class that extends `AbstractInline`.
const ANONYMOUS_INLINE: &str = "League\\CommonMark\\Node\\Inline\\AbstractInline@anonymous\0/tests/FallbackNodeXmlRendererTest.php:53$1";

/// The anonymous inline of the test.
#[derive(Debug, Clone)]
struct AnonymousInline;

impl NodeValue for AnonymousInline {
    fn class_chain(&self) -> &'static [&'static str] {
        &[ANONYMOUS_INLINE, ABSTRACT_INLINE]
    }
}

#[test]
fn testAnonymousNodeTagNames() {
    let renderer = FallbackNodeXmlRenderer::default();

    assert_eq!(
        renderer
            .get_xml_tag_name(&Node::new(AnonymousBlock))
            .unwrap(),
        "custom_block_anonymous"
    );
    assert_eq!(
        renderer
            .get_xml_tag_name(&Node::new(AnonymousInline))
            .unwrap(),
        "custom_inline_anonymous"
    );
}
