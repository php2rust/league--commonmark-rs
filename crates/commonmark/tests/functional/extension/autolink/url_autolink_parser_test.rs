//! Upstream: league/commonmark tests/functional/Extension/Autolink/UrlAutolinkParserTest.php

use commonmark::converter::MarkdownConverter;
use commonmark::environment::{Environment, EnvironmentRef};
use commonmark::extension::autolink::AutolinkExtension;
use commonmark::extension::common_mark::CommonMarkCoreExtension;
use commonmark::extension::strikethrough::StrikethroughExtension;
use commonmark::share;
use php_value::PhpArray;

use crate::support::{convert, json_array, trim};

/// `new Environment($config)` with the CommonMark core and autolink
/// extensions.
fn environment(config: &PhpArray) -> EnvironmentRef {
    let environment = Environment::new(config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(AutolinkExtension)).unwrap();
    environment
}

/// `dataProviderForAutolinkTests()`.
fn data_provider_for_autolink_tests() -> Vec<(String, String)> {
    let mut data: Vec<(String, String)> = [
        ("You can search on http://google.com for stuff.", "<p>You can search on <a href=\"http://google.com\">http://google.com</a> for stuff.</p>"),
        ("https://google.com", "<p><a href=\"https://google.com\">https://google.com</a></p>"),
        ("https://sub_domain.example.com", "<p><a href=\"https://sub_domain.example.com\">https://sub_domain.example.com</a></p>"),
        ("ftp://example.com", "<p><a href=\"ftp://example.com\">ftp://example.com</a></p>"),
        ("www.google.com", "<p><a href=\"http://www.google.com\">www.google.com</a></p>"),
        (" http://leadingwhitespace.example.com", "<p><a href=\"http://leadingwhitespace.example.com\">http://leadingwhitespace.example.com</a></p>"),
        ("http://trailingwhitespace.example.com ", "<p><a href=\"http://trailingwhitespace.example.com\">http://trailingwhitespace.example.com</a></p>"),
        ("- https://example.com/list-item", "<ul>\n<li><a href=\"https://example.com/list-item\">https://example.com/list-item</a></li>\n</ul>"),
        ("google.com is missing www and/or a protocol", "<p>google.com is missing www and/or a protocol</p>"),
        ("http:/google.com is missing a slash", "<p>http:/google.com is missing a slash</p>"),
        ("javascript:alert(0); doesn't match the supported protocols", "<p>javascript:alert(0); doesn't match the supported protocols</p>"),
        ("Maybe you're interested in https://www.google.com/search?q=php+commonmark!", "<p>Maybe you're interested in <a href=\"https://www.google.com/search?q=php+commonmark\">https://www.google.com/search?q=php+commonmark</a>!</p>"),
        ("Or perhaps you're looking for my personal website https://www.colinodell.com...?", "<p>Or perhaps you're looking for my personal website <a href=\"https://www.colinodell.com\">https://www.colinodell.com</a>...?</p>"),
        ("Check https://www.stackoverflow.com: they have all the answers", "<p>Check <a href=\"https://www.stackoverflow.com\">https://www.stackoverflow.com</a>: they have all the answers</p>"),
        ("- https://example.com/list-item-with-trailing-colon:", "<ul>\n<li><a href=\"https://example.com/list-item-with-trailing-colon\">https://example.com/list-item-with-trailing-colon</a>:</li>\n</ul>"),
        ("Visit www.commonmark.org.", "<p>Visit <a href=\"http://www.commonmark.org\">www.commonmark.org</a>.</p>"),
        ("Visit www.commonmark.org/a.b.", "<p>Visit <a href=\"http://www.commonmark.org/a.b\">www.commonmark.org/a.b</a>.</p>"),
        ("www.google.com/search?q=Markup+(business)", "<p><a href=\"http://www.google.com/search?q=Markup+(business)\">www.google.com/search?q=Markup+(business)</a></p>"),
        ("www.google.com/search?q=Markup+(business)))", "<p><a href=\"http://www.google.com/search?q=Markup+(business)\">www.google.com/search?q=Markup+(business)</a>))</p>"),
        ("(www.google.com/search?q=Markup+(business))", "<p>(<a href=\"http://www.google.com/search?q=Markup+(business)\">www.google.com/search?q=Markup+(business)</a>)</p>"),
        ("(www.google.com/search?q=Markup+(business)", "<p>(<a href=\"http://www.google.com/search?q=Markup+(business)\">www.google.com/search?q=Markup+(business)</a></p>"),
        ("www.google.com/search?q=(business))+ok", "<p><a href=\"http://www.google.com/search?q=(business))+ok\">www.google.com/search?q=(business))+ok</a></p>"),
        ("(https://www.example.com/test).", "<p>(<a href=\"https://www.example.com/test\">https://www.example.com/test</a>).</p>"),
        ("WWW text followed by a [link](https://example.com/foo-bar-test)", "<p>WWW text followed by a <a href=\"https://example.com/foo-bar-test\">link</a></p>"),
        ("www.google.com/search?q=commonmark&hl=en", "<p><a href=\"http://www.google.com/search?q=commonmark&amp;hl=en\">www.google.com/search?q=commonmark&amp;hl=en</a></p>"),
        ("www.google.com/search?q=commonmark&hl;", "<p><a href=\"http://www.google.com/search?q=commonmark\">www.google.com/search?q=commonmark</a>&amp;hl;</p>"),
        ("www.commonmark.org/he<lp", "<p><a href=\"http://www.commonmark.org/he\">www.commonmark.org/he</a>&lt;lp</p>"),
        ("https://eventum.example.net/history.php?iss_id=107092\nhttps://gitlab.example.net/group/project/merge_requests/39#note_150630", "<p><a href=\"https://eventum.example.net/history.php?iss_id=107092\">https://eventum.example.net/history.php?iss_id=107092</a>\n<a href=\"https://gitlab.example.net/group/project/merge_requests/39#note_150630\">https://gitlab.example.net/group/project/merge_requests/39#note_150630</a></p>"),
        ("<https://www.google.com>", "<p><a href=\"https://www.google.com\">https://www.google.com</a></p>"),
        ("[www.google.com](https://www.google.com)", "<p><a href=\"https://www.google.com\">www.google.com</a></p>"),
        ("[search on **www.google.com**](https://www.google.com)", "<p><a href=\"https://www.google.com\">search on <strong>www.google.com</strong></a></p>"),
        ("http://wiki/Puncutation_in_links:_why_its_bad_(and_should_be_avoided)", "<p><a href=\"http://wiki/Puncutation_in_links:_why_its_bad_(and_should_be_avoided)\">http://wiki/Puncutation_in_links:_why_its_bad_(and_should_be_avoided)</a></p>"),
        ("test text www. test https://commonmark.thephpleague.com/2.7/extensions/autolinks/ more text", "<p>test text www. test <a href=\"https://commonmark.thephpleague.com/2.7/extensions/autolinks/\">https://commonmark.thephpleague.com/2.7/extensions/autolinks/</a> more text</p>"),
        ("www. example.com", "<p>www. example.com</p>"),
        ("www.  https://example.com", "<p>www.  <a href=\"https://example.com\">https://example.com</a></p>"),
        ("é www.  https://example.com/中", "<p>é www.  <a href=\"https://example.com/中\">https://example.com/中</a></p>"),
        ("http://example.com/a&amp;", "<p><a href=\"http://example.com/a\">http://example.com/a</a>&amp;</p>"),
        ("http://example.com/a&amp;b", "<p><a href=\"http://example.com/a&amp;amp;b\">http://example.com/a&amp;amp;b</a></p>"),
    ]
    .into_iter()
    .map(|(input, expected): (&str, &str)| (input.to_owned(), expected.to_owned()))
    .collect();

    // A long userinfo-like run must not stop later URLs on the line from being linked
    let host = "a".repeat(20000);

    data.push((
        format!("http://{host} http://c.d www.e.f"),
        format!(
            "<p><a href=\"http://{host}\">http://{host}</a> <a href=\"http://c.d\">http://c.d</a> <a href=\"http://www.e.f\">www.e.f</a></p>"
        ),
    ));

    // Trailing punctuation must still be stripped from long URLs full of punctuation
    let path = format!("a{}b", ".".repeat(2000));

    data.push((
        format!("https://example.com/{path}."),
        format!("<p><a href=\"https://example.com/{path}\">https://example.com/{path}</a>.</p>"),
    ));
    data
}

