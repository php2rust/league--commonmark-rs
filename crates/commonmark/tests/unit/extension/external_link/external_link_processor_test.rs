//! Upstream: league/commonmark tests/unit/Extension/ExternalLink/ExternalLinkProcessorTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::event::DocumentParsedEvent;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::common_mark::node::inline::Link;
use php2rs_league_commonmark::extension::external_link::{
    ExternalLinkExtension, ExternalLinkProcessor,
};
use php2rs_league_commonmark::node::block::Document;
use php2rs_league_commonmark::share;

use crate::support::{convert, json, json_array};

const INPUT: &str =
    "My favorite sites are <https://www.colinodell.com> and <https://commonmark.thephpleague.com>";

#[test]
fn testDefaultConfiguration() {
    let expected = "<p>My favorite sites are <a rel=\"noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>";

    assert_eq!(parse(INPUT, "[]"), expected);
}

#[test]
fn testCustomConfiguration() {
    let expected = "<p>My favorite sites are <a rel=\"noopener noreferrer\" target=\"_blank\" class=\"external-link\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>";

    let config = r#"{
        "external_link": {
            "internal_hosts": ["commonmark.thephpleague.com"],
            "open_in_new_window": true,
            "html_class": "external-link"
        }
    }"#;

    assert_eq!(parse(INPUT, config), expected);
}

#[test]
fn testWithBadUrls() {
    let input =
        "Report [xss](javascript:alert(0);) vulnerabilities by emailing <colinodell@gmail.com>";

    let expected = "<p>Report <a href=\"javascript:alert(0);\">xss</a> vulnerabilities by emailing <a href=\"mailto:colinodell@gmail.com\">colinodell@gmail.com</a></p>";

    assert_eq!(parse(input, "[]"), expected);
}

#[test]
fn testUrlsWithoutTwoSlashesInMarkdown() {
    let input = "[a](https:///evil.example) [b](http:evil.example) [c](///evil.example) [d](https:///mysite.com)";

    let expected = "<p><a rel=\"noopener noreferrer\" href=\"https:///evil.example\">a</a> <a rel=\"noopener noreferrer\" href=\"http:evil.example\">b</a> <a rel=\"noopener noreferrer\" href=\"///evil.example\">c</a> <a href=\"https:///mysite.com\">d</a></p>";

    assert_eq!(
        parse(
            input,
            r#"{"external_link": {"internal_hosts": "mysite.com"}}"#
        ),
        expected
    );
}

#[test]
fn testInternalHostsMatchIpv6Hosts() {
    let input = "[a](http://[::1]/x) [b](http://[2001:db8::1]/x) [c](http://[::2]/x)";

    let expected = "<p><a href=\"http://[::1]/x\">a</a> <a href=\"http://[2001:db8::1]/x\">b</a> <a rel=\"noopener noreferrer\" href=\"http://[::2]/x\">c</a></p>";

    assert_eq!(
        parse(
            input,
            r#"{"external_link": {"internal_hosts": ["[::1]", "[2001:db8::1]"]}}"#
        ),
        expected
    );
}

#[test]
fn testInternalHostsMatchNonAsciiHostsAsWritten() {
    let input = "[a](https://münchen.example) <https://MÜNCHEN.example> [c](https://www.köln.example) [d](https://munchen.example)";

    let expected = "<p><a href=\"https://m%C3%BCnchen.example\">a</a> <a href=\"https://M%C3%9CNCHEN.example\">https://MÜNCHEN.example</a> <a href=\"https://www.k%C3%B6ln.example\">c</a> <a rel=\"noopener noreferrer\" href=\"https://munchen.example\">d</a></p>";

    assert_eq!(
        parse(
            input,
            r#"{"external_link": {"internal_hosts": ["münchen.example", "www.köln.example"]}}"#
        ),
        expected
    );
}

#[test]
fn testInternalHostsIgnoreLetterCase() {
    let input = "[a](https://Example.com) [b](https://WWW.EXAMPLE.ORG) [c](https://Other.example)";

    let expected = "<p><a href=\"https://Example.com\">a</a> <a href=\"https://WWW.EXAMPLE.ORG\">b</a> <a rel=\"noopener noreferrer\" href=\"https://Other.example\">c</a></p>";

    assert_eq!(
        parse(
            input,
            r#"{"external_link": {"internal_hosts": ["example.com", "/(^|\\.)example\\.org$/"]}}"#
        ),
        expected
    );
}

#[test]
fn testInternalHostsRegexMatchesNonAsciiHost() {
    assert_eq!(
        parse(
            "[a](https://münchen.example)",
            r#"{"external_link": {"internal_hosts": "/(^|\\.)m%C3%BCnchen\\.example$/"}}"#
        ),
        "<p><a href=\"https://m%C3%BCnchen.example\">a</a></p>"
    );
}

