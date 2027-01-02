//! Upstream: league/commonmark tests/functional/Extension/TableOfContents/TableOfContentsExtensionTest.php

#![expect(
    clippy::disallowed_types,
    reason = "event listeners are shared closures; the counter is shared with one"
)]

use std::cell::Cell;
use std::rc::Rc;

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::{Environment, EnvironmentRef};
use php2rs_league_commonmark::event::{
    DOCUMENT_PARSED_EVENT, DOCUMENT_PRE_RENDER_EVENT, DocumentParsedEvent, DocumentPreRenderEvent,
};
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::heading_permalink::HeadingPermalinkExtension;
use php2rs_league_commonmark::extension::table_of_contents::{
    TABLE_OF_CONTENTS, TableOfContentsExtension,
};
use php2rs_league_commonmark::share;
use rstest::rstest;

use super::super::table::{local_data, strip_front_matter};
use super::front_matter;
use crate::support::{convert, json_array};

/// `new Environment($config)` with the CommonMark core, heading permalink
/// and table of contents extensions.
fn environment(config: &PhpArray) -> EnvironmentRef {
    let environment = Environment::new(config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(HeadingPermalinkExtension))
        .unwrap();
    environment
        .add_extension(share(TableOfContentsExtension))
        .unwrap();
    environment
}

/// `createConverter($config)`.
fn create_converter(config: &PhpArray) -> MarkdownConverter {
    MarkdownConverter::new(environment(config))
}

/// `testWithLocalData()` for each `*.md` of the `md` directory.
#[test]
fn testWithLocalData() {
    let tests = local_data("functional/extension/table_of_contents/md", ".html");
    assert_eq!(tests.len(), 20);

    let failures: Vec<String> = tests
        .iter()
        .filter_map(|(test_name, input, html)| {
            let (has_front_matter, markdown) = strip_front_matter(input);
            assert_eq!(has_front_matter, front_matter(test_name) != "[]", "{test_name}");
            let converter = create_converter(&json_array(front_matter(test_name)));
            let actual_result = convert(&converter, markdown);
            (&actual_result != html).then(|| {
                format!(
                    "Unexpected result for \"{test_name}\" test\n=== markdown ===============\n{markdown}\n=== expected ===============\n{html}\n=== got ====================\n{actual_result}"
                )
            })
        })
        .collect();

    assert_eq!(failures, Vec::<String>::new());
}

