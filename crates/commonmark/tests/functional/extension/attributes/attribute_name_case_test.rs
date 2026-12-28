//! Upstream: league/commonmark tests/functional/Extension/Attributes/AttributeNameCaseTest.php

use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::attributes::AttributesExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::external_link::ExternalLinkExtension;
use php2rs_league_commonmark::extension::footnote::FootnoteExtension;
use php2rs_league_commonmark::extension::heading_permalink::HeadingPermalinkExtension;
use php2rs_league_commonmark::extension::table::TableExtension;
use php2rs_league_commonmark::share;
use rstest::rstest;

use crate::support::{convert, json_array, trim};

const EXTERNAL_LINK_CONFIG: &str = r#"{"external_link": {"internal_hosts": ["example.com"], "open_in_new_window": true, "nofollow": "external", "noopener": "external", "noreferrer": "external"}}"#;

const HEADING_PERMALINK_CONFIG: &str = r#"{"heading_permalink": {"apply_id_to_heading": true}}"#;

/// The extensions a case adds (`list<ExtensionInterface>`).
#[derive(Debug, Clone, Copy)]
enum Extra {
    None,
    ExternalLink,
    Footnote,
    HeadingPermalink,
    Table,
}

#[rstest]
#[case::rel_merges_with_external_link_rel(
    "[l](http://ext.com){REL=opener}",
    "<p><a rel=\"opener nofollow noopener noreferrer\" target=\"_blank\" href=\"http://ext.com\">l</a></p>",
    EXTERNAL_LINK_CONFIG,
    Extra::ExternalLink
)]
#[case::lowercase_rel_is_unchanged(
    "[l](http://ext.com){rel=opener}",
    "<p><a rel=\"opener nofollow noopener noreferrer\" target=\"_blank\" href=\"http://ext.com\">l</a></p>",
    EXTERNAL_LINK_CONFIG,
    Extra::ExternalLink
)]
#[case::target_cannot_override_external_link_target(
    "[l](http://ext.com){TARGET=_self}",
    "<p><a target=\"_blank\" rel=\"nofollow noopener noreferrer\" href=\"http://ext.com\">l</a></p>",
    EXTERNAL_LINK_CONFIG,
    Extra::ExternalLink
)]
#[case::href_cannot_override_link_destination(
    "[l](http://ok.com){HREF=\"javascript:alert(1)\"}",
    "<p><a href=\"http://ok.com\">l</a></p>",
    "[]",
    Extra::None
)]
#[case::safe_href_cannot_override_link_destination(
    "[l](http://ok.com){HREF=\"http://evil.com\"}",
    "<p><a href=\"http://ok.com\">l</a></p>",
    r#"{"allow_unsafe_links": false}"#,
    Extra::None
)]
#[case::src_cannot_override_image_source(
    "![i](http://ok.com/a.png){SRC=\"http://evil.com/b.png\"}",
    "<p><img src=\"http://ok.com/a.png\" alt=\"i\" /></p>",
    "[]",
    Extra::None
)]
#[case::href_cannot_override_footnote_reference(
    "x[^1]{HREF=http://evil.com}\n\n[^1]: note",
    "<p>x<sup id=\"fnref:1\"><a href=\"#fn:1\" class=\"footnote-ref\" role=\"doc-noteref\">1</a></sup></p>\n<div class=\"footnotes\" role=\"doc-endnotes\"><hr /><ol><li class=\"footnote\" id=\"fn:1\" role=\"doc-endnote\"><p>note&nbsp;<a class=\"footnote-backref\" rev=\"footnote\" href=\"#fnref:1\" role=\"doc-backlink\">↩</a></p></li></ol></div>",
    "[]",
    Extra::Footnote
)]
#[case::start_cannot_override_ordered_list_start(
    "{START=7}\n3. a",
    "<ol start=\"3\">\n<li>a</li>\n</ol>",
    "[]",
    Extra::None
)]
#[case::heading_id_is_handled_like_lowercase_id(
    "# H {ID=x}",
    "<h1 id=\"content-x\"><a href=\"#content-x\" class=\"heading-permalink\" aria-hidden=\"true\" tabindex=\"-1\" title=\"Permalink\">¶</a>H</h1>",
    HEADING_PERMALINK_CONFIG,
    Extra::HeadingPermalink
)]
#[case::heading_id_matches_lowercase_behavior(
    "# H {id=x}",
    "<h1 id=\"content-x\"><a href=\"#content-x\" class=\"heading-permalink\" aria-hidden=\"true\" tabindex=\"-1\" title=\"Permalink\">¶</a>H</h1>",
    HEADING_PERMALINK_CONFIG,
    Extra::HeadingPermalink
)]
#[case::id_then_hash_id_last_one_wins("x {ID=x #a}", "<p id=\"a\">x</p>", "[]", Extra::None)]
#[case::hash_id_then_id_last_one_wins("x {#a ID=x}", "<p id=\"x\">x</p>", "[]", Extra::None)]
#[case::title_variants_dedupe("x {Title=a title=b}", "<p title=\"b\">x</p>", "[]", Extra::None)]
#[case::block_attributes_are_lowercased(
    "{Title=a}\n{TITLE=b .c}\nx",
    "<p class=\"c\" title=\"b\">x</p>",
    "[]",
    Extra::None
)]
#[case::align_cannot_override_table_cell_alignment(
    "| a {ALIGN=right} |\n|:-|\n| b |",
    "<table>\n<thead>\n<tr>\n<th align=\"left\">a</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td align=\"left\">b</td>\n</tr>\n</tbody>\n</table>",
    "[]",
    Extra::Table
)]
#[case::allow_list_entries_are_case_insensitive(
    "x {.c #i title=t}",
    "<p class=\"c\" id=\"i\">x</p>",
    r#"{"attributes": {"allow": ["CLASS", "ID"]}}"#,
    Extra::None
)]
#[case::mixed_case_input_matches_lowercase_allow_list(
    "x {Data-Foo=1 ID=y TITLE=t}",
    "<p data-foo=\"1\" id=\"y\">x</p>",
    r#"{"attributes": {"allow": ["data-foo", "id"]}}"#,
    Extra::None
)]
#[case::event_handlers_are_still_dropped_with_an_allow_list(
    "x {ONCLICK=a id=b}",
    "<p id=\"b\">x</p>",
    r#"{"attributes": {"allow": ["id", "Class"]}}"#,
    Extra::None
)]
fn testAttributeNameCase(
    #[case] markdown: &str,
    #[case] expected: &str,
    #[case] config: &str,
    #[case] extensions: Extra,
) {
    let environment = Environment::new(&json_array(config)).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(AttributesExtension))
        .unwrap();
    match extensions {
        Extra::None => {}
        Extra::ExternalLink => {
            environment
                .add_extension(share(ExternalLinkExtension))
                .unwrap();
        }
        Extra::Footnote => {
            environment.add_extension(share(FootnoteExtension)).unwrap();
        }
        Extra::HeadingPermalink => {
            environment
                .add_extension(share(HeadingPermalinkExtension))
                .unwrap();
        }
        Extra::Table => {
            environment.add_extension(share(TableExtension)).unwrap();
        }
    }

    let actual = convert(&MarkdownConverter::new(environment), markdown);

    assert_eq!(trim(&actual), expected);
}
