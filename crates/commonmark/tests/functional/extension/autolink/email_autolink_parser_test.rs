//! Upstream: league/commonmark tests/functional/Extension/Autolink/EmailAutolinkParserTest.php

use commonmark::converter::MarkdownConverter;
use commonmark::environment::Environment;
use commonmark::extension::autolink::AutolinkExtension;
use commonmark::extension::common_mark::CommonMarkCoreExtension;
use commonmark::share;
use php_value::PhpArray;

use crate::support::{convert, trim};

/// `dataProviderForEmailAutolinks()`.
fn data_provider_for_email_autolinks() -> Vec<(String, String)> {
    let mut data: Vec<(String, String)> = [
        ("You can try emailing foo@example.com but that inbox doesn't actually exist.", "<p>You can try emailing <a href=\"mailto:foo@example.com\">foo@example.com</a> but that inbox doesn't actually exist.</p>"),
        ("> This processor can even handle email addresses like foo@example.com inside of blockquotes!", "<blockquote>\n<p>This processor can even handle email addresses like <a href=\"mailto:foo@example.com\">foo@example.com</a> inside of blockquotes!</p>\n</blockquote>"),
        ("@invalid", "<p>@invalid</p>"),
        ("foo@bar.baz", "<p><a href=\"mailto:foo@bar.baz\">foo@bar.baz</a></p>"),
        ("hello@mail+xyz.example isn't valid, but hello+xyz@mail.example is.", "<p>hello@mail+xyz.example isn't valid, but <a href=\"mailto:hello+xyz@mail.example\">hello+xyz@mail.example</a> is.</p>"),
        ("a.b-c_d@a.b", "<p><a href=\"mailto:a.b-c_d@a.b\">a.b-c_d@a.b</a></p>"),
        ("a.b-c_d@a.b.", "<p><a href=\"mailto:a.b-c_d@a.b\">a.b-c_d@a.b</a>.</p>"),
        ("a.b-c_d@a.b-", "<p>a.b-c_d@a.b-</p>"),
        ("a.b-c_d@a.b_", "<p>a.b-c_d@a.b_</p>"),
        ("\u{212a}\u{212a}@a.b cde fgh", "<p>\u{212a}\u{212a}@a.b cde fgh</p>"),
        ("a@b.c+d@e.f", "<p><a href=\"mailto:a@b.c\">a@b.c</a><a href=\"mailto:+d@e.f\">+d@e.f</a></p>"),
        ("<foo@example.com>", "<p><a href=\"mailto:foo@example.com\">foo@example.com</a></p>"),
        ("[me@mydomain.com](mailto:me@mydomain.com)", "<p><a href=\"mailto:me@mydomain.com\">me@mydomain.com</a></p>"),
        ("[email **me@mydomain.com**](mailto:me@mydomain.com)", "<p><a href=\"mailto:me@mydomain.com\">email <strong>me@mydomain.com</strong></a></p>"),
    ]
    .into_iter()
    .map(|(input, expected): (&str, &str)| (input.to_owned(), expected.to_owned()))
    .collect();
    let repeated = "a.".repeat(5000);
    data.insert(
        11,
        (
            format!("{repeated} no at sign"),
            format!("<p>{repeated} no at sign</p>"),
        ),
    );
    data
}

#[test]
fn testEmailAutolinks() {
    for (input, expected) in data_provider_for_email_autolinks() {
        let environment = Environment::new(&PhpArray::new()).unwrap();
        environment
            .add_extension(share(CommonMarkCoreExtension))
            .unwrap();
        environment.add_extension(share(AutolinkExtension)).unwrap();

        let converter = MarkdownConverter::new(environment);

        assert_eq!(trim(&convert(&converter, &input)), expected, "{input}");
    }
}
