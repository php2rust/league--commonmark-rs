//! Upstream: league/commonmark tests/functional/Extension/SmartPunct/SmartPunctWithOtherParsersTest.php
//!
//! Other inline parsers must get the same chances to parse inside runs of
//! periods, hyphens and backticks as before.

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::{Aware, Environment};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::mention::MentionParser;
use php2rs_league_commonmark::extension::smart_punct::SmartPunctExtension;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::parser::inline::{InlineParserInterface, InlineParserMatch};
use php2rs_league_commonmark::parser::inline_parser_context::InlineParserContext;
use php2rs_league_commonmark::share;
use rstest::rstest;

use crate::support::convert;

#[rstest]
#[case::mention_after_an_ellipsis("......alice", "<p>…<a href=\"/u/alice\">...alice</a></p>\n")]
#[case::mention_after_two_ellipses(
    ".........alice",
    "<p>……<a href=\"/u/alice\">...alice</a></p>\n"
)]
#[case::mention_after_an_escaped_period(
    "\\....alice",
    "<p>.<a href=\"/u/alice\">...alice</a></p>\n"
)]
#[case::mention_starting_a_run_of_hyphens("a --bob", "<p>a <a href=\"/d/bob\">--bob</a></p>\n")]
#[case::mention_inside_a_run_of_hyphens("a ----bob", "<p>a ––bob</p>\n")]
#[case::run_of_periods_after_a_backslash_consumed_by_another_parser(
    "@a\\......",
    "<p><a href=\"/b/a\\\">@a\\</a>……</p>\n"
)]
#[case::spaced_periods_after_a_backslash_consumed_by_another_parser(
    "@a\\. . . . . .",
    "<p><a href=\"/b/a\\\">@a\\</a>… …</p>\n"
)]
#[case::ellipsis_then_spaced_ellipsis_after_a_consumed_backslash(
    "@a\\... . . .",
    "<p><a href=\"/b/a\\\">@a\\</a>… …</p>\n"
)]
#[case::spaced_ellipsis_then_ellipsis_after_a_consumed_backslash(
    "@a\\. . ....",
    "<p><a href=\"/b/a\\\">@a\\</a>……</p>\n"
)]
#[case::two_ellipses_then_spaced_periods_after_a_consumed_backslash(
    "@a\\.... . . .",
    "<p><a href=\"/b/a\\\">@a\\</a>…… .</p>\n"
)]
#[case::spaced_ellipsis_then_more_periods_after_a_consumed_backslash(
    "@a\\. . . ....",
    "<p><a href=\"/b/a\\\">@a\\</a>… ….</p>\n"
)]
#[case::text_between_ellipses_after_a_consumed_backslash(
    "@a\\... .. . . x",
    "<p><a href=\"/b/a\\\">@a\\</a>… .… x</p>\n"
)]
#[case::mention_after_an_ellipsis_after_a_consumed_backslash(
    "@a\\......alice",
    "<p><a href=\"/b/a\\\">@a\\</a>…<a href=\"/u/alice\">...alice</a></p>\n"
)]
#[case::mention_after_a_spaced_out_ellipsis_after_a_consumed_backslash(
    "@a\\... ...alice",
    "<p><a href=\"/b/a\\\">@a\\</a>… <a href=\"/u/alice\">...alice</a></p>\n"
)]
fn testHigherPriorityParserInsideRun(#[case] input: &str, #[case] expected: &str) {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(SmartPunctExtension))
        .unwrap();
    environment
        .add_inline_parser(
            share(MentionParser::create_with_string_template(
                "dots", "...", "[a-z]+", "/u/%s",
            )),
            100,
        )
        .unwrap();
    environment
        .add_inline_parser(
            share(MentionParser::create_with_string_template(
                "dashes", "--", "[a-z]+", "/d/%s",
            )),
            100,
        )
        .unwrap();
    // Consumes a backslash, so a period after it isn't escaped
    environment
        .add_inline_parser(
            share(MentionParser::create_with_string_template(
                "backslash",
                "@",
                "[a-z]+\\\\",
                "/b/%s",
            )),
            100,
        )
        .unwrap();
    assert_eq!(
        convert(&MarkdownConverter::new(environment), input),
        expected
    );
}

/// The anonymous parser of `testHigherPriorityParserTakingFirstCharacterOfRun()`.
#[derive(Debug)]
struct FirstOfRunParser;

impl Aware for FirstOfRunParser {}

impl InlineParserInterface for FirstOfRunParser {
    fn get_match_definition(&self) -> InlineParserMatch {
        InlineParserMatch::regex("(?<![-`])[-`]")
    }

    fn parse(&self, inline_context: &mut InlineParserContext) -> Result<bool> {
        let text = Text::node(format!("{{{}}}", inline_context.get_full_match()));
        inline_context.get_container().append_child(&text)?;
        inline_context.get_cursor().advance();

        Ok(true)
    }
}

// After an escaped backslash, the rest of the run isn't escaped, so it's
// left as-is
#[rstest]
#[case::hyphens_after_an_escaped_backslash("\\\\---", "<p>\\{-}--</p>\n")]
#[case::backticks_after_an_escaped_backslash("\\\\``a`", "<p>\\{`}`a{`}</p>\n")]
fn testHigherPriorityParserTakingFirstCharacterOfRun(#[case] input: &str, #[case] expected: &str) {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(SmartPunctExtension))
        .unwrap();
    environment
        .add_inline_parser(share(FirstOfRunParser), 200)
        .unwrap();
    assert_eq!(
        convert(&MarkdownConverter::new(environment), input),
        expected
    );
}
