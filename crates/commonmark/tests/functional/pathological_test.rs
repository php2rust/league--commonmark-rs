//! The inputs of upstream's pathological script that versions 2.11.0 to
//! 2.13.3 added: each must be converted in about linear time.
//!
//! The sizes are large enough that quadratic work exceeds the time limit in
//! a debug build.
//!
//! Upstream: league/commonmark tests/pathological/test.php

use std::fmt::Write;
use std::time::{Duration, Instant};

use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::delimiter::Delimiter;
use php2rs_league_commonmark::delimiter::processor::DelimiterProcessorInterface;
use php2rs_league_commonmark::environment::{Aware, Environment, EnvironmentRef};
use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::attributes::AttributesExtension;
use php2rs_league_commonmark::extension::autolink::AutolinkExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::emoji::EmojiExtension;
use php2rs_league_commonmark::extension::footnote::FootnoteExtension;
use php2rs_league_commonmark::extension::heading_permalink::HeadingPermalinkExtension;
use php2rs_league_commonmark::extension::strikethrough::StrikethroughExtension;
use php2rs_league_commonmark::extension::table::TableExtension;
use php2rs_league_commonmark::extension::table_of_contents::TableOfContentsExtension;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::inline::Text;
use php2rs_league_commonmark::share;
use rstest::rstest;

use super::delimiter::delimiter_processing_test::{
    UPPERCASE_TEXT, UppercaseDelimiterProcessor, UppercaseTextRenderer,
};
use super::delimiter::delimiter_without_index_test::DoubleBraceParser;
use crate::support::{convert, json_array, trim};

const TIME_LIMIT: Duration = Duration::from_secs(30);

fn environment(config: &str) -> EnvironmentRef {
    let environment = Environment::new(&json_array(config)).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
}

#[track_caller]
fn convert_in_time(environment: EnvironmentRef, input: &str) -> String {
    let converter = MarkdownConverter::new(environment);
    let start = Instant::now();
    let html = convert(&converter, input);
    let elapsed = start.elapsed();
    assert!(elapsed < TIME_LIMIT, "too slow: {elapsed:?}");
    html
}

/// `assertSame($expected, $actual)`, with only the first difference of the
/// long outputs in the message.
#[track_caller]
fn assert_same(expected: &str, actual: &str) {
    let difference = expected
        .chars()
        .zip(actual.chars())
        .position(|(e, a)| e != a)
        .unwrap_or_else(|| expected.chars().count().min(actual.chars().count()));
    let context = |s: &str| {
        s.chars()
            .skip(difference.saturating_sub(40))
            .take(120)
            .collect::<String>()
    };
    assert!(
        expected == actual,
        "different at character {difference}:\n{}\n{}",
        context(expected),
        context(actual)
    );
}

