//! Upstream: league/commonmark tests/functional/Extension/FrontMatterExtension/FrontMatterExtensionTest.php

#![expect(
    clippy::disallowed_types,
    reason = "the data parsers are shared like PHP objects, as the extension takes them"
)]

use std::rc::Rc;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::{Environment, EnvironmentRef};
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::front_matter::data::{
    FrontMatterDataParserInterface, LibYamlFrontMatterParser, SymfonyYamlFrontMatterParser,
};
use php2rs_league_commonmark::extension::front_matter::output::RenderedContentWithFrontMatter;
use php2rs_league_commonmark::extension::front_matter::{
    FrontMatterExtension, FrontMatterProviderInterface,
};
use php2rs_league_commonmark::parser::markdown_parser::MarkdownParser;
use php2rs_league_commonmark::renderer::DocumentRendererInterface;
use php2rs_league_commonmark::share;
use php2rs_league_commonmark::xml::XmlRenderer;

use crate::support::{assert_error, json};

/// `parserProvider()`: each data parser, and whether it can be tested.
fn parser_provider() -> Vec<(Rc<dyn FrontMatterDataParserInterface>, bool)> {
    vec![
        (Rc::new(SymfonyYamlFrontMatterParser), true),
        (
            Rc::new(LibYamlFrontMatterParser),
            LibYamlFrontMatterParser::capable().is_some(),
        ),
    ]
}

/// `getEnvironment($parser)`.
fn get_environment(parser: Rc<dyn FrontMatterDataParserInterface>) -> EnvironmentRef {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(FrontMatterExtension::new(Some(parser))))
        .unwrap();
    environment
}

/// Runs `test` with each parser that can be tested
/// (`skipIfParserNotAvailable()` skips the others).
fn with_each_parser(test: impl Fn(Rc<dyn FrontMatterDataParserInterface>)) {
    for (parser, should_test) in parser_provider() {
        if !should_test {
            // Cannot test with this parser due to missing prerequisites
            continue;
        }
        test(parser);
    }
}

fn expected_front_matter() -> Value {
    json(
        r#"{
            "layout": "post",
            "title": "Blogging Like a Hacker",
            "redirect_from": ["/blog/my-post", "/blog/2020-04/my-post"]
        }"#,
    )
}

#[test]
fn testWithSampleData() {
    with_each_parser(|parser| {
        let markdown = "---
layout: post
title: Blogging Like a Hacker
redirect_from:
  - /blog/my-post
  - /blog/2020-04/my-post
---

# Hello World!

This is my awesome blog post
";
        let expected_html = "<h1>Hello World!</h1>
<p>This is my awesome blog post</p>
";

        let converter = MarkdownConverter::new(get_environment(parser));
        let result = converter.convert(markdown).unwrap();

        let result = RenderedContentWithFrontMatter::try_from(result)
            .expect("a RenderedContentWithFrontMatter");

        assert_eq!(result.get_front_matter(), expected_front_matter());

        assert_eq!(result.get_content(), expected_html);
        assert_eq!(result.to_string(), expected_html);

        assert_eq!(result.get_document().start_line(), Some(1));
        assert_eq!(
            result.get_document().first_child().unwrap().start_line(),
            Some(9)
        );
    });
}

#[test]
fn testWithMultipleYamlDocuments() {
    with_each_parser(|parser| {
        let markdown = "---
layout: post
title: Blogging Like a Hacker
redirect_from:
  - /blog/my-post
  - /blog/2020-04/my-post
---

---
more_yaml: true
---

# Hello World!";
        let expected_html = "<hr />
<h2>more_yaml: true</h2>
<h1>Hello World!</h1>
";

        let converter = MarkdownConverter::new(get_environment(parser));
        let result = converter.convert(markdown).unwrap();

        let result = RenderedContentWithFrontMatter::try_from(result)
            .expect("a RenderedContentWithFrontMatter");

        assert_eq!(result.get_front_matter(), expected_front_matter());

        assert_eq!(result.get_content(), expected_html);
        assert_eq!(result.to_string(), expected_html);

        assert_eq!(result.get_document().start_line(), Some(1));
        assert_eq!(
            result.get_document().first_child().unwrap().start_line(),
            Some(9)
        );
    });
}

#[test]
fn testWithWindowsLineEndings() {
    with_each_parser(|parser| {
        let markdown = "---\r\nfoo: bar\r\n---\r\n\r\n# Test";

        let expected_html = "<h1>Test</h1>\n";
        let expected_front_matter = json(r#"{"foo": "bar"}"#);

        let converter = MarkdownConverter::new(get_environment(parser));
        let result = converter.convert(markdown).unwrap();

        let result = RenderedContentWithFrontMatter::try_from(result)
            .expect("a RenderedContentWithFrontMatter");

        assert_eq!(result.get_front_matter(), expected_front_matter);

        assert_eq!(result.get_content(), expected_html);
        assert_eq!(result.to_string(), expected_html);

        assert_eq!(result.get_document().start_line(), Some(1));
        assert_eq!(
            result.get_document().first_child().unwrap().start_line(),
            Some(5)
        );
    });
}

#[test]
fn testWithNoFrontMatter() {
    with_each_parser(|parser| {
        let markdown = "# Hello World!";
        let converter = MarkdownConverter::new(get_environment(parser));
        let result = converter.convert(markdown).unwrap();

        let result = RenderedContentWithFrontMatter::try_from(result)
            .expect_err("not a RenderedContentWithFrontMatter");

        let expected_html = "<h1>Hello World!</h1>\n";

        assert_eq!(result.get_content(), expected_html);
        assert_eq!(result.to_string(), expected_html);

        assert_eq!(result.get_document().start_line(), Some(1));
        assert_eq!(
            result.get_document().first_child().unwrap().start_line(),
            Some(1)
        );
    });
}

#[test]
fn testWithInvalidYaml() {
    with_each_parser(|parser| {
        let markdown = "---
  this: list
    is: not
 valid:::
---

# Oh no!
";
        let converter = MarkdownConverter::new(get_environment(parser));

        assert_error(
            converter.convert(markdown),
            "League\\CommonMark\\Extension\\FrontMatter\\Exception\\InvalidFrontMatterException",
            "",
        );
    });
}

#[test]
fn testRenderXml() {
    with_each_parser(|parser| {
        let markdown = "---
layout: post
title: Blogging Like a Hacker
redirect_from:
- /blog/my-post
- /blog/2020-04/my-post
---

# Hello World!

This is my awesome blog post";

        let expected_xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<document xmlns="http://commonmark.org/xml/1.0">
    <heading level="1">
        <text>Hello World!</text>
    </heading>
    <paragraph>
        <text>This is my awesome blog post</text>
    </paragraph>
</document>"#;

        let environment = get_environment(parser);
        let document = MarkdownParser::new(Rc::clone(&environment))
            .parse(markdown.as_bytes())
            .unwrap();
        let xml = XmlRenderer::new(environment)
            .render_document(&document)
            .unwrap()
            .get_content()
            .to_owned();

        assert_eq!(xml.trim_end(), expected_xml);
    });
}
