//! Upstream: league/commonmark tests/functional/Extension/Autolink/EmailAutolinkParserTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::autolink::AutolinkExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::share;

use crate::support::{convert, trim};

/// The short rows of `dataProviderForEmailAutolinks()`.
const SHORT_ROWS: &[(&str, &str)] = &[
    (
        "You can try emailing foo@example.com but that inbox doesn't actually exist.",
        "<p>You can try emailing <a href=\"mailto:foo@example.com\">foo@example.com</a> but that inbox doesn't actually exist.</p>",
    ),
    (
        "> This processor can even handle email addresses like foo@example.com inside of blockquotes!",
        "<blockquote>\n<p>This processor can even handle email addresses like <a href=\"mailto:foo@example.com\">foo@example.com</a> inside of blockquotes!</p>\n</blockquote>",
    ),
    ("@invalid", "<p>@invalid</p>"),
    (
        "foo@bar.baz",
        "<p><a href=\"mailto:foo@bar.baz\">foo@bar.baz</a></p>",
    ),
    (
        "hello@mail+xyz.example isn't valid, but hello+xyz@mail.example is.",
        "<p>hello@mail+xyz.example isn't valid, but <a href=\"mailto:hello+xyz@mail.example\">hello+xyz@mail.example</a> is.</p>",
    ),
    (
        "a.b-c_d@a.b",
        "<p><a href=\"mailto:a.b-c_d@a.b\">a.b-c_d@a.b</a></p>",
    ),
    (
        "a.b-c_d@a.b.",
        "<p><a href=\"mailto:a.b-c_d@a.b\">a.b-c_d@a.b</a>.</p>",
    ),
    ("a.b-c_d@a.b-", "<p>a.b-c_d@a.b-</p>"),
    ("a.b-c_d@a.b_", "<p>a.b-c_d@a.b_</p>"),
    (
        "\u{212a}\u{212a}@a.b cde fgh",
        "<p>\u{212a}\u{212a}@a.b cde fgh</p>",
    ),
    (
        "a@b.c+d@e.f",
        "<p><a href=\"mailto:a@b.c\">a@b.c</a><a href=\"mailto:+d@e.f\">+d@e.f</a></p>",
    ),
    (
        "Upgrade to react@18.3 first.",
        "<p>Upgrade to react@18.3 first.</p>",
    ),
    ("Prettier@3.9.0", "<p>Prettier@3.9.0</p>"),
    (
        "- @astrojs/vite-plugin-astro@0.1.6",
        "<ul>\n<li>@astrojs/vite-plugin-astro@0.1.6</li>\n</ul>",
    ),
    ("foo@bar.a1", "<p>foo@bar.a1</p>"),
    ("user@host.lab2", "<p>user@host.lab2</p>"),
    ("user@host.lab2.", "<p>user@host.lab2.</p>"),
    ("react@18.3.", "<p>react@18.3.</p>"),
    ("foo@bar.com-.", "<p>foo@bar.com-.</p>"),
    ("foo@bar.com_.", "<p>foo@bar.com_.</p>"),
    (
        "foo@example.com...",
        "<p><a href=\"mailto:foo@example.com\">foo@example.com</a>...</p>",
    ),
    ("foo@bar..", "<p>foo@bar..</p>"),
    ("first.last@bar..", "<p>first.last@bar..</p>"),
    (
        "user@example.xn--11b4c3d",
        "<p><a href=\"mailto:user@example.xn--11b4c3d\">user@example.xn--11b4c3d</a></p>",
    ),
    (
        "user@example.xn--p1ai",
        "<p><a href=\"mailto:user@example.xn--p1ai\">user@example.xn--p1ai</a></p>",
    ),
    (
        "a@b.1+d@e.f",
        "<p>a@b.1<a href=\"mailto:+d@e.f\">+d@e.f</a></p>",
    ),
    (
        "foo@example.COM",
        "<p><a href=\"mailto:foo@example.COM\">foo@example.COM</a></p>",
    ),
    (
        "foo@1.2.com",
        "<p><a href=\"mailto:foo@1.2.com\">foo@1.2.com</a></p>",
    ),
    ("a@b..c", "<p>a@b..c</p>"),
    ("a@b.-x", "<p>a@b.-x</p>"),
    ("a@b.c..d", "<p><a href=\"mailto:a@b.c\">a@b.c</a>..d</p>"),
    ("x@y.z...q", "<p><a href=\"mailto:x@y.z\">x@y.z</a>...q</p>"),
    ("a@.b.c", "<p><a href=\"mailto:a@.b.c\">a@.b.c</a></p>"),
    (
        "foo@example.com...bar@baz.com",
        "<p><a href=\"mailto:foo@example.com\">foo@example.com</a><a href=\"mailto:...bar@baz.com\">...bar@baz.com</a></p>",
    ),
    (
        "a@b.c..+d@e.f",
        "<p><a href=\"mailto:a@b.c\">a@b.c</a><a href=\"mailto:..+d@e.f\">..+d@e.f</a></p>",
    ),
    (
        "x.y.z@a.b.c.d.e",
        "<p><a href=\"mailto:x.y.z@a.b.c.d.e\">x.y.z@a.b.c.d.e</a></p>",
    ),
    ("a@b.c.1", "<p>a@b.c.1</p>"),
    (
        "a@b.c.d..+e@f.g",
        "<p><a href=\"mailto:a@b.c.d\">a@b.c.d</a><a href=\"mailto:..+e@f.g\">..+e@f.g</a></p>",
    ),
    (
        "a@b.c.d...q@r.s",
        "<p><a href=\"mailto:a@b.c.d\">a@b.c.d</a><a href=\"mailto:...q@r.s\">...q@r.s</a></p>",
    ),
    (".a@b.c", "<p><a href=\"mailto:.a@b.c\">.a@b.c</a></p>"),
    (
        ".a.b@c.d",
        "<p><a href=\"mailto:.a.b@c.d\">.a.b@c.d</a></p>",
    ),
    (
        "a@b..+d@e.f",
        "<p>a@b<a href=\"mailto:..+d@e.f\">..+d@e.f</a></p>",
    ),
    (
        "user@localhost+tag@example.com",
        "<p>user@localhost<a href=\"mailto:+tag@example.com\">+tag@example.com</a></p>",
    ),
    (
        "a@b+d@e.f",
        "<p>a@b<a href=\"mailto:+d@e.f\">+d@e.f</a></p>",
    ),
    (
        "a@b.+d@e.f",
        "<p>a@b<a href=\"mailto:.+d@e.f\">.+d@e.f</a></p>",
    ),
    (
        "x a@b-c+d@e.f",
        "<p>x a@b-c<a href=\"mailto:+d@e.f\">+d@e.f</a></p>",
    ),
    (
        "a@b_+d@e.f",
        "<p>a@b_<a href=\"mailto:+d@e.f\">+d@e.f</a></p>",
    ),
    ("a@b.@c.d", "<p>a@b<a href=\"mailto:.@c.d\">.@c.d</a></p>"),
    ("a@+d@e.f", "<p>a@<a href=\"mailto:+d@e.f\">+d@e.f</a></p>"),
    (
        "é a@b+d@e.f",
        "<p>é a@b<a href=\"mailto:+d@e.f\">+d@e.f</a></p>",
    ),
    (
        "a@b+c@d+e@f.g",
        "<p>a@b+c@d<a href=\"mailto:+e@f.g\">+e@f.g</a></p>",
    ),
    ("a@b@c.d", "<p>a@<a href=\"mailto:b@c.d\">b@c.d</a></p>"),
    ("a@b-@c.d", "<p>a@<a href=\"mailto:b-@c.d\">b-@c.d</a></p>"),
    (
        "a@b.1@c.d",
        "<p>a@<a href=\"mailto:b.1@c.d\">b.1@c.d</a></p>",
    ),
    (
        "a@b.c-@d.e",
        "<p>a@<a href=\"mailto:b.c-@d.e\">b.c-@d.e</a></p>",
    ),
    ("a@b@c@d.e", "<p>a@b@<a href=\"mailto:c@d.e\">c@d.e</a></p>"),
    ("a@b.c@d.e", "<p><a href=\"mailto:a@b.c\">a@b.c</a>@d.e</p>"),
    (
        "mailto:foo@bar.baz",
        "<p><a href=\"mailto:foo@bar.baz\">mailto:foo@bar.baz</a></p>",
    ),
    (
        "mailto:a.b-c_d@a.b.",
        "<p><a href=\"mailto:a.b-c_d@a.b\">mailto:a.b-c_d@a.b</a>.</p>",
    ),
    (
        "mailto:a.b-c_d@a.b/",
        "<p><a href=\"mailto:a.b-c_d@a.b\">mailto:a.b-c_d@a.b</a>/</p>",
    ),
    ("mailto:a.b-c_d@a.b-", "<p>mailto:a.b-c_d@a.b-</p>"),
    ("mailto:a.b-c_d@a.b_", "<p>mailto:a.b-c_d@a.b_</p>"),
    (
        "xmpp:foo@bar.baz.",
        "<p><a href=\"xmpp:foo@bar.baz\">xmpp:foo@bar.baz</a>.</p>",
    ),
    (
        "xmpp:foo@bar.baz/txt",
        "<p><a href=\"xmpp:foo@bar.baz/txt\">xmpp:foo@bar.baz/txt</a></p>",
    ),
    (
        "xmpp:foo@bar.baz/txt@bin",
        "<p><a href=\"xmpp:foo@bar.baz/txt@bin\">xmpp:foo@bar.baz/txt@bin</a></p>",
    ),
    (
        "xmpp:foo@bar.baz/txt@bin.com",
        "<p><a href=\"xmpp:foo@bar.baz/txt@bin.com\">xmpp:foo@bar.baz/txt@bin.com</a></p>",
    ),
    (
        "xmpp:foo@bar.baz/txt/bin",
        "<p><a href=\"xmpp:foo@bar.baz/txt\">xmpp:foo@bar.baz/txt</a>/bin</p>",
    ),
    (
        "xmpp:foo@bar.baz/txt.",
        "<p><a href=\"xmpp:foo@bar.baz/txt\">xmpp:foo@bar.baz/txt</a>.</p>",
    ),
    (
        "xmpp:foo@bar.baz/",
        "<p><a href=\"xmpp:foo@bar.baz\">xmpp:foo@bar.baz</a>/</p>",
    ),
    (
        "xmpp:foo@bar.baz/...",
        "<p><a href=\"xmpp:foo@bar.baz\">xmpp:foo@bar.baz</a>/...</p>",
    ),
    (
        "mailto:foo@bar.baz/txt",
        "<p><a href=\"mailto:foo@bar.baz\">mailto:foo@bar.baz</a>/txt</p>",
    ),
    (
        "See (mailto:foo@bar.baz)",
        "<p>See (<a href=\"mailto:foo@bar.baz\">mailto:foo@bar.baz</a>)</p>",
    ),
    (
        "xmailto:foo@bar.baz",
        "<p>xmailto:<a href=\"mailto:foo@bar.baz\">foo@bar.baz</a></p>",
    ),
    (
        "MAILTO:foo@bar.baz",
        "<p>MAILTO:<a href=\"mailto:foo@bar.baz\">foo@bar.baz</a></p>",
    ),
    (
        "XMPP:foo@bar.baz/txt",
        "<p>XMPP:<a href=\"mailto:foo@bar.baz\">foo@bar.baz</a>/txt</p>",
    ),
    (
        "xmpp:foo@bar.baz/my-lap_top",
        "<p><a href=\"xmpp:foo@bar.baz/my-lap_top\">xmpp:foo@bar.baz/my-lap_top</a></p>",
    ),
    (
        "xmpp:foo@bar.baz/txt-_.",
        "<p><a href=\"xmpp:foo@bar.baz/txt\">xmpp:foo@bar.baz/txt</a>-_.</p>",
    ),
    (
        "_see xmpp:foo@bar.baz/txt_",
        "<p><em>see <a href=\"xmpp:foo@bar.baz/txt\">xmpp:foo@bar.baz/txt</a></em></p>",
    ),
    (
        "xmpp:user@host.lab2/txt",
        "<p><a href=\"xmpp:user@host.lab2/txt\">xmpp:user@host.lab2/txt</a></p>",
    ),
    (
        "xmpp:user@127.0.0.1/txt.",
        "<p><a href=\"xmpp:user@127.0.0.1/txt\">xmpp:user@127.0.0.1/txt</a>.</p>",
    ),
    (
        "xmpp:user@host.lab-/txt",
        "<p><a href=\"xmpp:user@host.lab-/txt\">xmpp:user@host.lab-/txt</a></p>",
    ),
    ("xmpp:user@host.lab2", "<p>xmpp:user@host.lab2</p>"),
    ("xmpp:user@host.lab2/...", "<p>xmpp:user@host.lab2/...</p>"),
    (
        "mailto:user@host.lab2/txt",
        "<p>mailto:user@host.lab2/txt</p>",
    ),
    ("user@host.lab2/txt", "<p>user@host.lab2/txt</p>"),
    (
        "<user@host.lab2>",
        "<p><a href=\"mailto:user@host.lab2\">user@host.lab2</a></p>",
    ),
    (
        "<foo@example.com>",
        "<p><a href=\"mailto:foo@example.com\">foo@example.com</a></p>",
    ),
    (
        "[me@mydomain.com](mailto:me@mydomain.com)",
        "<p><a href=\"mailto:me@mydomain.com\">me@mydomain.com</a></p>",
    ),
    (
        "[email **me@mydomain.com**](mailto:me@mydomain.com)",
        "<p><a href=\"mailto:me@mydomain.com\">email <strong>me@mydomain.com</strong></a></p>",
    ),
];