/// The output is not checked upstream when `expected` is empty.
#[rstest]
#[case::email_autolink_followed_by_many_trailing_periods(
    format!("a@b.com{}", ".".repeat(100_000)),
    format!("<p><a href=\"mailto:a@b.com\">a@b.com</a>{}</p>", ".".repeat(100_000)),
)]
#[case::email_autolink_candidate_ending_in_many_periods(
    format!("a@b.{}", ".".repeat(100_000)),
    format!("<p>a@b.{}</p>", ".".repeat(100_000)),
)]
#[case::email_autolink_with_many_domain_labels(
    format!("a@b{} contact@example.com", ".a".repeat(100_000)),
    format!(
        "<p><a href=\"mailto:a@b{0}\">a@b{0}</a> <a href=\"mailto:contact@example.com\">contact@example.com</a></p>",
        ".a".repeat(100_000)
    ),
)]
#[case::rejected_email_autolink_with_many_domain_labels(
    format!("a@b{}.1 contact@example.com", ".a".repeat(100_000)),
    format!(
        "<p>a@b{}.1 <a href=\"mailto:contact@example.com\">contact@example.com</a></p>",
        ".a".repeat(100_000)
    ),
)]
#[case::email_autolink_candidates_without_a_domain(
    format!("{}contact@example.com", "a@ ".repeat(50_000)),
    format!(
        "<p>{}<a href=\"mailto:contact@example.com\">contact@example.com</a></p>",
        "a@ ".repeat(50_000)
    ),
)]
#[case::email_autolink_candidates_each_followed_by_another_at(
    format!("{} contact@example.com", "a.1@".repeat(50_000)),
    format!(
        "<p>{} <a href=\"mailto:contact@example.com\">contact@example.com</a></p>",
        "a.1@".repeat(50_000)
    ),
)]
#[case::email_autolink_candidates_without_a_domain_dot(
    format!("{} contact@example.com", "a@b+".repeat(50_000)),
    format!(
        "<p>{} <a href=\"mailto:contact@example.com\">contact@example.com</a></p>",
        "a@b+".repeat(50_000)
    ),
)]
#[case::email_autolink_with_a_long_xmpp_resource(
    format!("xmpp:a@b.c/{}a", "a.".repeat(100_000)),
    format!("<p><a href=\"xmpp:a@b.c/{0}a\">xmpp:a@b.c/{0}a</a></p>", "a.".repeat(100_000)),
)]
#[case::rejected_email_autolinks_with_an_empty_xmpp_resource(
    format!("{}a", "xmpp:a@b.c2/... ".repeat(20_000)),
    format!("<p>{}a</p>", "xmpp:a@b.c2/... ".repeat(20_000)),
)]
#[case::repeated_email_autolink_schemes(
    "mailto:xmpp:".repeat(20_000),
    format!("<p>{}</p>", "mailto:xmpp:".repeat(20_000)),
)]
#[case::rejected_url_autolink_hosts_followed_by_long_paths("(http://a_b/".repeat(20_000), String::new())]
#[case::rejected_www_autolink_hosts_followed_by_long_paths("(www.a_b.c/".repeat(20_000), String::new())]
#[case::url_autolink_hosts_starting_with_punctuation("(http://-a.b/".repeat(20_000), String::new())]
#[case::non_ascii_url_autolink_hosts(format!("www.{}", "é".repeat(100_000)), String::new())]
#[case::overlapping_www_autolink_prefixes_in_one_long_host("_www.a".repeat(20_000), String::new())]
#[case::overlapping_www_autolink_prefixes_with_long_labels(
    format!("_www.{}", "a".repeat(100)).repeat(5_000),
    String::new(),
)]
#[case::rejected_www_autolink_hosts_followed_by_symbols("~www.a_a+".repeat(20_000), String::new())]
#[case::url_autolink_host_that_alternates_letters_and_symbols(
    format!("www.{}.com www.x.com", "a+".repeat(100_000)),
    format!(
        "<p><a href=\"http://www.{0}.com\">www.{0}.com</a> <a href=\"http://www.x.com\">www.x.com</a></p>",
        "a+".repeat(100_000)
    ),
)]
#[case::repeated_autolink_prefixes_with_no_dot_or_tag_after_them(
    "(http://a+".repeat(20_000),
    String::new(),
)]
#[case::url_autolinks_with_many_opening_brackets_in_the_query(
    format!("http://a.b/?{0}^ http://c.d\n\n[a http://a.b/?{0}^ http://c.d", "a[".repeat(30_000)),
    {
        let url = format!("http://a.b/?{}a", "a[".repeat(29_999));
        let links = format!(
            "<a href=\"{url}\">{url}</a>[^ <a href=\"http://c.d\">http://c.d</a></p>"
        );
        format!("<p>{links}\n<p>[a {links}")
    },
)]
#[case::underscores_that_could_start_an_email_address(
    "_a".repeat(20_000),
    format!("<p>{}</p>", "_a".repeat(20_000)),
)]
#[case::email_autolinks_before_underscores_that_close_nothing(
    format!("{}{}a\n", "*a ".repeat(10_000), "a@b.c_ ".repeat(10_000)),
    format!("<p>{}{}a</p>", "*a ".repeat(10_000), "a@b.c_ ".repeat(10_000)),
)]
#[case::email_autolinks_before_underscores_that_close_emphasis(
    format!("{}a\n", "_a@b.c_ ".repeat(10_000)),
    format!(
        "<p>{}a</p>",
        "<em><a href=\"mailto:a@b.c\">a@b.c</a></em> ".repeat(10_000)
    ),
)]
fn autolinks_are_found_in_linear_time(#[case] input: String, #[case] expected: String) {
    let environment = environment("{}");
    environment.add_extension(share(AutolinkExtension)).unwrap();

    let html = convert_in_time(environment, &input);

    if !expected.is_empty() {
        assert_same(&expected, trim(&html));
    }
}

