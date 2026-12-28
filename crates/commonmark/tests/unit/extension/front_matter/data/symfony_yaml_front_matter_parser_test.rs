//! Upstream: league/commonmark tests/unit/Extension/FrontMatter/Data/SymfonyYamlFrontMatterParserTest.php

use php2rs_league_commonmark::extension::front_matter::data::{
    FrontMatterDataParserInterface, SymfonyYamlFrontMatterParser,
};

use crate::support::{assert_error, json};

#[test]
fn testParseWithValidYaml() {
    // provideValidYamlExamples()
    let cases = [
        ("Hello, World!", r#""Hello, World!""#),
        ("- 1\n- 2\n- 3", "[1, 2, 3]"),
        ("foo: bar\nbaz: 42", r#"{"foo": "bar", "baz": 42}"#),
    ];

    for (input, expected) in cases {
        let data_parser = SymfonyYamlFrontMatterParser;

        assert_eq!(data_parser.parse(input).unwrap(), json(expected), "{input}");
    }
}

#[test]
fn testParseWithInvalidYaml() {
    // provideInvalidYamlExamples(): symfony/yaml 4.1 and later do not
    // unserialize objects, so the `!php/object` example is invalid too
    let cases = [
        "this:\n    is:invalid\n        yaml: data",
        "foo: !php/object:O:30:\"Symfony\\Tests\\Component\\Yaml\\B\":1:{s:1:\"b\";s:3:\"foo\";}",
    ];

    for input in cases {
        let data_parser = SymfonyYamlFrontMatterParser;

        assert_error(
            data_parser.parse(input),
            "League\\CommonMark\\Extension\\FrontMatter\\Exception\\InvalidFrontMatterException",
            "",
        );
    }
}
