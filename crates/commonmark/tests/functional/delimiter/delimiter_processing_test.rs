//! Upstream: league/commonmark tests/functional/Delimiter/DelimiterProcessingTest.php tests/functional/Delimiter/FakeDelimiterProcessor.php tests/functional/Delimiter/TestDelimiterProcessor.php tests/functional/Delimiter/UppercaseDelimiterProcessor.php tests/functional/Delimiter/UppercaseText.php tests/functional/Delimiter/UppercaseTextRenderer.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::delimiter::Delimiter;
use php2rs_league_commonmark::delimiter::processor::DelimiterProcessorInterface;
use php2rs_league_commonmark::environment::{Aware, Environment, EnvironmentRef};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::node::{ABSTRACT_INLINE, Node, NodeValue};
use php2rs_league_commonmark::renderer::{ChildNodeRendererInterface, NodeRendererInterface};
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::util::html_element::Html;
use php2rs_league_commonmark::util::mb;
use rstest::rstest;

use crate::support::{assert_error, convert};

/// `FakeDelimiterProcessor`.
#[derive(Debug)]
struct FakeDelimiterProcessor {
    delimiter_char: &'static str,
    delimiter_use: i64,
}

impl Aware for FakeDelimiterProcessor {}

impl DelimiterProcessorInterface for FakeDelimiterProcessor {
    fn get_opening_character(&self) -> String {
        self.delimiter_char.to_owned()
    }

    fn get_closing_character(&self) -> String {
        self.delimiter_char.to_owned()
    }

    fn get_min_length(&self) -> i64 {
        1
    }

    fn get_delimiter_use(&self, _opener: &Delimiter, _closer: &Delimiter) -> Result<i64> {
        Ok(self.delimiter_use)
    }

    fn process(&self, _opener: &Node, _closer: &Node, _delimiter_use: i64) -> Result<()> {
        Ok(())
    }
}

/// `TestDelimiterProcessor`.
#[derive(Debug)]
struct TestDelimiterProcessor {
    char: &'static str,
    length: i64,
}

impl Aware for TestDelimiterProcessor {}

impl DelimiterProcessorInterface for TestDelimiterProcessor {
    fn get_opening_character(&self) -> String {
        self.char.to_owned()
    }

    fn get_closing_character(&self) -> String {
        self.char.to_owned()
    }

    fn get_min_length(&self) -> i64 {
        self.length
    }

    fn get_delimiter_use(&self, _opener: &Delimiter, _closer: &Delimiter) -> Result<i64> {
        Ok(self.length)
    }

    fn process(&self, opener: &Node, closer: &Node, _delimiter_use: i64) -> Result<()> {
        opener.insert_after(&Text::node(format!("({})", self.length)))?;
        closer.insert_before(&Text::node(format!("(/{})", self.length)))
    }
}

/// `UppercaseDelimiterProcessor`.
#[derive(Debug)]
pub struct UppercaseDelimiterProcessor;

impl Aware for UppercaseDelimiterProcessor {}

impl DelimiterProcessorInterface for UppercaseDelimiterProcessor {
    fn get_opening_character(&self) -> String {
        "{".to_owned()
    }

    fn get_closing_character(&self) -> String {
        "}".to_owned()
    }

    fn get_min_length(&self) -> i64 {
        1
    }

    fn get_delimiter_use(&self, _opener: &Delimiter, _closer: &Delimiter) -> Result<i64> {
        Ok(1)
    }

    fn process(&self, opener: &Node, closer: &Node, _delimiter_use: i64) -> Result<()> {
        let upper_case = Node::new(UppercaseText);
        let mut tmp = opener.next();
        while let Some(current) = tmp.filter(|n| !n.ptr_eq(closer)) {
            let next = current.next();
            upper_case.append_child(&current)?;
            tmp = next;
        }

        opener.insert_after(&upper_case)
    }
}

pub const UPPERCASE_TEXT: &str = "League\\CommonMark\\Tests\\Functional\\Delimiter\\UppercaseText";

/// `UppercaseText`.
#[derive(Debug, Clone)]
pub struct UppercaseText;

