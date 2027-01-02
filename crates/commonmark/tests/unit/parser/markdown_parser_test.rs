//! Upstream: league/commonmark tests/unit/Parser/MarkdownParserTest.php

#![expect(
    clippy::disallowed_types,
    reason = "the calls are shared like the PHP test's ArrayObject"
)]

use std::cell::RefCell;
use std::rc::Rc;

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::environment::{Aware, Environment, EnvironmentRef};
use php2rs_league_commonmark::event::{DOCUMENT_PRE_PARSED_EVENT, DocumentPreParsedEvent};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::common_mark::node::inline::Link;
use php2rs_league_commonmark::extension::description_list::DescriptionListExtension;
use php2rs_league_commonmark::extension::table::TableExtension;
use php2rs_league_commonmark::input::MarkdownInput;
use php2rs_league_commonmark::node::block::Document;
use php2rs_league_commonmark::node::node_iterator::FLAG_BLOCKS_ONLY;
use php2rs_league_commonmark::node::{ABSTRACT_BLOCK, Node, NodeValue};
use php2rs_league_commonmark::parser::Cursor;
use php2rs_league_commonmark::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use php2rs_league_commonmark::parser::markdown_parser::{MarkdownParser, MarkdownParserState};
use php2rs_league_commonmark::share;
use rstest::rstest;

use crate::support::assert_error;

#[test]
fn testParsingWithInvalidUTF8() {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    let mut doc_parser = MarkdownParser::new(environment);

    assert_error(
        doc_parser.parse(b"\x09\xca\xca"),
        "League\\CommonMark\\Exception\\UnexpectedEncodingException",
        "",
    );
}

fn environment() -> EnvironmentRef {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
}

type Calls = Rc<RefCell<Vec<String>>>;

/// The anonymous block of the test.
#[derive(Debug, Clone)]
struct RecordedBlock;

impl NodeValue for RecordedBlock {
    fn class_chain(&self) -> &'static [&'static str] {
        &["RecordedBlock", ABSTRACT_BLOCK]
    }
}

/// The anonymous block parser with a fast path: records its lines.
#[derive(Debug)]
struct RecordingParser {
    block: Node,
    calls: Calls,
}

impl BlockContinueParserInterface for RecordingParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        self.calls
            .borrow_mut()
            .push(format!("cursor: {}", cursor.get_remainder()));
        Ok(Some(BlockContinue::at(cursor)))
    }

    fn try_continue_without_cursor(&mut self, line: &str) -> bool {
        self.calls.borrow_mut().push(line.to_owned());
        true
    }
}

/// The anonymous start parser: `@@@` starts a `RecordingParser`.
#[derive(Debug)]
struct RecordingStartParser {
    calls: Calls,
}

impl Aware for RecordingStartParser {}

impl BlockStartParserInterface for RecordingStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        _parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if cursor.get_remainder() != "@@@" {
            return Ok(BlockStart::none());
        }

        cursor.advance_to_end();

        let parser = RecordingParser {
            block: Node::new(RecordedBlock),
            calls: Rc::clone(&self.calls),
        };
        Ok(Some(BlockStart::of(vec![shared(parser)]).at(cursor)))
    }
}

#[rstest]
#[case::top_level("@@@\nplain\n  more", &["plain", "  more"])]
#[case::block_quote("> @@@\n> plain\n> more", &["cursor: plain", "cursor: more"])]
#[case::list_item("- @@@\n  plain\n  more", &["cursor: plain", "cursor: more"])]
fn testFastPathIsOnlyOfferedLinesOfATopLevelBlock(
    #[case] markdown: &str,
    #[case] expected: &[&str],
) {
    let calls = Calls::default();
    let environment = environment();
    environment
        .add_block_start_parser(
            Rc::new(RecordingStartParser {
                calls: Rc::clone(&calls),
            }),
            1000,
        )
        .unwrap();

    MarkdownParser::new(environment)
        .parse(markdown.as_bytes())
        .unwrap();

    assert_eq!(*calls.borrow(), expected);
}

