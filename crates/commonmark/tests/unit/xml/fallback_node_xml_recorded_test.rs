//! `FallbackNodeXmlRenderer` on each node class of this port, against
//! PHP 8.4.27's results recorded by `oracle/recorders/fallback_xml.php`
//! (`scripts/record.sh fallback-xml`): the order of the properties that
//! reflection lists.
//!
//! Upstream: none

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::extension::common_mark::node::block::html_block::{
    HtmlBlock, TYPE_2_COMMENT,
};
use php2rs_league_commonmark::extension::common_mark::node::block::{
    BlockQuote, DELIM_PAREN, FencedCode, Heading, IndentedCode, ListBlock, ListData, ListItem,
    TYPE_ORDERED, ThematicBreak,
};
use php2rs_league_commonmark::extension::common_mark::node::inline::{
    Code, Emphasis, HtmlInline, Link, Strong,
};
use php2rs_league_commonmark::extension::smart_punct::Quote;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::{Document, Paragraph};
use php2rs_league_commonmark::node::inline::{HARDBREAK, Newline, SOFTBREAK, Text};
use php2rs_league_commonmark::renderer::XmlNodeRendererInterface;
use php2rs_league_commonmark::xml::FallbackNodeXmlRenderer;
use serde_json::Value as Json;

use crate::support::read_data;

fn list_data() -> ListData {
    ListData {
        start: Some(3),
        padding: 2,
        r#type: TYPE_ORDERED.to_owned(),
        delimiter: Some(DELIM_PAREN.to_owned()),
        bullet_char: None,
        marker_offset: 1,
    }
}

/// The node of each recorded case, built as the recorder builds it.
fn node(name: &str) -> Node {
    match name {
        "document" => Document::node(None),
        "paragraph" => Node::new(Paragraph::default()),
        "paragraph_with_data" => {
            let node = Node::new(Paragraph::default());
            let mut data = node.data_mut();
            data.set("attributes/id", Value::from("x")).unwrap();
            data.set("foo", Value::from("bar")).unwrap();
            data.set("n", Value::from(5)).unwrap();
            data.set("flag", Value::Bool(true)).unwrap();
            drop(data);
            node
        }
        "text" => Text::node("a & b"),
        "newline_hard" => Newline::node(HARDBREAK),
        "newline_soft" => Newline::node(SOFTBREAK),
        "block_quote" => BlockQuote::node(),
        "fenced_code" => {
            let mut fenced = FencedCode::new(3, "~", 4);
            fenced.info = Some("php".to_owned());
            "echo 1;".clone_into(&mut fenced.literal);
            Node::new(fenced)
        }
        "heading" => Heading::node(3),
        "html_block" => {
            let mut html = HtmlBlock::new(TYPE_2_COMMENT);
            "<!-- x -->".clone_into(&mut html.literal);
            Node::new(html)
        }
        "indented_code" => {
            let node = Node::new(IndentedCode::default());
            node.set_literal("code");
            node
        }
        "list_block" => {
            let node = ListBlock::node(list_data());
            node.downcast_mut::<ListBlock>().unwrap().tight = true;
            node
        }
        "list_item" => ListItem::node(list_data()),
        "thematic_break" => ThematicBreak::node(),
        "code" => Code::node("x"),
        "emphasis" => Emphasis::node(Some("*")),
        "strong" => Strong::node(Some("__")),
        "html_inline" => HtmlInline::node("<b>"),
        "link" => Link::node("/url", Some("label"), Some("title".to_owned())).unwrap(),
        "image" => Link::image("/img", None, Some(String::new())).unwrap(),
        "quote" => Quote::node("\""),
        other => panic!("no node for case {other}"),
    }
}

fn value(json: &Json) -> Value {
    match json {
        Json::String(s) => Value::from(s.as_str()),
        Json::Bool(b) => Value::Bool(*b),
        Json::Number(n) => Value::from(n.as_i64().unwrap()),
        other => panic!("unexpected value {other}"),
    }
}

#[test]
fn fallback_renderer_matches_php() {
    let document: Json = serde_json::from_str(&read_data("fallback_xml.json")).unwrap();
    let cases = document["cases"].as_array().unwrap();
    assert_eq!(cases.len(), 21);

    let renderer = FallbackNodeXmlRenderer::default();
    for case in cases {
        let name = case[0].as_str().unwrap();
        let node = node(name);
        let expected: Vec<(String, Value)> = case[2]
            .as_array()
            .unwrap()
            .iter()
            .map(|pair| (pair[0].as_str().unwrap().to_owned(), value(&pair[1])))
            .collect();

        assert_eq!(
            renderer.get_xml_tag_name(&node).unwrap(),
            case[1].as_str().unwrap(),
            "{name}"
        );
        assert_eq!(
            renderer.get_xml_attributes(&node).unwrap(),
            expected,
            "{name}"
        );
    }
}
