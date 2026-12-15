//! Upstream: league/commonmark tests/unit/Xml/FallbackNodeXmlRendererTest.php

use commonmark::extension::common_mark::node::block::Heading;
use commonmark::extension::smart_punct::Quote;
use commonmark::renderer::XmlNodeRendererInterface;
use commonmark::xml::FallbackNodeXmlRenderer;
use php_value::Value;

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
