//! Upstream: league/commonmark tests/functional/Delimiter/DelimiterWithoutIndexTest.php tests/functional/Delimiter/DoubleBraceParser.php tests/functional/Delimiter/DoubleParenthesisParser.php

use std::cell::{Cell, RefCell};

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::delimiter::{Delimiter, StackBottom};
use php2rs_league_commonmark::environment::{Aware, Environment, WeakEnvironment};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::parser::inline::{InlineParserInterface, InlineParserMatch};
use php2rs_league_commonmark::parser::inline_parser_context::InlineParserContext;
use php2rs_league_commonmark::share;
use rstest::rstest;

use super::delimiter_processing_test::{
    UPPERCASE_TEXT, UppercaseDelimiterProcessor, UppercaseTextRenderer,
};
use crate::support::convert;

/// `new Text($literal, ['delim' => true])`.
fn delimiter_text(literal: &str) -> Result<Node> {
    let node = Text::node(literal);
    node.data_mut().set("delim", Value::Bool(true))?;
    Ok(node)
}

/// `DoubleBraceParser`: adds `{{` and `}}` to the delimiter stack, with or
/// without their position. For `{{*`, a single match adds two delimiters.
#[derive(Debug)]
pub struct DoubleBraceParser {
    pub with_index: bool,
}

impl Aware for DoubleBraceParser {}

impl InlineParserInterface for DoubleBraceParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::one_of(&["{{*", "{{", "}}"])
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let characters: &[&str] = match inline_context.get_full_match() {
            "{{*" => &["{{", "*"],
            "{{" => &["{{"],
            _ => &["}}"],
        };
        for characters in characters {
            let length = i64::try_from(characters.len()).unwrap();
            inline_context.get_cursor().advance_by(length, false);

            let node = delimiter_text(characters)?;
            inline_context.get_container().append_child(&node)?;

            let index = self
                .with_index
                .then(|| inline_context.get_cursor().get_position());
            let closes = *characters == "}}";
            inline_context.get_delimiter_stack().push(Delimiter::new(
                &characters[..1],
                length,
                node,
                !closes,
                closes,
                index,
            ));
        }

        Ok(true)
    }
}

/// `DoubleParenthesisParser`: processes the delimiters between `((` and `))`
/// separately, using the position of the `((`.
#[derive(Debug, Default)]
struct DoubleParenthesisParser {
    environment: RefCell<Option<WeakEnvironment>>,
    opener_position: Cell<i64>,
}

impl Aware for DoubleParenthesisParser {
    fn set_environment(&self, environment: &WeakEnvironment) {
        *self.environment.borrow_mut() = Some(environment.clone());
    }
}

impl InlineParserInterface for DoubleParenthesisParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::one_of(&["((", "))"])
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        inline_context.get_cursor().advance_by(2, false);
        let node = delimiter_text(inline_context.get_full_match())?;
        inline_context.get_container().append_child(&node)?;

        if inline_context.get_full_match() == "((" {
            self.opener_position
                .set(inline_context.get_cursor().get_position());
        } else {
            let environment = self.environment.borrow().as_ref().unwrap().upgrade();
            inline_context.get_delimiter_stack().process_delimiters(
                StackBottom::Position(self.opener_position.get()),
                &environment.unwrap().get_delimiter_processors()?,
            )?;
        }

        Ok(true)
    }
}

#[rstest]
#[case("[{{y}}](/u)", "<p><a href=\"/u\">Y</a></p>\n")]
#[case("[x {{y}}](/u)", "<p><a href=\"/u\">x Y</a></p>\n")]
#[case("![{{y}}](/u)", "<p><img src=\"/u\" alt=\"y\" /></p>\n")]
#[case("[{{y}}]\n\n[{{y}}]: /u", "<p><a href=\"/u\">Y</a></p>\n")]
#[case("*a [{{y}}](/u) b*", "<p><em>a <a href=\"/u\">Y</a> b</em></p>\n")]
#[case("[*a* {{y}}](/u)", "<p><a href=\"/u\"><em>a</em> Y</a></p>\n")]
#[case("[{{y}} [b {{z}}](/u)", "<p>[Y <a href=\"/u\">b Z</a></p>\n")]
#[case("{{a [b}} c](/u)", "<p>{{a <a href=\"/u\">b}} c</a></p>\n")]
#[case("{{a [b](/u) c}}", "<p>A <a href=\"/u\">b</a> C</p>\n")]
#[case("{{a *b}} c*", "<p>A *B c*</p>\n")]
#[case("{{*a}} b*", "<p>*A b*</p>\n")]
#[case("[{{*a*}}](/u)", "<p><a href=\"/u\"><em>a</em></a></p>\n")]
#[case("(({{*a*}}))", "<p>((<em>a</em>))</p>\n")]
#[case("(({{a [b}}))", "<p>((A [B))</p>\n")]
#[case("{{a ((b}} c))", "<p>{{a ((b}} c))</p>\n")]
fn testOutputIsTheSameWithAndWithoutIndex(
    #[case] input: &str,
    #[case] expected: &str,
    #[values(true, false)] with_index: bool,
) {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_inline_parser(share(DoubleBraceParser { with_index }), 0)
        .unwrap();
    environment
        .add_inline_parser(share(DoubleParenthesisParser::default()), 0)
        .unwrap();
    environment
        .add_delimiter_processor(share(UppercaseDelimiterProcessor))
        .unwrap();
    environment
        .add_renderer(UPPERCASE_TEXT, share(UppercaseTextRenderer), 0)
        .unwrap();

    assert_eq!(
        convert(&MarkdownConverter::new(environment), input),
        expected
    );
}