#[rstest]
#[case::table("| a |\n|---|\n| b |", &[("Table", 1, 3)])]
#[case::table_after_paragraph_text("x\ny\n| a |\n|---|\n| b |\n\nz", &[("Paragraph", 1, 2), ("Table", 3, 5), ("Paragraph", 7, 7)])]
#[case::table_after_a_reference_definition_and_text("[r]: /u\nx\n| a |\n|---|", &[("Paragraph", 1, 2), ("Table", 3, 4)])]
#[case::table_after_only_a_reference_definition("[r]: /u\n| a |\n|---|", &[("Table", 1, 3)])]
#[case::table_in_a_list_item("- x\n  | a |\n  |---|", &[("ListBlock", 1, 3), ("ListItem", 1, 3), ("Paragraph", 1, 1), ("Table", 2, 3)])]
#[case::setext_heading("x\ny\n===", &[("Heading", 1, 3)])]
#[case::one_term("x\n: d", &[("DescriptionList", 1, 2), ("DescriptionTerm", 1, 1), ("Description", 2, 2), ("Paragraph", 2, 2)])]
#[case::several_terms("x\ny\n: d", &[("DescriptionList", 1, 3), ("DescriptionTerm", 1, 1), ("DescriptionTerm", 2, 2), ("Description", 3, 3), ("Paragraph", 3, 3)])]
#[case::term_after_a_reference_definition("[r]: /u\nx\n: d", &[("DescriptionList", 1, 3), ("DescriptionTerm", 2, 2), ("Description", 3, 3), ("Paragraph", 3, 3)])]
#[case::merged_description_lists("x\n: # d\ny\n: e", &[("DescriptionList", 1, 4), ("DescriptionTerm", 1, 1), ("Description", 2, 2), ("Heading", 2, 2), ("DescriptionTerm", 3, 3), ("Description", 4, 4), ("Paragraph", 4, 4)])]
#[case::blank_lines_after_descriptions("x\n: d\n\ny\n: e\n\n\nz", &[("DescriptionList", 1, 5), ("DescriptionTerm", 1, 1), ("Description", 2, 2), ("Paragraph", 2, 2), ("DescriptionTerm", 4, 4), ("Description", 5, 5), ("Paragraph", 5, 5), ("Paragraph", 8, 8)])]
#[case::empty_description("x\n: \n\ny", &[("DescriptionList", 1, 2), ("DescriptionTerm", 1, 1), ("Description", 2, 2), ("Paragraph", 4, 4)])]
#[case::description_list_after_a_blank_line("x\n\n: d\n: e", &[("DescriptionList", 1, 4), ("Description", 3, 3), ("Paragraph", 3, 3), ("Description", 4, 4), ("Paragraph", 4, 4)])]
#[case::loose_description_with_several_lines("x\n\n: d\n  more", &[("DescriptionList", 1, 4), ("Description", 3, 4), ("Paragraph", 3, 4)])]
fn testLineRangesOfBlocksThatTakeOverAParagraph(
    #[case] markdown: &str,
    #[case] expected: &[(&str, i64, i64)],
) {
    let environment = environment();
    environment.add_extension(share(TableExtension)).unwrap();
    environment
        .add_extension(share(DescriptionListExtension))
        .unwrap();

    let document = MarkdownParser::new(environment)
        .parse(markdown.as_bytes())
        .unwrap();
    let actual: Vec<(&str, i64, i64)> = document
        .iterator(FLAG_BLOCKS_ONLY)
        .filter(|block| !block.is::<Document>())
        .filter_map(|block| {
            let class = block.class();
            let short_name = class.rsplit('\\').next().unwrap_or(class);
            Some((short_name, block.start_line()?, block.end_line().unwrap()))
        })
        .collect();

    assert_eq!(actual, expected);
}

/// The document of `provideReplacedMarkdown()`.
///
/// Each link counts as 1,000 bytes towards the limit, which is the document's
/// size but at least 100,000 bytes.
fn document_with_links(links: usize, size: usize) -> String {
    let mut document = format!("[a]: /{}\n\n{}\n", "u".repeat(999), "[a]\n".repeat(links));
    document.extend(
        "text\n"
            .chars()
            .cycle()
            .take((size - 1).saturating_sub(document.len())),
    );
    document.push('\n');
    document
}

/// Upstream's sixth row replaces the markdown with a custom
/// `MarkdownInputInterface`; the input is not an interface in this port.
#[rstest]
#[case::longer_document("x".to_owned(), document_with_links(150, 150_001), 150)]
#[case::longer_document_over_the_limit("x".to_owned(), document_with_links(1000, 150_001), 150)]
#[case::same_document_without_a_final_newline(
    document_with_links(1000, 150_000).strip_suffix('\n').unwrap().to_owned(),
    document_with_links(1000, 150_000).strip_suffix('\n').unwrap().to_owned(),
    149
)]
#[case::shorter_document("text\n".repeat(30_000), document_with_links(1000, 50_000), 150)]
#[case::longer_document_below_the_minimum_limit("x".to_owned(), document_with_links(1000, 50_000), 100)]
fn testReferenceExpansionLimitWithReplacedMarkdown(
    #[case] original: String,
    #[case] replacement: String,
    #[case] expected_links: usize,
) {
    let environment = environment();
    environment
        .add_event_listener(
            DOCUMENT_PRE_PARSED_EVENT,
            Rc::new(move |event| {
                if let Some(event) = event.downcast_mut::<DocumentPreParsedEvent>() {
                    event.replace_markdown(MarkdownInput::from_text(&replacement));
                }
                Ok(())
            }),
            0,
        )
        .unwrap();

    let links = MarkdownParser::new(environment)
        .parse(original.as_bytes())
        .unwrap()
        .iterator(0)
        .filter(Node::is::<Link>)
        .count();

    assert_eq!(links, expected_links);
}
