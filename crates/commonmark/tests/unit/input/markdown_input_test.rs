//! Upstream: league/commonmark tests/unit/Input/MarkdownInputTest.php

use php2rs_league_commonmark::input::MarkdownInput;

use crate::support::assert_error;

#[test]
fn testConstructorAndGetter() {
    let markdown = MarkdownInput::from_text("# Hello World!");
    assert_eq!(markdown.get_content(), "# Hello World!");
}

#[test]
fn testInvalidContent() {
    assert_error(
        MarkdownInput::new(&[250], 0),
        "League\\CommonMark\\Exception\\UnexpectedEncodingException",
        "",
    );
}

#[test]
fn testGetLines() {
    let markdown = MarkdownInput::from_text("# Hello World!\n\nThis is just a test.\n");
    assert_eq!(
        markdown.get_lines(),
        [(1, "# Hello World!"), (2, ""), (3, "This is just a test.")]
    );
}

#[test]
fn testLineOffset() {
    let markdown = MarkdownInput::new(b"# Hello World!\n\nThis is just a test.\n", 3).unwrap();
    assert_eq!(
        markdown.get_lines(),
        [(4, "# Hello World!"), (5, ""), (6, "This is just a test.")]
    );
}

#[test]
fn testGetLineCount() {
    let markdown = MarkdownInput::from_text("# Hello World!\n\nThis is just a test.\n");
    assert_eq!(markdown.get_line_count(), 3);
}