#[rstest]
#[case::many_emoji_shortcodes(":heart:".repeat(20_000), "❤\u{fe0f}".repeat(20_000))]
#[case::many_unknown_emoji_shortcodes(
    format!(":heart:{}", " :unknown:".repeat(20_000)),
    format!("❤\u{fe0f}{}", " :unknown:".repeat(20_000)),
)]
#[case::many_colons_that_could_start_or_end_an_emoji_shortcode(
    format!(":heart: {}", ":a".repeat(20_000)),
    format!("❤\u{fe0f} {}", ":a".repeat(20_000)),
)]
#[case::many_array_slices_with_emoji_shortcodes(
    format!("{}:heart:", "a[:-1:][0] a[:100:, 0] ".repeat(10_000)),
    format!("{}❤\u{fe0f}", "a[:-1:][0] a[:100:, 0] ".repeat(10_000)),
)]
#[case::multibyte_text_with_emoji_shortcodes_inside_of_words(
    format!(":heart: é{}", "a:heart:".repeat(20_000)),
    format!("❤\u{fe0f} é{}", "a:heart:".repeat(20_000)),
)]
#[case::unclosed_emoji_shortcode(
    format!(":heart: :{}", "a".repeat(200_000)),
    format!("❤\u{fe0f} :{}", "a".repeat(200_000)),
)]
fn emoji_in_linear_time(#[case] input: String, #[case] expected: String) {
    let environment = environment("{}");
    environment.add_extension(share(EmojiExtension)).unwrap();

    let html = convert_in_time(environment, &input);

    assert_same(&format!("<p>{expected}</p>"), trim(&html));
}

/// GHSA-3jp3-hwvj-8g9p, test 1.
#[test]
fn many_tables_with_auto_completed_cells() {
    let environment = environment("{}");
    environment.add_extension(share(TableExtension)).unwrap();
    let n = 20;
    // Each table is missing exactly 10,000 cells, so the first one uses the whole default limit
    let table = format!(
        "{}|\n{}|\n{}\n",
        "|a".repeat(101),
        "|-".repeat(101),
        "a\n".repeat(100)
    );

    let html = convert_in_time(environment, &table.repeat(n));

    let head = format!(
        "<table>\n<thead>\n<tr>\n{}</tr>\n</thead>\n<tbody>\n",
        "<th>a</th>\n".repeat(101)
    );
    let full_row = format!("<tr>\n<td>a</td>\n{}</tr>\n", "<td></td>\n".repeat(100));
    let first = format!("{head}{}</tbody>\n</table>\n", full_row.repeat(100));
    let other = format!(
        "{head}{}</tbody>\n</table>\n",
        "<tr>\n<td>a</td>\n</tr>\n".repeat(100)
    );
    let expected = format!("{first}{}", other.repeat(n - 1));
    assert_same(&expected, &html);
}

/// GHSA-3jp3-hwvj-8g9p, test 2.
#[test]
fn long_heading_repeated_by_table_of_contents_placeholders() {
    let environment = environment(
        r#"{"table_of_contents": {"position": "placeholder", "placeholder": "[TOC]", "max_placeholder_entries": 1000}}"#,
    );
    environment
        .add_extension(share(HeadingPermalinkExtension))
        .unwrap();
    environment
        .add_extension(share(TableOfContentsExtension))
        .unwrap();
    let input = format!(
        "# x{}\n\n{}",
        "\"".repeat(16_000),
        "[TOC]\n\n".repeat(1_000)
    );

    let html = convert_in_time(environment, &input);

    // The budget bounds the output: without it, each of the 1,000
    // placeholders would repeat the heading (96,000 bytes when escaped)
    assert!(html.len() < 20_000_000, "{} bytes", html.len());
}