/// `dataProviderForTestDetectsHostLikeABrowser()`.
const DATA_PROVIDER_FOR_TEST_DETECTS_HOST_LIKE_A_BROWSER: &[(&str, Option<bool>)] = &[
    ("https://evil.example", Some(true)),
    ("https://mysite.com/page", Some(false)),
    // Host names are case-insensitive
    ("https://MySite.com/page", Some(false)),
    ("HTTPS://MYSITE.COM", Some(false)),
    ("https://Evil.example", Some(true)),
    ("//evil.example", Some(true)),
    ("https:evil.example", Some(true)),
    ("https:/evil.example", Some(true)),
    ("https:///evil.example", Some(true)),
    ("HTTPS:evil.example", Some(true)),
    ("http:evil.example", Some(true)),
    ("wss:evil.example", Some(true)),
    ("https:///mysite.com", Some(false)),
    ("///evil.example", Some(true)),
    ("https:\\\\evil.example", Some(true)),
    ("/\\evil.example", Some(true)),
    ("https://evil.example\\@mysite.com", Some(true)),
    ("https://mysite.com@evil.example", Some(true)),
    ("https://evil.example#@mysite.com", Some(true)),
    ("https://evil.example?@mysite.com", Some(true)),
    ("https://user:pass@mysite.com:8080/page", Some(false)),
    ("https://[::1]:8080/", Some(true)),
    (" https://evil.example\n", Some(true)),
    ("https:/\t/evil.example", Some(true)),
    ("foo://evil.example", Some(true)),
    ("mailto:someone@evil.example", None),
    ("javascript:alert(1)", None),
    ("/evil.example", None),
    ("evil.example", None),
    ("?q=evil.example", None),
    ("#evil.example", None),
    ("https://", None),
    ("https://mysite.com./page", Some(false)),
    ("https://evil.example./page", Some(true)),
    ("https://evil.example:000443/", Some(true)),
    ("https://evil.example:000443", Some(true)),
    ("//evil.example:000443?q", Some(true)),
    ("https://[::1]:000443/", Some(true)),
    ("https://mysite.com:000443/", Some(false)),
    ("https://mysite.com:000443@evil.example/", Some(true)),
    ("https://evil.example:000443#@mysite.com", Some(true)),
    ("https://evil.example/foo:70000/bar", Some(true)),
    ("//evil.example/foo:70000", Some(true)),
    ("https://mysite.com/foo:70000", Some(false)),
    ("tel:112", None),
    ("TEL:112", None),
    ("sms:12345", None),
    ("tel:+15551234567", None),
    ("foo://evil.example:80/", Some(true)),
    ("foo://mysite.com:80/", Some(false)),
    ("evil.example:8080", None),
    ("mysite.com:8080/page", None),
    ("localhost:8080", None),
];

#[test]
fn testDetectsHostLikeABrowser() {
    for (url, expected_external) in DATA_PROVIDER_FOR_TEST_DETECTS_HOST_LIKE_A_BROWSER {
        let environment = Environment::new(&json_array(
            r#"{"external_link": {"internal_hosts": "mysite.com"}}"#,
        ))
        .unwrap();
        environment
            .add_extension(share(ExternalLinkExtension))
            .unwrap();

        let link = Link::node(*url, None, None).unwrap();
        let document = Document::node(None);
        document.append_child(&link).unwrap();

        environment
            .dispatch(&mut DocumentParsedEvent::new(document))
            .unwrap();

        let external = if link.data().has("external").unwrap() {
            match link.data().get("external").unwrap() {
                Value::Bool(external) => Some(external),
                other => panic!("external is {other:?}"),
            }
        } else {
            None
        };
        assert_eq!(external, *expected_external, "{url:?}");
    }
}

/// `parse($markdown, $config)`.
fn parse(markdown: &str, config: &str) -> String {
    let e = Environment::new(&json_array(config)).unwrap();
    e.add_extension(share(CommonMarkCoreExtension)).unwrap();
    e.add_extension(share(ExternalLinkExtension)).unwrap();

    let c = MarkdownConverter::new(e);

    convert(&c, markdown).trim_end().to_owned()
}

