//! Upstream: league/commonmark tests/unit/Parser/MarkdownParserTest.php

use commonmark::environment::Environment;
use commonmark::extension::common_mark::CommonMarkCoreExtension;
use commonmark::parser::markdown_parser::MarkdownParser;
use commonmark::share;
use php_value::PhpArray;

use crate::support::assert_error;

#[test]
fn testParsingWithInvalidUTF8() {
    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    let mut doc_parser = MarkdownParser::new(environment);

    assert_error(
        doc_parser.parse(b"\x09\xca\xca"),
        "League\\CommonMark\\Exception\\UnexpectedEncodingException",
        "",
    );
}
