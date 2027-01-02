//! Upstream: league/commonmark tests/functional/Extension/SmartPunct/SmartPunctFunctionalTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::smart_punct::SmartPunctExtension;
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::util::spec_reader;

use crate::support::{convert, data_path, json_array};

/// `setUp()`.
fn converter() -> MarkdownConverter {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(SmartPunctExtension))
        .unwrap();
    MarkdownConverter::new(environment)
}

/// The examples `dataProvider()` adds after the spec file's.
const EXTRA: &[(&str, &str, &str)] = &[
    (
        "Existing formatted quotes should be preserved (issue #1030)",
        "In the middle to late ’90s, it was chaos. \"We couldn't get out of that rut.\"",
        "<p>In the middle to late ’90s, it was chaos. “We couldn’t get out of that rut.”</p>\n",
    ),
    (
        "already-formatted quotes are kept as-is",
        "\"Plain quotes\", “normal quotes”, and ”backwards quotes“",
        "<p>“Plain quotes”, “normal quotes”, and ”backwards quotes“</p>\n",
    ),
    (
        "unpaired double quote that can only close",
        "a\" b",
        "<p>a” b</p>\n",
    ),
    (
        "unpaired double quote after a digit",
        "a 12\" ruler",
        "<p>a 12” ruler</p>\n",
    ),
    (
        "unpaired double quote closing after emphasis",
        "*a*\"",
        "<p><em>a</em>”</p>\n",
    ),
    (
        "unpaired double quote that can only open",
        "a \"b",
        "<p>a “b</p>\n",
    ),
    (
        "emphasis removes a quote opener between its delimiters",
        "*'90s*'",
        "<p><em>’90s</em>’</p>\n",
    ),
    (
        "quote pair at the start of link text",
        "['a'](u)",
        "<p><a href=\"u\">‘a’</a></p>\n",
    ),
    ("escaped first hyphen of a dash", "\\---", "<p>-–</p>\n"),
    (
        "escaped first hyphen of a longer dash",
        "a\\-----b",
        "<p>a-––b</p>\n",
    ),
    (
        "escaped first period of an ellipsis",
        "\\....",
        "<p>.…</p>\n",
    ),
    (
        "escaped first period of a longer run",
        "\\......",
        "<p>.…..</p>\n",
    ),
    (
        "escaped first period of a run of two ellipses",
        "\\.......",
        "<p>.……</p>\n",
    ),
    (
        "escaped period after an escaped backslash",
        "\\\\\\....",
        "<p>\\.…</p>\n",
    ),
    (
        "unescaped periods after an escaped backslash",
        "\\\\......",
        "<p>\\……</p>\n",
    ),
    (
        "escaped first period of a spaced ellipsis",
        "\\. . . .",
        "<p>. …</p>\n",
    ),
    (
        "escaped dash and ellipsis characters that leave nothing to convert",
        "\\-- \\... \\. . .",
        "<p>-- ... . . .</p>\n",
    ),
    (
        "extra periods and hyphens around unescaped ellipses and dashes",
        "..... . . . . a----b",
        "<p>….… . . a––b</p>\n",
    ),
    (
        "quote pair keeps an emphasis opener between its delimiters",
        "'I *can't* believe it,' he said.",
        "<p>‘I <em>can’t</em> believe it,’ he said.</p>\n",
    ),
    (
        "emphasis crossing a double quote pair",
        "\"*a\" b*",
        "<p>“<em>a” b</em></p>\n",
    ),
    (
        "quote pair keeps a quote opener of the other kind between its delimiters",
        "\"'a\" b'",
        "<p>“‘a” b’</p>\n",
    ),
    (
        "apostrophe right after a link is not an opening quote",
        "[Foo](/u)'s friends' house",
        "<p><a href=\"/u\">Foo</a>’s friends’ house</p>\n",
    ),
    (
        "apostrophe right after a closing bracket is not an opening quote",
        "[a]'s b'",
        "<p>[a]’s b’</p>\n",
    ),
    (
        "apostrophe right after a closing parenthesis is not an opening quote",
        "The API (REST)'s clients' keys",
        "<p>The API (REST)’s clients’ keys</p>\n",
    ),
    (
        "single quote right after a closing parenthesis never opens a quotation",
        "(a)'b'",
        "<p>(a)’b’</p>\n",
    ),
    (
        "double quotes right after a closing parenthesis are still curly",
        "(a)\"b\" c",
        "<p>(a)“b” c</p>\n",
    ),
    (
        "double quote between an opening parenthesis and emphasis opens a quotation",
        "The film (\"*Metropolis*\")",
        "<p>The film (“<em>Metropolis</em>”)</p>\n",
    ),
    (
        "double quote between an opening bracket and other punctuation opens a quotation",
        "He agreed [\"...\"]",
        "<p>He agreed [“…”]</p>\n",
    ),
    (
        "single quote between an opening parenthesis and emphasis opens a quotation",
        "The film ('*Metropolis*')",
        "<p>The film (‘<em>Metropolis</em>’)</p>\n",
    ),
    (
        "quote between an opening bracket and a space does not open a quotation",
        "(\" a\")",
        "<p>(” a”)</p>\n",
    ),
];