#[test]
fn testHostMatches() {
    // dataProviderForTestHostMatches()
    let cases = [
        // String-to-string comparison must match exactly
        ("colinodell.com", r#""commonmark.thephpleague.com""#, false),
        ("colinodell.com", r#""colinodell.com""#, true),
        // Host names are case-insensitive
        ("colinodell.com", r#""ColinODell.com""#, true),
        ("ColinODell.com", r#""colinodell.com""#, true),
        (
            "WWW.ColinODell.com",
            r#""/(^|\\.)colinodell\\.com$/""#,
            true,
        ),
        (
            "www.colinodell.com",
            r#""/(^|\\.)ColinODell\\.com$/""#,
            true,
        ),
        (
            "www.colinodell.com",
            r#""/(^|\\.)ColinODell\\.com$/i""#,
            true,
        ),
        (
            "m%C3%BCnchen.example",
            r#""/(^|\\.)m%C3%BCnchen\\.example$/""#,
            true,
        ),
        ("colinodell.com.", r##""colinodell.com""##, true),
        ("colinodell.com", r##""colinodell.com.""##, true),
        (
            "www.colinodell.com.",
            r##""/(^|\\.)colinodell\\.com$/""##,
            true,
        ),
        ("colinodell.com%2E", r##""colinodell.com""##, true),
        ("m%C3%BCnchen.example.", r##""münchen.example""##, true),
        (
            "colinodell.com.evil.example.",
            r##""colinodell.com""##,
            false,
        ),
        ("m%C3%BCnchen.example", r##""münchen.example""##, true),
        ("M%C3%9CNCHEN.example", r##""münchen.example""##, true),
        ("münchen.example", r##""m%C3%BCnchen.example""##, true),
        ("m%C3%BCnchen.example", r##""m%C3%BCnchen.example""##, true),
        ("m%C3%BCnchen.example", r##""munchen.example""##, false),
        ("www.m%C3%BCnchen.example", r##""münchen.example""##, false),
        (
            "%C3%A9mysite.com",
            r##""/(?<![\\w-])mysite\\.com$/""##,
            false,
        ),
        (
            "%C3%A9mysite.com",
            r##""/(^|[^a-z0-9-])mysite\\.com$/""##,
            false,
        ),
        // Subdomains won't match unless using regex
        ("www.colinodell.com", r#""colinodell.com""#, false),
        ("www.colinodell.com", r#""/colinodell\\.com/""#, true),
        // Multiple strings can be checked
        (
            "www.colinodell.com",
            r#"["www.colinodell.com", "commonmark.thephpleague.com"]"#,
            true,
        ),
        ("www.colinodell.com", r#"["google.com", "aol.com"]"#, false),
        // You can even mix-and-match multiple strings with multiple regexes
        (
            "www.colinodell.com",
            r#"["/colinodell\\.com/", "aol.com"]"#,
            true,
        ),
    ];
    for (host, compare_to, expected) in cases {
        assert_eq!(
            ExternalLinkProcessor::host_matches(host, &json(compare_to)),
            expected,
            "{host} {compare_to}"
        );
    }
}

/// `dataProviderForTestRelOptions()`.
const DATA_PROVIDER_FOR_TEST_REL_OPTIONS: &[(&str, &str, &str, &str)] = &[
    (
        "",
        "",
        "",
        "<p>My favorite sites are <a href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "",
        "all",
        "<p>My favorite sites are <a rel=\"noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "",
        "external",
        "<p>My favorite sites are <a rel=\"noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "",
        "internal",
        "<p>My favorite sites are <a href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "all",
        "",
        "<p>My favorite sites are <a rel=\"noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "all",
        "all",
        "<p>My favorite sites are <a rel=\"noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "all",
        "external",
        "<p>My favorite sites are <a rel=\"noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "all",
        "internal",
        "<p>My favorite sites are <a rel=\"noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "external",
        "",
        "<p>My favorite sites are <a rel=\"noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "external",
        "all",
        "<p>My favorite sites are <a rel=\"noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "external",
        "external",
        "<p>My favorite sites are <a rel=\"noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "external",
        "internal",
        "<p>My favorite sites are <a rel=\"noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "internal",
        "",
        "<p>My favorite sites are <a href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "internal",
        "all",
        "<p>My favorite sites are <a rel=\"noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "internal",
        "external",
        "<p>My favorite sites are <a rel=\"noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "",
        "internal",
        "internal",
        "<p>My favorite sites are <a href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "",
        "",
        "<p>My favorite sites are <a rel=\"nofollow\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "",
        "all",
        "<p>My favorite sites are <a rel=\"nofollow noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "",
        "external",
        "<p>My favorite sites are <a rel=\"nofollow noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "",
        "internal",
        "<p>My favorite sites are <a rel=\"nofollow\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "all",
        "",
        "<p>My favorite sites are <a rel=\"nofollow noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "all",
        "all",
        "<p>My favorite sites are <a rel=\"nofollow noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "all",
        "external",
        "<p>My favorite sites are <a rel=\"nofollow noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "all",
        "internal",
        "<p>My favorite sites are <a rel=\"nofollow noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "external",
        "",
        "<p>My favorite sites are <a rel=\"nofollow noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "external",
        "all",
        "<p>My favorite sites are <a rel=\"nofollow noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "external",
        "external",
        "<p>My favorite sites are <a rel=\"nofollow noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "external",
        "internal",
        "<p>My favorite sites are <a rel=\"nofollow noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "internal",
        "",
        "<p>My favorite sites are <a rel=\"nofollow\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "internal",
        "all",
        "<p>My favorite sites are <a rel=\"nofollow noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "internal",
        "external",
        "<p>My favorite sites are <a rel=\"nofollow noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "all",
        "internal",
        "internal",
        "<p>My favorite sites are <a rel=\"nofollow\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "",
        "",
        "<p>My favorite sites are <a rel=\"nofollow\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "",
        "all",
        "<p>My favorite sites are <a rel=\"nofollow noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "",
        "external",
        "<p>My favorite sites are <a rel=\"nofollow noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "",
        "internal",
        "<p>My favorite sites are <a rel=\"nofollow\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "all",
        "",
        "<p>My favorite sites are <a rel=\"nofollow noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "all",
        "all",
        "<p>My favorite sites are <a rel=\"nofollow noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "all",
        "external",
        "<p>My favorite sites are <a rel=\"nofollow noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "all",
        "internal",
        "<p>My favorite sites are <a rel=\"nofollow noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "external",
        "",
        "<p>My favorite sites are <a rel=\"nofollow noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "external",
        "all",
        "<p>My favorite sites are <a rel=\"nofollow noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "external",
        "external",
        "<p>My favorite sites are <a rel=\"nofollow noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "external",
        "internal",
        "<p>My favorite sites are <a rel=\"nofollow noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "internal",
        "",
        "<p>My favorite sites are <a rel=\"nofollow\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "internal",
        "all",
        "<p>My favorite sites are <a rel=\"nofollow noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "internal",
        "external",
        "<p>My favorite sites are <a rel=\"nofollow noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "external",
        "internal",
        "internal",
        "<p>My favorite sites are <a rel=\"nofollow\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "",
        "",
        "<p>My favorite sites are <a href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "",
        "all",
        "<p>My favorite sites are <a rel=\"noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "",
        "external",
        "<p>My favorite sites are <a rel=\"noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "",
        "internal",
        "<p>My favorite sites are <a href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "all",
        "",
        "<p>My favorite sites are <a rel=\"noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "all",
        "all",
        "<p>My favorite sites are <a rel=\"noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "all",
        "external",
        "<p>My favorite sites are <a rel=\"noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "all",
        "internal",
        "<p>My favorite sites are <a rel=\"noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "external",
        "",
        "<p>My favorite sites are <a rel=\"noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "external",
        "all",
        "<p>My favorite sites are <a rel=\"noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "external",
        "external",
        "<p>My favorite sites are <a rel=\"noopener noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "external",
        "internal",
        "<p>My favorite sites are <a rel=\"noopener\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "internal",
        "",
        "<p>My favorite sites are <a href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "internal",
        "all",
        "<p>My favorite sites are <a rel=\"noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "internal",
        "external",
        "<p>My favorite sites are <a rel=\"noreferrer\" href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
    (
        "internal",
        "internal",
        "internal",
        "<p>My favorite sites are <a href=\"https://www.colinodell.com\">https://www.colinodell.com</a> and <a rel=\"nofollow noopener noreferrer\" href=\"https://commonmark.thephpleague.com\">https://commonmark.thephpleague.com</a></p>",
    ),
];

#[test]
fn testRelOptions() {
    for (nofollow, noopener, noreferrer, expected_output) in DATA_PROVIDER_FOR_TEST_REL_OPTIONS {
        let mut external_link = PhpArray::new();
        external_link.insert("nofollow", Value::from(*nofollow));
        external_link.insert("noopener", Value::from(*noopener));
        external_link.insert("noreferrer", Value::from(*noreferrer));
        external_link.insert("internal_hosts", Value::from("commonmark.thephpleague.com"));
        let mut config = PhpArray::new();
        config.insert("external_link", Value::Array(external_link));

        let e = Environment::new(&config).unwrap();
        e.add_extension(share(CommonMarkCoreExtension)).unwrap();
        e.add_extension(share(ExternalLinkExtension)).unwrap();
        let c = MarkdownConverter::new(e);

        assert_eq!(
            convert(&c, INPUT).trim_end(),
            *expected_output,
            "{nofollow} {noopener} {noreferrer}"
        );
    }
}