#[test]
fn many_tables_inside_deeply_nested_lists() {
    let environment = environment("{}");
    environment.add_extension(share(TableExtension)).unwrap();
    let n = 50;
    let tabs = "\t".repeat(n);

    convert_in_time(
        environment,
        &format!(
            "{}x\n\n{}",
            "- ".repeat(2 * n),
            format!("{tabs}a|b\n{tabs}-|-\n\n").repeat(n)
        ),
    );
}

#[test]
fn repeated_footnote_references_with_case_variant_labels() {
    let environment = environment("{}");
    environment.add_extension(share(FootnoteExtension)).unwrap();
    let mut references = String::new();
    let mut definitions = String::new();
    for i in 0..4_000 {
        let label: String = (0..16)
            .map(|bit| if (i >> bit) & 1 == 1 { 'A' } else { 'a' })
            .collect();
        write!(references, "x[^{label}] y[^{label}] ").unwrap();
        write!(definitions, "[^{label}]: z\n\n").unwrap();
    }

    convert_in_time(environment, &format!("{references}\n\n{definitions}"));
}

fn footnotes_environment() -> EnvironmentRef {
    let environment = environment("{}");
    environment.add_extension(share(FootnoteExtension)).unwrap();
    environment
}

fn footnotes_attributes_environment() -> EnvironmentRef {
    let environment = footnotes_environment();
    environment
        .add_extension(share(AttributesExtension))
        .unwrap();
    environment
}

#[test]
fn emphasis_next_to_unmatched_tildes() {
    let environment = environment("{}");
    environment
        .add_extension(share(StrikethroughExtension))
        .unwrap();
    let n = 10_000;

    let html = convert_in_time(environment, &"a**~~~b".repeat(2 * n));

    assert_same(
        &format!("<p>{}</p>", "a<strong>~~~ba</strong>~~~b".repeat(n)),
        trim(&html),
    );
}