#[test]
fn testUrlAutolinks() {
    for (input, expected) in data_provider_for_autolink_tests() {
        let converter = MarkdownConverter::new(environment(&PhpArray::new()));

        assert_eq!(trim(&convert(&converter, &input)), expected, "{input}");
    }
}

#[test]
fn testUrlAutolinksWithStrikethrough() {
    let markdown = "~~Prefix i link: https://aws.amazon.com/emr/features/hadoop/~~";

    let environment = Environment::new(&PhpArray::new()).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(AutolinkExtension)).unwrap();
    environment
        .add_extension(share(StrikethroughExtension))
        .unwrap();

    let converter = MarkdownConverter::new(environment);
    let html = convert(&converter, markdown);

    assert_eq!(
        html,
        "<p><del>Prefix i link: <a href=\"https://aws.amazon.com/emr/features/hadoop/\">https://aws.amazon.com/emr/features/hadoop/</a></del></p>\n"
    );
}

#[test]
fn testDisallowedProtocols() {
    let converter = MarkdownConverter::new(environment(&json_array(
        r#"{"autolink": {"allowed_protocols": ["https"]}}"#,
    )));
    let html = convert(&converter, "http://insecure.example.com");

    assert_eq!(html, "<p>http://insecure.example.com</p>\n");
}

#[test]
fn testUrlAutolinksWithConfigurableSchemes() {
    // dataProviderForSchemes()
    for scheme in ["http", "https", "ftp"] {
        let markdown = "www.example.com";

        let converter = MarkdownConverter::new(environment(&json_array(&format!(
            r#"{{"autolink": {{"default_protocol": "{scheme}"}}}}"#
        ))));
        let html = convert(&converter, markdown);

        assert_eq!(
            html,
            format!("<p><a href=\"{scheme}://www.example.com\">www.example.com</a></p>\n")
        );
    }
}
