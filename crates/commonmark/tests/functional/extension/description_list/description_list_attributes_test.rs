//! Upstream: league/commonmark tests/functional/Extension/DescriptionList/DescriptionListAttributesTest.php

use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::attributes::AttributesExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::description_list::DescriptionListExtension;
use php2rs_league_commonmark::share;
use rstest::rstest;

use crate::support::{convert, json_array};

/// A converter with the CommonMark core, description list and attributes
/// extensions, and the config as JSON.
pub fn converter(config: &str) -> MarkdownConverter {
    let environment = Environment::new(&json_array(config)).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(DescriptionListExtension))
        .unwrap();
    environment
        .add_extension(share(AttributesExtension))
        .unwrap();

    MarkdownConverter::new(environment)
}

#[rstest]
#[case::after_the_list("T\n: d\n{.x}\n", "<dl class=\"x\">\n<dt>T</dt>\n<dd>d</dd>\n</dl>\n")]
#[case::on_their_own_line_in_a_description(
    "T\n: d\n  {.z}\n",
    "<dl>\n<dt>T</dt>\n<dd class=\"z\">d</dd>\n</dl>\n"
)]
#[case::several_paragraphs_in_a_tight_description(
    "T\n: a {.p}\n  # h\n  b {.q}\n",
    "<dl>\n<dt>T</dt>\n<dd class=\"p q\">a\n<h1>h</h1>\nb</dd>\n</dl>\n"
)]
#[case::inline_in_a_tight_description(
    "T\n: *d*{.z}\n",
    "<dl>\n<dt>T</dt>\n<dd><em class=\"z\">d</em></dd>\n</dl>\n"
)]
#[case::list_item_in_a_tight_description(
    "T\n: - a {.z}\n",
    "<dl>\n<dt>T</dt>\n<dd><ul>\n<li class=\"z\">a</li>\n</ul></dd>\n</dl>\n"
)]
fn testAttributes(#[case] input: &str, #[case] expected: &str) {
    assert_eq!(convert(&converter("{}"), input), expected);
}

#[rstest]
#[case::event_handlers("{onclick=\"alert(1)\" OnFocus=x title=t}", "{}", " title=\"t\"")]
#[case::unsafe_links(
    "{href=\"javascript:alert(1)\" src=\"data:text/html,x\" title=t}",
    r#"{"allow_unsafe_links": false}"#,
    " title=\"t\""
)]
#[case::safe_links(
    "{href=\"https://example.com\"}",
    r#"{"allow_unsafe_links": false}"#,
    " href=\"https://example.com\""
)]
#[case::allowlist(
    "{.c style=\"color:red\" title=t}",
    r#"{"attributes": {"allow": ["title"]}}"#,
    " title=\"t\""
)]
#[case::escaping(
    "{title='\"><script>&'}",
    "{}",
    " title=\"&quot;&gt;&lt;script&gt;&amp;\""
)]
fn testAttributesAreFilteredAndEscaped(
    #[case] attributes: &str,
    #[case] config: &str,
    #[case] expected: &str,
) {
    let input = format!("{attributes}\nT {attributes}\n: d {attributes}\n");

    assert_eq!(
        convert(&converter(config), &input),
        format!("<dl{expected}>\n<dt{expected}>T</dt>\n<dd{expected}>d</dd>\n</dl>\n")
    );
}