/// `TransparentTestDelimiterProcessor`.
#[derive(Debug)]
struct TransparentTestDelimiterProcessor(&'static str);

impl Aware for TransparentTestDelimiterProcessor {}

impl DelimiterProcessorInterface for TransparentTestDelimiterProcessor {
    fn get_opening_character(&self) -> String {
        self.0.to_owned()
    }

    fn get_closing_character(&self) -> String {
        self.0.to_owned()
    }

    fn get_min_length(&self) -> i64 {
        1
    }

    fn get_delimiter_use(&self, _opener: &Delimiter, _closer: &Delimiter) -> Result<i64> {
        Ok(1)
    }

    fn process(&self, opener: &Node, closer: &Node, _delimiter_use: i64) -> Result<()> {
        opener.insert_after(&Text::node("(1)"))?;
        closer.insert_before(&Text::node("(/1)"))
    }

    fn is_transparent(&self) -> bool {
        true
    }
}

/// Each run must stop at its own character instead of looking past all the
/// others.
#[test]
fn transparent_delimiters_next_to_each_other() {
    let environment = environment("{}");
    for character in ["@", "=", "^"] {
        environment
            .add_delimiter_processor(share(TransparentTestDelimiterProcessor(character)))
            .unwrap();
    }

    convert_in_time(environment, &"@=^".repeat(10_000));
}

#[test]
fn delimiters_without_an_index() {
    let environment = environment("{}");
    environment
        .add_inline_parser(share(DoubleBraceParser { with_index: false }), 0)
        .unwrap();
    environment
        .add_delimiter_processor(share(UppercaseDelimiterProcessor))
        .unwrap();
    environment
        .add_renderer(UPPERCASE_TEXT, share(UppercaseTextRenderer), 0)
        .unwrap();
    let openers = "{{a ".repeat(20_000);

    let html = convert_in_time(environment, &format!("{openers}[{{{{y}}}}](/u)"));

    assert_same(
        &format!("<p>{openers}<a href=\"/u\">Y</a></p>"),
        trim(&html),
    );
}

#[test]
fn full_reference_links_with_long_multibyte_labels() {
    let n = 100;
    let [short, long] = [999, 1000].map(|length| "中".repeat(length));
    let too_long = format!("[a][{long}]").repeat(n);

    let html = convert_in_time(
        environment("{}"),
        &format!(
            "[{short}]: /u\n\n{too_long}{}",
            format!("[a][{short}]").repeat(n)
        ),
    );

    assert_same(
        &format!("<p>{too_long}{}</p>", "<a href=\"/u\">a</a>".repeat(n)),
        trim(&html),
    );
}

#[rstest]
#[case::footnote_references_closing_inside_code_spans("[^`x] ".repeat(10_000) + "\n")]
#[case::footnote_references_with_escaped_backticks("[^\\`x] ".repeat(10_000) + "\n")]
#[case::inline_footnotes_with_unclosed_bracket_pairs("^[a [b] ".repeat(5_000) + "\n")]
#[case::inline_footnotes_with_unclosed_html_and_link_destinations(
    "^[a <!-- <a title=\"` [b](c \"".repeat(5_000) + "\n"
)]
#[case::inline_footnotes_hidden_in_link_destinations(
    format!("^[a {}^[a\n", "[b](^[a) ".repeat(5_000))
)]
#[case::inline_footnotes_hidden_in_code_spans_that_start_in_link_destinations(
    format!("^[a {}^[a\n", "[b](`) `^[a` ".repeat(5_000))
)]
#[case::inline_footnotes_hidden_in_html_after_link_destinations(
    format!("é^[a {}\t-->\n", "[b](`) <!--` ^[a ".repeat(5_000))
)]
// With few footnotes for the size, most searches happen before the limit on
// reading text again is reached
#[case::inline_footnotes_hidden_before_unclosed_link_destinations(
    format!(
        "^[a {}{}^[{}\n",
        "[b](^[a) ".repeat(100),
        "[z](".repeat(31),
        "x".repeat(10_000)
    )
)]
#[case::inline_footnotes_hidden_before_an_unclosed_html_tag(
    format!("é^[a {}<a b=\"^[\"{}\n", "[b](^[a) ".repeat(100), " b".repeat(10_000))
)]
#[case::inline_footnotes_after_comment_openers_in_attributes(
    format!("é{}\t-->\n", "x{a=\"<!--\"} ^[a ".repeat(5_000))
)]
#[case::footnote_references_containing_comment_openers_in_attributes(
    format!("é{}\t-->\n", "[^y{a=\"<!--x\"}] ".repeat(5_000))
)]
fn footnotes_in_linear_time(#[case] input: String) {
    let environment = if input.contains("{a=") {
        footnotes_attributes_environment()
    } else {
        footnotes_environment()
    };

    convert_in_time(environment, &input);
}

#[test]
fn inline_footnotes_closing_inside_a_code_span() {
    let openers = "^[a ".repeat(10_000);

    let html = convert_in_time(footnotes_environment(), &format!("{openers}`]`\n"));

    assert_same(&format!("<p>{openers}<code>]</code></p>"), trim(&html));
}

/// Each footnote skips to a backtick run just before the one that the
/// previous footnote skipped to.
#[test]
fn inline_footnotes_jumping_to_unclosed_backtick_runs_in_reverse_order() {
    // 1.35 * 200,000 ** (1 / 3)
    let ticks: Vec<String> = (1..=78).map(|i| "`".repeat(i + 1)).collect();
    let notes = ticks.iter().fold(String::new(), |notes, ticks| {
        notes + "^[[]{a=\"" + ticks + "\"}"
    });
    let reversed: Vec<&str> = ticks.iter().rev().map(String::as_str).collect();

    convert_in_time(
        footnotes_attributes_environment(),
        &format!(
            "{notes} {} ^[ {}\n",
            reversed.join(" "),
            "` ".repeat(200_000)
        ),
    );
}

#[rstest]
#[case::queries_inside_open_brackets(
    format!("{}{}\n", "[ ".repeat(5_000), "](http://a.b/?c".repeat(5_000))
)]
#[case::many_bracket_pairs_in_the_query(
    format!("[ http://a.b/?{}\n", "[]".repeat(10_000))
)]
fn url_autolinks_in_brackets(#[case] input: String) {
    let environment = environment("{}");
    environment.add_extension(share(AutolinkExtension)).unwrap();

    convert_in_time(environment, &input);
}
