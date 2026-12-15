//! Upstream: league/commonmark tests/functional/LongLineTest.php

use crate::support::{common_mark_converter, convert, trim};

const LENGTH: usize = 100_000;

/// `provideTestCases()`: name, input, expected output, config.
fn provide_test_cases() -> Vec<(&'static str, String, String, &'static str)> {
    let a = "a".repeat(LENGTH);
    let labels = format!("b{}", ".c".repeat(LENGTH / 2));
    let local = "a".repeat(256_000);
    let tag_name = "a".repeat(300_000);
    let info = "a".repeat(1_100_000);

    vec![
        (
            "thematic break",
            "-".repeat(LENGTH),
            "<hr />".to_owned(),
            "[]",
        ),
        (
            "thematic break with spaces",
            "- ".repeat(LENGTH / 2),
            "<hr />".to_owned(),
            "[]",
        ),
        (
            "thematic break with tabs",
            "*\t".repeat(LENGTH / 2),
            "<hr />".to_owned(),
            "[]",
        ),
        (
            "link destination in braces",
            format!("[a](<{a}>)"),
            format!("<p><a href=\"{a}\">a</a></p>"),
            "[]",
        ),
        (
            "link destination in braces followed by another",
            format!("[a](<{a}>) [b](<ok>)"),
            format!("<p><a href=\"{a}\">a</a> <a href=\"ok\">b</a></p>"),
            "[]",
        ),
        (
            "reference definition destination in braces",
            format!("[a]: <{a}>\n\n[a]"),
            format!("<p><a href=\"{a}\">a</a></p>"),
            "[]",
        ),
        (
            "reference definition title",
            format!("[a]: /u \"{a}\"\n\n[a]"),
            format!("<p><a href=\"/u\" title=\"{a}\">a</a></p>"),
            "[]",
        ),
        (
            "reference definition title over several lines",
            format!("[a]: /u \"x\n{a}\n\"\n\n[a]"),
            format!("<p><a href=\"/u\" title=\"x\n{a}\n\">a</a></p>"),
            "[]",
        ),
        (
            "email autolink with many labels",
            format!("<http://ok.example> <a@{labels}>"),
            format!(
                "<p><a href=\"http://ok.example\">http://ok.example</a> <a href=\"mailto:a@{labels}\">a@{labels}</a></p>"
            ),
            "[]",
        ),
        (
            "email autolink followed by inline HTML",
            format!("<{local}@b.c> <b>x</b>"),
            format!("<p><a href=\"mailto:{local}@b.c\">{local}@b.c</a> <b>x</b></p>"),
            "[]",
        ),
        (
            "long tag name followed by inline HTML",
            format!("x <{tag_name}=> <b>z</b>"),
            format!("<p>x &lt;{tag_name}=&gt; <b>z</b></p>"),
            "[]",
        ),
        (
            "fenced code with a long info string",
            format!("```{info}\n<script>\n```"),
            format!("<pre><code class=\"language-{info}\">&lt;script&gt;\n</code></pre>"),
            r#"{"html_input": "allow"}"#,
        ),
    ]
}

#[test]
fn testLongLine() {
    let failures: Vec<&str> = provide_test_cases()
        .into_iter()
        .filter(|(_, input, expected_output, config)| {
            trim(&convert(&common_mark_converter(config), input)) != expected_output
        })
        .map(|(name, ..)| name)
        .collect();

    assert_eq!(failures, Vec::<&str>::new());
}
