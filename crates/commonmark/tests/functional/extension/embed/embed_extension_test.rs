//! Upstream: league/commonmark tests/functional/Extension/Embed/EmbedExtensionTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::{Aware, Environment, EnvironmentRef, SharedExtension};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::autolink::AutolinkExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::description_list::DescriptionListExtension;
use php2rs_league_commonmark::extension::embed::{
    Embed, EmbedAdapterInterface, EmbedAdapterObject, EmbedExtension,
};
use php2rs_league_commonmark::extension::table::TableExtension;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::Paragraph;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::parser::Cursor;
use php2rs_league_commonmark::parser::block::{
    BlockContinue, BlockContinueParserInterface, BlockStart, BlockStartParserInterface,
    SharedBlockContinueParser, shared,
};
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParserState;
use php2rs_league_commonmark::share;

use crate::functional::extension::table::{local_data, strip_front_matter};
use crate::support::{convert, json_array};

/// `FakeAdapter` (tests/unit/Extension/Embed/FakeAdapter.php), without the
/// record of the embeds it updated.
#[derive(Debug)]
struct FakeAdapter;

impl EmbedAdapterInterface for FakeAdapter {
    fn update_embeds(&self, embeds: &[Node]) -> Result<()> {
        for embed in embeds {
            if let Some(mut value) = embed.downcast_mut::<Embed>() {
                let code = format!(
                    "<iframe class=\"embed\" src=\"{}\"></iframe>",
                    value.get_url()
                );
                value.set_embed_code(Some(code));
            }
        }
        Ok(())
    }
}

/// The front matter of each fixture, as JSON.
fn front_matter(test_name: &str) -> &'static str {
    match test_name {
        "disallowed_link" => {
            r#"{"embed": {"allowed_domains": ["github.com"], "fallback": "link"}}"#
        }
        "disallowed_remove" => {
            r#"{"embed": {"allowed_domains": ["github.com"], "fallback": "remove"}}"#
        }
        "after_other_blocks" | "embeds-with-autolinks-enabled" | "placement" => {
            r#"{"enable_autolinks": true}"#
        }
        _ => "{}",
    }
}

/// An environment with the CommonMark core extension, `extension` and the
/// embed extension with the fake adapter.
fn environment(extension: Option<SharedExtension>) -> EnvironmentRef {
    let mut embed = PhpArray::new();
    embed.insert(
        "adapter",
        Value::new_object(EmbedAdapterObject::new(FakeAdapter)),
    );
    let mut config = PhpArray::new();
    config.insert("embed", Value::Array(embed));

    let environment = Environment::new(&config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    if let Some(extension) = extension {
        environment.add_extension(extension).unwrap();
    }
    environment.add_extension(share(EmbedExtension)).unwrap();
    environment
}

fn create_converter(config: &str) -> MarkdownConverter {
    let mut config = json_array(config);
    let mut embed = match config.get(&"embed".into()) {
        Some(Value::Array(embed)) => embed.clone(),
        _ => PhpArray::new(),
    };
    embed.insert(
        "adapter",
        Value::new_object(EmbedAdapterObject::new(FakeAdapter)),
    );
    config.insert("embed", Value::Array(embed));

    let enable_autolink_extension = config
        .remove(&"enable_autolinks".into())
        .is_some_and(|enable| enable.is_truthy());

    let environment = Environment::new(&config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(EmbedExtension)).unwrap();

    if enable_autolink_extension {
        environment.add_extension(share(AutolinkExtension)).unwrap();
    }

    MarkdownConverter::new(environment)
}

#[test]
fn testWithLocalData() {
    let tests = local_data("functional/extension/embed", ".html");
    assert_eq!(tests.len(), 7);
    for (test_name, input, html) in tests {
        let (_, markdown) = strip_front_matter(&input);
        let actual_result = convert(&create_converter(front_matter(&test_name)), markdown);

        assert_eq!(
            actual_result, html,
            "Unexpected result for \"{test_name}\" test\n=== markdown ===============\n{markdown}"
        );
    }
}

#[test]
fn testWithDescriptionLists() {
    let converter = MarkdownConverter::new(environment(Some(share(DescriptionListExtension))));

    let embed = "<iframe class=\"embed\" src=\"https://example.com/video\"></iframe>\n";
    let list = "<dl>\n<dt>Term</dt>\n<dd><h1>Heading</h1>";

    assert_eq!(
        convert(&converter, "Term\n: # Heading\nhttps://example.com/video"),
        format!("{list}</dd>\n</dl>\n{embed}")
    );
    assert_eq!(
        convert(&converter, "Term\n: # Heading\n  https://example.com/video"),
        format!("{list}\nhttps://example.com/video</dd>\n</dl>\n")
    );
    // The embed takes precedence over a description term
    assert_eq!(
        convert(
            &converter,
            "# Heading\nhttps://example.com/video\n: Not a description"
        ),
        format!("<h1>Heading</h1>\n{embed}<p>: Not a description</p>\n")
    );
    assert_eq!(
        convert(
            &converter,
            "Term\n: https://example.com/1\n: # Heading\nhttps://example.com/2"
        ),
        "<dl>\n<dt>Term</dt>\n<dd>https://example.com/1</dd>\n<dd><h1>Heading</h1></dd>\n</dl>\n<iframe class=\"embed\" src=\"https://example.com/2\"></iframe>\n"
    );
}

#[test]
fn testDoesNotInterruptTables() {
    let html = convert(
        &MarkdownConverter::new(environment(Some(share(TableExtension)))),
        "| a |\n|---|\n| b |\nhttps://example.com/video",
    );

    assert!(
        html.contains("<tr>\n<td>https://example.com/video</td>\n</tr>\n</tbody>\n</table>"),
        "{html}"
    );
}

/// The anonymous start parser of the test: `!!` starts a paragraph.
#[derive(Debug)]
struct ParagraphStartParser;

impl Aware for ParagraphStartParser {}

impl BlockStartParserInterface for ParagraphStartParser {
    fn try_start(
        &self,
        cursor: &mut Cursor,
        _parser_state: &MarkdownParserState,
    ) -> Result<Option<BlockStart>> {
        if cursor.match_regex("/^!!/")?.is_none() {
            return Ok(BlockStart::none());
        }

        let parser = ParagraphContinueParser {
            block: Node::new(Paragraph::default()),
        };
        Ok(Some(BlockStart::of(vec![shared(parser)]).at(cursor)))
    }
}

/// Its anonymous block parser: one text for each line.
#[derive(Debug)]
struct ParagraphContinueParser {
    block: Node,
}

impl BlockContinueParserInterface for ParagraphContinueParser {
    fn get_block(&self) -> Node {
        self.block.clone()
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        Ok(if cursor.is_blank() {
            BlockContinue::none()
        } else {
            Some(BlockContinue::at(cursor))
        })
    }

    fn add_line(&mut self, line: &str) -> Result<()> {
        self.block.append_child(&Text::node(format!("{line}|")))
    }
}

#[test]
fn testDoesNotInterruptParagraphsFromCustomParsers() {
    let environment = environment(None);
    environment
        .add_block_start_parser(share(ParagraphStartParser), 500)
        .unwrap();

    assert_eq!(
        convert(
            &MarkdownConverter::new(environment),
            "!!one\nhttps://example.com/video\ntwo"
        ),
        "<p>one|https://example.com/video|two|</p>\n"
    );
}