/// `placeholderConfig()`.
fn placeholder_config() -> PhpArray {
    json_array(r#"{"table_of_contents": {"position": "placeholder", "placeholder": "[TOC]"}}"#)
}

#[rstest]
#[case::trailing_space("[TOC] ", "[TOC]")]
#[case::trailing_spaces_and_tab("[TOC]  \t", "[TOC]")]
#[case::indented_by_one_space(" [TOC]", "[TOC]")]
#[case::indented_by_three_spaces_with_trailing_space("   [TOC] ", "[TOC]")]
#[case::in_a_block_quote(">  [TOC] ", "> [TOC]")]
#[case::in_a_list_item("- [TOC] ", "- [TOC]")]
#[case::after_a_paragraph("Intro.\n [TOC] ", "Intro.\n[TOC]")]
fn testWhitespaceAroundThePlaceholderIsIgnored(#[case] markdown: &str, #[case] equivalent: &str) {
    let converter = create_converter(&placeholder_config());

    let expected = convert(&converter, &format!("{equivalent}\n\n# Alpha\n"));

    assert!(
        expected.contains("class=\"table-of-contents\""),
        "{expected}"
    );
    assert_eq!(
        convert(&converter, &format!("{markdown}\n\n# Alpha\n")),
        expected
    );
}

#[rstest]
#[case::indented_code_block("    [TOC]")]
#[case::indented_code_block_using_a_tab("\t[TOC]")]
#[case::text_before("See [TOC] ")]
#[case::text_after(" [TOC] below")]
fn testOtherContentOnTheLineIsNotAPlaceholder(#[case] markdown: &str) {
    let html = convert(
        &create_converter(&placeholder_config()),
        &format!("{markdown}\n\n# Alpha\n"),
    );

    assert!(!html.contains("class=\"table-of-contents\""), "{html}");
    assert!(html.contains("[TOC]"), "{html}");
}

/// `placeholderConfig()` with another placeholder.
fn converter_with_placeholder(placeholder: &str) -> MarkdownConverter {
    create_converter(&json_array(&format!(
        r#"{{"table_of_contents": {{"position": "placeholder", "placeholder": "{placeholder}"}}}}"#
    )))
}

#[rstest]
#[case::single_word("TOC", "TOC")]
#[case::several_words("Table of contents", "Table of contents")]
#[case::non_ascii_letters("目次", "目次")]
#[case::with_surrounding_whitespace("TOC", "   TOC ")]
#[case::in_a_list_item("TOC", "- TOC")]
#[case::after_a_paragraph("TOC", "Intro.\nTOC")]
#[case::above_a_setext_heading_underline("TOC", "TOC\n---")]
fn testPlaceholderCanStartWithALetter(#[case] placeholder: &str, #[case] markdown: &str) {
    let expected = convert(
        &converter_with_placeholder("[TOC]"),
        &format!("{}\n\n# Alpha\n", markdown.replace(placeholder, "[TOC]")),
    );

    assert!(
        expected.contains("class=\"table-of-contents\""),
        "{expected}"
    );
    assert_eq!(
        convert(
            &converter_with_placeholder(placeholder),
            &format!("{markdown}\n\n# Alpha\n")
        ),
        expected
    );
}

#[test]
fn testLineOnlyStartingWithThePlaceholderIsNotReplaced() {
    let html = convert(&converter_with_placeholder("TOC"), "TOC below\n\n# Alpha\n");

    assert!(!html.contains("class=\"table-of-contents\""), "{html}");
    assert!(html.contains("<p>TOC below</p>"), "{html}");
}

#[test]
fn testDocumentContainsOneTableOfContentsRegardlessOfPlaceholderCount() {
    let environment = environment(&placeholder_config());

    let found = Rc::new(Cell::new(0));
    let counter = Rc::clone(&found);
    environment
        .add_event_listener(
            DOCUMENT_PARSED_EVENT,
            Rc::new(move |event| {
                if let Some(event) = event.downcast_mut::<DocumentParsedEvent>() {
                    for node in event.get_document().iterator(0) {
                        if node.is_instance_of(TABLE_OF_CONTENTS) {
                            counter.set(counter.get() + 1);
                        }
                    }
                }
                Ok(())
            }),
            -200,
        )
        .unwrap();

    let html = MarkdownConverter::new(environment)
        .convert("[TOC]\n\n# Alpha\n\n[TOC]\n\n# Bravo\n\n[TOC]\n")
        .unwrap()
        .get_content()
        .to_owned();

    assert_eq!(found.get(), 1);
    assert_eq!(html.matches("class=\"table-of-contents\"").count(), 3);
}

#[test]
fn testTableOfContentsCanBeRepositionedBeforeRendering() {
    let environment = environment(&placeholder_config());

    environment
        .add_event_listener(
            DOCUMENT_PRE_RENDER_EVENT,
            Rc::new(|event| {
                if let Some(event) = event.downcast_mut::<DocumentPreRenderEvent>() {
                    for node in event.get_document().iterator(0) {
                        if node.is_instance_of(TABLE_OF_CONTENTS) {
                            node.detach();
                            event.get_document().prepend_child(&node)?;

                            return Ok(());
                        }
                    }
                }
                Ok(())
            }),
            0,
        )
        .unwrap();

    let html = MarkdownConverter::new(environment)
        .convert("Intro.\n\n[TOC]\n\n# Alpha\n")
        .unwrap()
        .get_content()
        .to_owned();

    // The listener should have moved the table of contents above the intro
    // paragraph
    assert!(
        html.find("class=\"table-of-contents\"") < html.find("<p>Intro.</p>"),
        "{html}"
    );
}

#[rstest]
#[case::top(
    "top",
    "Intro.\n\n# Alpha\n\n## Bravo\n",
    "<ul class=\"table-of-contents\">\n<li><a href=\"#content-alpha\">Alpha</a>\n<ul>\n<li><a href=\"#content-bravo\">Bravo</a></li>\n</ul>\n</li>\n</ul>\n<p>Intro.</p>\n<h1 id=\"content-alpha\">Alpha</h1>\n<h2 id=\"content-bravo\">Bravo</h2>\n"
)]
#[case::before_headings(
    "before-headings",
    "Intro.\n\n# Alpha\n\n## Bravo\n",
    "<p>Intro.</p>\n<ul class=\"table-of-contents\">\n<li><a href=\"#content-alpha\">Alpha</a>\n<ul>\n<li><a href=\"#content-bravo\">Bravo</a></li>\n</ul>\n</li>\n</ul>\n<h1 id=\"content-alpha\">Alpha</h1>\n<h2 id=\"content-bravo\">Bravo</h2>\n"
)]
#[case::placeholder(
    "placeholder",
    "Intro.\n\n[TOC]\n\n# Alpha\n\n## Bravo\n",
    "<p>Intro.</p>\n<ul class=\"table-of-contents\">\n<li><a href=\"#content-alpha\">Alpha</a>\n<ul>\n<li><a href=\"#content-bravo\">Bravo</a></li>\n</ul>\n</li>\n</ul>\n<h1 id=\"content-alpha\">Alpha</h1>\n<h2 id=\"content-bravo\">Bravo</h2>\n"
)]
fn testHeadingsWithAnIdButNoPermalinkAnchorAreListed(
    #[case] position: &str,
    #[case] markdown: &str,
    #[case] expected: &str,
) {
    let converter = create_converter(&json_array(&format!(
        r#"{{
            "heading_permalink": {{"insert": "none", "apply_id_to_heading": true}},
            "table_of_contents": {{"position": "{position}", "placeholder": "[TOC]"}}
        }}"#
    )));

    assert_eq!(convert(&converter, markdown), expected);
}

#[test]
fn testHeadingsWithNothingToLinkToAreNotListed() {
    let converter = create_converter(&json_array(r#"{"heading_permalink": {"insert": "none"}}"#));

    assert_eq!(convert(&converter, "# Alpha"), "<h1>Alpha</h1>\n");
}
