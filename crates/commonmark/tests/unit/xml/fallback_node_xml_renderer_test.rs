//! Upstream: league/commonmark tests/unit/Xml/FallbackNodeXmlRendererTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::extension::common_mark::node::block::Heading;
use php2rs_league_commonmark::extension::smart_punct::Quote;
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
