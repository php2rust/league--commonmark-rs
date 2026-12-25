//! Upstream: league/commonmark tests/unit/Extension/SmartPunct/DashParserTest.php

use php2rs_league_commonmark::extension::smart_punct::DashParser;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::Paragraph;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::parser::Cursor;
use php2rs_league_commonmark::parser::inline::InlineParserInterface;
use php2rs_league_commonmark::parser::inline_parser_context::InlineParserContext;
use php2rs_league_commonmark::reference::shared_reference_map;
use rstest::rstest;

#[rstest]
#[case::whole_run("a---", 1, Some("—"))]
#[case::rest_of_a_run_whose_first_hyphen_was_escaped("\\---", 2, Some("–"))]
#[case::single_hyphen("a-", 1, None)]
#[case::not_at_a_hyphen("a--", 0, None)]
fn testParse(#[case] string: &str, #[case] start: i64, #[case] expected: Option<&str>) {
    let paragraph = Node::new(Paragraph::default());
    let mut context = InlineParserContext::new(
        Cursor::new(string),
        paragraph.clone(),
        shared_reference_map(),
        i64::MAX,
    );
    context.get_cursor().advance_by(start, false);

    context.set_matches(vec!["-".to_owned()]);
    let parsed = DashParser.parse(&mut context).unwrap();

    let Some(expected) = expected else {
        assert!(!parsed);
        assert_eq!(context.get_cursor().get_position(), start);
        assert!(!paragraph.has_children());
        return;
    };

    assert!(parsed);
    let text = paragraph.first_child().unwrap();
    assert!(text.is::<Text>());
    assert_eq!(text.literal().as_deref(), Some(expected));
    assert!(context.get_cursor().is_at_end());
}