/// `dataProviderForEmailAutolinks()`.
fn data_provider_for_email_autolinks() -> Vec<(String, String)> {
    let mut data: Vec<(String, String)> = SHORT_ROWS
        .iter()
        .map(|&(input, expected)| (input.to_owned(), expected.to_owned()))
        .collect();

    let repeated = "a.".repeat(5000);
    data.push((
        format!("{repeated} no at sign"),
        format!("<p>{repeated} no at sign</p>"),
    ));

    let link = |address: &str| format!("<a href=\"mailto:{address}\">{address}</a>");
    let domain = format!("b{}", ".c".repeat(200));
    let address = format!("a@{domain}");
    // Domains with more labels than a single regex match covers
    data.push((
        format!("{address}..+d@e.f"),
        format!("<p>{}{}</p>", link(&address), link("..+d@e.f")),
    ));
    data.push((
        format!("{address}.1 x@y.z"),
        format!("<p>{address}.1 {}</p>", link("x@y.z")),
    ));
    data.push((
        format!("é {address}"),
        format!("<p>é {}</p>", link(&address)),
    ));
    data.push((
        format!("é {address}.1 x@y.z"),
        format!("<p>é {address}.1 {}</p>", link("x@y.z")),
    ));
    for labels in [64, 65] {
        let address = format!("a@b{}", ".c".repeat(labels));
        let expected = format!("<p>{}</p>", link(&address));
        data.push((address, expected));
    }

    // A resource can follow a domain that is too long for a single regex match
    data.push((
        format!("xmpp:{address}/txt"),
        format!("<p><a href=\"xmpp:{address}/txt\">xmpp:{address}/txt</a></p>"),
    ));
    data
}

/// The data provider has every row.
#[test]
fn data_provider_has_every_row() {
    assert_eq!(data_provider_for_email_autolinks().len(), 97);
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