impl NodeValue for UppercaseText {
    fn class_chain(&self) -> &'static [&'static str] {
        &[UPPERCASE_TEXT, ABSTRACT_INLINE]
    }
}

/// `UppercaseTextRenderer`.
#[derive(Debug)]
pub struct UppercaseTextRenderer;

impl Aware for UppercaseTextRenderer {}

impl NodeRendererInterface for UppercaseTextRenderer {
    fn render(
        &self,
        node: &Node,
        child_renderer: &dyn ChildNodeRendererInterface,
    ) -> Result<Option<Html>> {
        Node::assert_instance_of(UPPERCASE_TEXT, node)?;

        for child in node.children() {
            if child.is::<Text>() {
                let literal = child.literal().unwrap_or_default();
                child.set_literal(mb::strtoupper(&literal));
            }
        }

        Ok(Some(child_renderer.render_nodes(&node.children())?.into()))
    }
}

fn environment() -> EnvironmentRef {
    let e = Environment::new(&PhpArray::new()).unwrap();
    e.add_extension(share(CommonMarkCoreExtension)).unwrap();
    e
}

#[test]
fn testDelimiterProcessorWithInvalidDelimiterUse() {
    let e = environment();
    e.add_delimiter_processor(share(FakeDelimiterProcessor {
        delimiter_char: ":",
        delimiter_use: 0,
    }))
    .unwrap();
    e.add_delimiter_processor(share(FakeDelimiterProcessor {
        delimiter_char: ";",
        delimiter_use: -1,
    }))
    .unwrap();
    let c = MarkdownConverter::new(e);

    assert_eq!("<p>:test:</p>\n", convert(&c, ":test:"));
    assert_eq!("<p>;test;</p>\n", convert(&c, ";test;"));
}

#[rstest]
#[case::_0("{foo} bar", "<p>FOO bar</p>\n")]
#[case::_1("f{oo ba}r", "<p>fOO BAr</p>\n")]
#[case::_2("{{foo} bar", "<p>{FOO bar</p>\n")]
#[case::_3("{foo}} bar", "<p>FOO} bar</p>\n")]
#[case::_4("{{foo} bar}", "<p>FOO BAR</p>\n")]
#[case::_5("{foo bar", "<p>{foo bar</p>\n")]
#[case::_6("foo} bar", "<p>foo} bar</p>\n")]
#[case::_7("}foo} bar", "<p>}foo} bar</p>\n")]
#[case::_8("{foo{ bar", "<p>{foo{ bar</p>\n")]
#[case::_9("}foo{ bar", "<p>}foo{ bar</p>\n")]
#[case::_10("{} {foo}", "<p> FOO</p>\n")]
fn testAsymmetricDelimiterProcessing(#[case] input: &str, #[case] expected: &str) {
    let e = environment();
    e.add_delimiter_processor(share(UppercaseDelimiterProcessor))
        .unwrap();
    e.add_renderer(UPPERCASE_TEXT, share(UppercaseTextRenderer), 0)
        .unwrap();
    let converter = MarkdownConverter::new(e);

    assert_eq!(expected, convert(&converter, input));
}

#[test]
fn testMultipleDelimitersWithDifferentLengths() {
    let e = environment();
    e.add_delimiter_processor(share(TestDelimiterProcessor {
        char: "@",
        length: 1,
    }))
    .unwrap();
    e.add_delimiter_processor(share(TestDelimiterProcessor {
        char: "@",
        length: 2,
    }))
    .unwrap();
    let c = MarkdownConverter::new(e);

    assert_eq!(
        "<p>(1)one(/1) (2)two(/2)</p>\n",
        convert(&c, "@one@ @@two@@")
    );
    assert_eq!("<p>(1)(2)both(/2)(/1)</p>\n", convert(&c, "@@@both@@@"));
}

#[test]
fn testMultipleDelimitersWithSameLength() {
    let e = environment();
    e.add_delimiter_processor(share(TestDelimiterProcessor {
        char: "@",
        length: 1,
    }))
    .unwrap();

    assert_error(
        e.add_delimiter_processor(share(TestDelimiterProcessor {
            char: "@",
            length: 1,
        }))
        .map(|_| ()),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}