/// `testSpecExample()` over commonmark.js 0.31.1 `test/smart_punct.txt`
/// and the examples added to it.
#[test]
fn testSpecExample() {
    let converter = converter();
    let mut examples: Vec<(String, String, String)> =
        spec_reader::read_file(&data_path("spec/commonmark.js-smart_punct.txt"))
            .unwrap()
            .into_iter()
            .map(|(name, example)| (name, example.input, example.output))
            .collect();
    assert_eq!(examples.len(), 15);
    examples.extend(EXTRA.iter().map(|(name, input, output)| {
        (
            (*name).to_owned(),
            (*input).to_owned(),
            (*output).to_owned(),
        )
    }));

    let failures: Vec<String> = examples
        .iter()
        .filter_map(|(name, input, output)| {
            let actual_result = convert(&converter, input);
            (&actual_result != output).then(|| {
                format!("{name}\n=== markdown ===\n{input}\n=== expected ===\n{output}\n=== got ===\n{actual_result}")
            })
        })
        .collect();

    assert_eq!(failures, Vec::<String>::new());
}

#[test]
fn testDoubleQuoteAfterClosingBracketUsesCustomQuoteCharacters() {
    let environment = Environment::new(&json_array(
        r#"{"smartpunct": {"double_quote_opener": "„", "double_quote_closer": "“"}}"#,
    ))
    .unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(SmartPunctExtension))
        .unwrap();

    assert_eq!(
        "<p>(a)„b“ and <a href=\"/u\">c</a>„d“</p>\n",
        convert(
            &MarkdownConverter::new(environment),
            "(a)\"b\" and [c](/u)\"d\""
        )
    );
}

/// A converter with the CommonMark core and smart punctuation extensions and
/// the `smartpunct` options (JSON).
fn converter_with(smartpunct: &str) -> MarkdownConverter {
    let environment =
        Environment::new(&json_array(&format!(r#"{{"smartpunct": {smartpunct}}}"#))).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(SmartPunctExtension))
        .unwrap();
    MarkdownConverter::new(environment)
}

#[test]
fn testUnpairedDoubleQuotesUseCustomQuoteCharacters() {
    let converter = converter_with(
        r#"{"double_quote_opener": "«", "double_quote_closer": "»", "single_quote_opener": "‹", "single_quote_closer": "›"}"#,
    );

    assert_eq!(
        "<p>«It’s the first paragraph.</p>\n<p>«And ‹the› last.» <em>a</em>»</p>\n",
        convert(
            &converter,
            "\"It's the first paragraph.\n\n\"And 'the' last.\" *a*\""
        )
    );
}

#[test]
fn testStraightQuotesCanBeConfigured() {
    let converter = converter_with(
        r#"{"double_quote_opener": "„", "double_quote_closer": "\"", "single_quote_opener": "'", "single_quote_closer": "'"}"#,
    );

    assert_eq!(
        "<p>„It’s 'a' <em>b</em>&quot; „c</p>\n",
        convert(&converter, "\"It's 'a' *b*\" \"c")
    );
}
