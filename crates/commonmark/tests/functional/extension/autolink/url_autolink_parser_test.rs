//! Upstream: league/commonmark tests/functional/Extension/Autolink/UrlAutolinkParserTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::{Environment, EnvironmentRef};
use php2rs_league_commonmark::extension::autolink::AutolinkExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::strikethrough::StrikethroughExtension;
use php2rs_league_commonmark::share;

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

/// The short rows of `dataProviderForAutolinkTests()`.
const SHORT_ROWS: &[(&str, &str)] = &[
    (
        "https://eventum.example.net/history.php?iss_id=107092\nhttps://gitlab.example.net/group/project/merge_requests/39#note_150630",
        "<p><a href=\"https://eventum.example.net/history.php?iss_id=107092\">https://eventum.example.net/history.php?iss_id=107092</a>\n<a href=\"https://gitlab.example.net/group/project/merge_requests/39#note_150630\">https://gitlab.example.net/group/project/merge_requests/39#note_150630</a></p>",
    ),
    (
        "You can search on http://google.com for stuff.",
        "<p>You can search on <a href=\"http://google.com\">http://google.com</a> for stuff.</p>",
    ),
    (
        "https://google.com",
        "<p><a href=\"https://google.com\">https://google.com</a></p>",
    ),
    (
        "https://sub_domain.example.com",
        "<p><a href=\"https://sub_domain.example.com\">https://sub_domain.example.com</a></p>",
    ),
    (
        "ftp://example.com",
        "<p><a href=\"ftp://example.com\">ftp://example.com</a></p>",
    ),
    (
        "www.google.com",
        "<p><a href=\"http://www.google.com\">www.google.com</a></p>",
    ),
    (
        " http://leadingwhitespace.example.com",
        "<p><a href=\"http://leadingwhitespace.example.com\">http://leadingwhitespace.example.com</a></p>",
    ),
    (
        "http://trailingwhitespace.example.com ",
        "<p><a href=\"http://trailingwhitespace.example.com\">http://trailingwhitespace.example.com</a></p>",
    ),
    (
        "- https://example.com/list-item",
        "<ul>\n<li><a href=\"https://example.com/list-item\">https://example.com/list-item</a></li>\n</ul>",
    ),
    (
        "google.com is missing www and/or a protocol",
        "<p>google.com is missing www and/or a protocol</p>",
    ),
    (
        "http:/google.com is missing a slash",
        "<p>http:/google.com is missing a slash</p>",
    ),
    (
        "javascript:alert(0); doesn't match the supported protocols",
        "<p>javascript:alert(0); doesn't match the supported protocols</p>",
    ),
    ("www.___ end", "<p>www.___ end</p>"),
    ("http://___ end", "<p>http://___ end</p>"),
    ("http://_. end", "<p>http://_. end</p>"),
    ("ftp://___ end", "<p>ftp://___ end</p>"),
    ("see http://", "<p>see http://</p>"),
    ("WWW.x.y end", "<p>WWW.x.y end</p>"),
    ("Www.x.y end", "<p>Www.x.y end</p>"),
    (
        "HTTP://x.y end",
        "<p><a href=\"HTTP://x.y\">HTTP://x.y</a> end</p>",
    ),
    ("www.x_y.z end", "<p>www.x_y.z end</p>"),
    ("www.a.b_c end", "<p>www.a.b_c end</p>"),
    ("http://a.b_c/p end", "<p>http://a.b_c/p end</p>"),
    ("http://a.b_c:80/x end", "<p>http://a.b_c:80/x end</p>"),
    (
        "http://www.___ end",
        "<p><a href=\"http://www\">http://www</a>.___ end</p>",
    ),
    ("http://-_. end", "<p>http://-_. end</p>"),
    ("www.a\\_b.c end", "<p>www.a_b.c end</p>"),
    (
        "www._a.b.c end",
        "<p><a href=\"http://www._a.b.c\">www._a.b.c</a> end</p>",
    ),
    (
        "http://a_b.c.d end",
        "<p><a href=\"http://a_b.c.d\">http://a_b.c.d</a> end</p>",
    ),
    (
        "www.x.y/_a_ end",
        "<p><a href=\"http://www.x.y/_a\">www.x.y/_a</a>_ end</p>",
    ),
    (
        "www.a_.a_.a_.a_.a_.a_.a_.a_.a_.a_.a_.a_.com end",
        "<p><a href=\"http://www.a_.a_.a_.a_.a_.a_.a_.a_.a_.a_.a_.a_.com\">www.a_.a_.a_.a_.a_.a_.a_.a_.a_.a_.a_.a_.com</a> end</p>",
    ),
    (
        "www.a_.a_.a_.a_.a_.a_.a_.a_.a_.com end",
        "<p>www.a_.a_.a_.a_.a_.a_.a_.a_.a_.com end</p>",
    ),
    (
        "www.a_.a_.a_.a_.a_.a_.a_.a_.a_.a_.com end",
        "<p><a href=\"http://www.a_.a_.a_.a_.a_.a_.a_.a_.a_.a_.com\">www.a_.a_.a_.a_.a_.a_.a_.a_.a_.a_.com</a> end</p>",
    ),
    ("http://é_a.b end", "<p>http://é_a.b end</p>"),
    ("www.é_a.b end", "<p>www.é_a.b end</p>"),
    ("http://a.é_b/ end", "<p>http://a.é_b/ end</p>"),
    ("http://e_a.b/ end", "<p>http://e_a.b/ end</p>"),
    (
        "http://a.b\\_c.d.e end",
        "<p><a href=\"http://a.b\">http://a.b</a>_c.d.e end</p>",
    ),
    ("www.a_b.c.", "<p>www.a_b.c.</p>"),
    ("www.a_.b_ end", "<p>www.a_.b_ end</p>"),
    ("www.a.b_", "<p><a href=\"http://www.a.b\">www.a.b</a>_</p>"),
    (
        "www.a.b_ end",
        "<p><a href=\"http://www.a.b\">www.a.b</a>_ end</p>",
    ),
    (
        "see _www.example.com_ here",
        "<p>see <em><a href=\"http://www.example.com\">www.example.com</a></em> here</p>",
    ),
    (
        "see _http://example.com_ here",
        "<p>see <em><a href=\"http://example.com\">http://example.com</a></em> here</p>",
    ),
    (
        "_www.example.com_: x",
        "<p><em><a href=\"http://www.example.com\">www.example.com</a></em>: x</p>",
    ),
    (
        "_www.example.com_. end",
        "<p><em><a href=\"http://www.example.com\">www.example.com</a></em>. end</p>",
    ),
    (
        "__www.example.com__.",
        "<p><strong><a href=\"http://www.example.com\">www.example.com</a></strong>.</p>",
    ),
    (
        "_http://example.com_foo end",
        "<p>_http://example.com_foo end</p>",
    ),
    ("http://a.b_/c end", "<p>http://a.b_/c end</p>"),
    ("www.example.com_/ end", "<p>www.example.com_/ end</p>"),
    ("http://a.b_:80 end", "<p>http://a.b_:80 end</p>"),
    ("www.a.b_#x end", "<p>www.a.b_#x end</p>"),
    (
        "http://a.b_@c.d end",
        "<p>http://<a href=\"mailto:a.b_@c.d\">a.b_@c.d</a> end</p>",
    ),
    ("www.a-b_c.d end", "<p>www.a-b_c.d end</p>"),
    (
        "www.a.b\tc_d end",
        "<p><a href=\"http://www.a.b\">www.a.b</a>\tc_d end</p>",
    ),
    (
        "www.a.b\nc_d",
        "<p><a href=\"http://www.a.b\">www.a.b</a>\nc_d</p>",
    ),
    (
        "www.a.b\u{a0}c_d end",
        "<p><a href=\"http://www.a.b\">www.a.b</a>\u{a0}c_d end</p>",
    ),
    (
        "www.a.b\\",
        "<p><a href=\"http://www.a.b\">www.a.b</a>\\</p>",
    ),
    (
        "http://user_name@example.com/ end",
        "<p>http://<a href=\"mailto:user_name@example.com\">user_name@example.com</a>/ end</p>",
    ),
    (
        "http://_u@a.b/ end",
        "<p>http://<a href=\"mailto:_u@a.b\">_u@a.b</a>/ end</p>",
    ),
    (
        "ftp://my_user:pw@ftp.example.com/ end",
        "<p>ftp://my_user:<a href=\"mailto:pw@ftp.example.com\">pw@ftp.example.com</a>/ end</p>",
    ),
    (
        "http://user@my_host.com/ end",
        "<p><a href=\"http://user@my_host.com/\">http://user@my_host.com/</a> end</p>",
    ),
    (
        "http://user@_a.b/ end",
        "<p><a href=\"http://user@_a.b/\">http://user@_a.b/</a> end</p>",
    ),
    (
        "http://user@___ end",
        "<p><a href=\"http://user@\">http://user@</a>___ end</p>",
    ),
    ("http://my_host/ end", "<p>http://my_host/ end</p>"),
    (
        "http://[::1]/x end",
        "<p><a href=\"http://[::1]/x\">http://[::1]/x</a> end</p>",
    ),
    (
        "http://[::1]:8080/x end",
        "<p><a href=\"http://[::1]:8080/x\">http://[::1]:8080/x</a> end</p>",
    ),
    ("http://[::1]x end", "<p>http://[::1]x end</p>"),
    (
        "http://a.b:80x end",
        "<p><a href=\"http://a.b:80\">http://a.b:80</a>x end</p>",
    ),
    (
        "http://a.b:80_x end",
        "<p><a href=\"http://a.b:80\">http://a.b:80</a>_x end</p>",
    ),
    (
        "http://a.b:80é中 end",
        "<p><a href=\"http://a.b:80\">http://a.b:80</a>é中 end</p>",
    ),
    (
        "http://a.b:x end",
        "<p><a href=\"http://a.b\">http://a.b</a>:x end</p>",
    ),
    ("http://a.b-/c end", "<p>http://a.b-/c end</p>"),
    ("http://a.b-:80/x end", "<p>http://a.b-:80/x end</p>"),
    ("http://a.b_/c?d#e end", "<p>http://a.b_/c?d#e end</p>"),
    (
        "www.a.b.c.d.e.f.g.h.i.j_k end",
        "<p>www.a.b.c.d.e.f.g.h.i.j_k end</p>",
    ),
    ("http://[::1]é中 end", "<p>http://[::1]é中 end</p>"),
    ("http://foo_?é end", "<p>http://foo_?é end</p>"),
    ("http://foo_?=1 end", "<p>http://foo_?=1 end</p>"),
    ("http://a.b_?. end", "<p>http://a.b_?. end</p>"),
    ("http://foo_?&amp; end", "<p>http://foo_?&amp; end</p>"),
    (
        "_www.example.com_? end",
        "<p><em>www.example.com</em>? end</p>",
    ),
    (
        "www.a.b.c.d.e.f.g.h.i.j.k_l end",
        "<p><a href=\"http://www.a.b.c.d.e.f.g.h.i.j.k\">www.a.b.c.d.e.f.g.h.i.j.k</a>_l end</p>",
    ),
    (
        "http://münchen/ end",
        "<p><a href=\"http://münchen/\">http://münchen/</a> end</p>",
    ),
    (
        "http://a.b-c/d end",
        "<p><a href=\"http://a.b-c/d\">http://a.b-c/d</a> end</p>",
    ),
    (
        "www.a-b.c-d end",
        "<p><a href=\"http://www.a-b.c-d\">www.a-b.c-d</a> end</p>",
    ),
    (
        "http://a.b--c end",
        "<p><a href=\"http://a.b--c\">http://a.b--c</a> end</p>",
    ),
    (
        "http://example.com- the site",
        "<p><a href=\"http://example.com\">http://example.com</a>- the site</p>",
    ),
    (
        "http://example.com*x* end",
        "<p><a href=\"http://example.com\">http://example.com</a><em>x</em> end</p>",
    ),
    ("访问www.example.com。", "<p>访问www.example.com。</p>"),
    (
        "访问 www.example.com。次",
        "<p>访问 <a href=\"http://www.example.com\">www.example.com</a>。次</p>",
    ),
    (
        "www.a.b。x_y end",
        "<p><a href=\"http://www.a.b\">www.a.b</a>。x_y end</p>",
    ),
    ("http://_a.b end", "<p>http://_a.b end</p>"),
    ("http://-a.b end", "<p>http://-a.b end</p>"),
    (
        "http://é.b end",
        "<p><a href=\"http://é.b\">http://é.b</a> end</p>",
    ),
    (
        "https://x.y/a www.___ http://___ www.x.y",
        "<p><a href=\"https://x.y/a\">https://x.y/a</a> www.___ http://___ <a href=\"http://www.x.y\">www.x.y</a></p>",
    ),
    (
        "Maybe you're interested in https://www.google.com/search?q=php+commonmark!",
        "<p>Maybe you're interested in <a href=\"https://www.google.com/search?q=php+commonmark\">https://www.google.com/search?q=php+commonmark</a>!</p>",
    ),
    (
        "Or perhaps you're looking for my personal website https://www.colinodell.com...?",
        "<p>Or perhaps you're looking for my personal website <a href=\"https://www.colinodell.com\">https://www.colinodell.com</a>...?</p>",
    ),
    (
        "Check https://www.stackoverflow.com: they have all the answers",
        "<p>Check <a href=\"https://www.stackoverflow.com\">https://www.stackoverflow.com</a>: they have all the answers</p>",
    ),
    (
        "- https://example.com/list-item-with-trailing-colon:",
        "<ul>\n<li><a href=\"https://example.com/list-item-with-trailing-colon\">https://example.com/list-item-with-trailing-colon</a>:</li>\n</ul>",
    ),
    (
        "Visit www.commonmark.org.",
        "<p>Visit <a href=\"http://www.commonmark.org\">www.commonmark.org</a>.</p>",
    ),
    (
        "Visit www.commonmark.org/a.b.",
        "<p>Visit <a href=\"http://www.commonmark.org/a.b\">www.commonmark.org/a.b</a>.</p>",
    ),
    (
        "www.google.com/search?q=Markup+(business)",
        "<p><a href=\"http://www.google.com/search?q=Markup+(business)\">www.google.com/search?q=Markup+(business)</a></p>",
    ),
    (
        "www.google.com/search?q=Markup+(business)))",
        "<p><a href=\"http://www.google.com/search?q=Markup+(business)\">www.google.com/search?q=Markup+(business)</a>))</p>",
    ),
    (
        "(www.google.com/search?q=Markup+(business))",
        "<p>(<a href=\"http://www.google.com/search?q=Markup+(business)\">www.google.com/search?q=Markup+(business)</a>)</p>",
    ),
    (
        "(www.google.com/search?q=Markup+(business)",
        "<p>(<a href=\"http://www.google.com/search?q=Markup+(business)\">www.google.com/search?q=Markup+(business)</a></p>",
    ),
    (
        "www.google.com/search?q=(business))+ok",
        "<p><a href=\"http://www.google.com/search?q=(business))+ok\">www.google.com/search?q=(business))+ok</a></p>",
    ),
    (
        "(https://www.example.com/test).",
        "<p>(<a href=\"https://www.example.com/test\">https://www.example.com/test</a>).</p>",
    ),
    (
        "https://x.y/)a) end",
        "<p><a href=\"https://x.y/)a\">https://x.y/)a</a>) end</p>",
    ),
    (
        "https://x.y/)é) end",
        "<p><a href=\"https://x.y/)é\">https://x.y/)é</a>) end</p>",
    ),
    (
        "www.x.y/)a) end",
        "<p><a href=\"http://www.x.y/)a\">www.x.y/)a</a>) end</p>",
    ),
    (
        "https://x.y/(a))) end",
        "<p><a href=\"https://x.y/(a)\">https://x.y/(a)</a>)) end</p>",
    ),
    (
        "https://x.y/a.).) end",
        "<p><a href=\"https://x.y/a\">https://x.y/a</a>.).) end</p>",
    ),
    (
        "https://x.y/a)_) end",
        "<p><a href=\"https://x.y/a\">https://x.y/a</a>)_) end</p>",
    ),
    (
        "https://x.y/(a).) end",
        "<p><a href=\"https://x.y/(a)\">https://x.y/(a)</a>.) end</p>",
    ),
    (
        "https://x.y/a)&amp;) end",
        "<p><a href=\"https://x.y/a\">https://x.y/a</a>)&amp;) end</p>",
    ),
    (
        "WWW text followed by a [link](https://example.com/foo-bar-test)",
        "<p>WWW text followed by a <a href=\"https://example.com/foo-bar-test\">link</a></p>",
    ),
    (
        "www.google.com/search?q=commonmark&hl=en",
        "<p><a href=\"http://www.google.com/search?q=commonmark&amp;hl=en\">www.google.com/search?q=commonmark&amp;hl=en</a></p>",
    ),
    (
        "www.google.com/search?q=commonmark&hl;",
        "<p><a href=\"http://www.google.com/search?q=commonmark\">www.google.com/search?q=commonmark</a>&amp;hl;</p>",
    ),
    (
        "https://x.y/a; end",
        "<p><a href=\"https://x.y/a\">https://x.y/a</a>; end</p>",
    ),
    (
        "https://x.y/a&b1; end",
        "<p><a href=\"https://x.y/a\">https://x.y/a</a>&amp;b1; end</p>",
    ),
    (
        "www.x.y/a&frac12; end",
        "<p><a href=\"http://www.x.y/a\">www.x.y/a</a>½ end</p>",
    ),
    (
        "https://x.y/a&B; end",
        "<p><a href=\"https://x.y/a\">https://x.y/a</a>&amp;B; end</p>",
    ),
    (
        "https://x.y/a&; end",
        "<p><a href=\"https://x.y/a&amp;\">https://x.y/a&amp;</a>; end</p>",
    ),
    (
        "https://x.y/a&amp;) end",
        "<p><a href=\"https://x.y/a\">https://x.y/a</a>&amp;) end</p>",
    ),
    (
        "https://x.y/a&amp;&lt; end",
        "<p><a href=\"https://x.y/a\">https://x.y/a</a>&amp;&lt; end</p>",
    ),
    (
        "https://x.y/a&amp;.&lt;) end",
        "<p><a href=\"https://x.y/a\">https://x.y/a</a>&amp;.&lt;) end</p>",
    ),
    (
        "https://x.y/a&é; end",
        "<p><a href=\"https://x.y/a&amp;é\">https://x.y/a&amp;é</a>; end</p>",
    ),
    (
        "https://x.y/a' end",
        "<p><a href=\"https://x.y/a\">https://x.y/a</a>' end</p>",
    ),
    (
        "https://x.y/a)' end",
        "<p><a href=\"https://x.y/a\">https://x.y/a</a>)' end</p>",
    ),
    (
        "https://x.y/a'b end",
        "<p><a href=\"https://x.y/a'b\">https://x.y/a'b</a> end</p>",
    ),
    (
        "www.commonmark.org/he<lp",
        "<p><a href=\"http://www.commonmark.org/he\">www.commonmark.org/he</a>&lt;lp</p>",
    ),
    (
        "<https://www.google.com>",
        "<p><a href=\"https://www.google.com\">https://www.google.com</a></p>",
    ),
    (
        "[www.google.com](https://www.google.com)",
        "<p><a href=\"https://www.google.com\">www.google.com</a></p>",
    ),
    (
        "[search on **www.google.com**](https://www.google.com)",
        "<p><a href=\"https://www.google.com\">search on <strong>www.google.com</strong></a></p>",
    ),
    (
        "http://wiki/Puncutation_in_links:_why_its_bad_(and_should_be_avoided)",
        "<p><a href=\"http://wiki/Puncutation_in_links:_why_its_bad_(and_should_be_avoided)\">http://wiki/Puncutation_in_links:_why_its_bad_(and_should_be_avoided)</a></p>",
    ),
    (
        "test text www. test https://commonmark.thephpleague.com/2.7/extensions/autolinks/ more text",
        "<p>test text www. test <a href=\"https://commonmark.thephpleague.com/2.7/extensions/autolinks/\">https://commonmark.thephpleague.com/2.7/extensions/autolinks/</a> more text</p>",
    ),
    ("www. example.com", "<p>www. example.com</p>"),
    (
        "www.  https://example.com",
        "<p>www.  <a href=\"https://example.com\">https://example.com</a></p>",
    ),
    (
        "é www.  https://example.com/中",
        "<p>é www.  <a href=\"https://example.com/中\">https://example.com/中</a></p>",
    ),
    (
        "http://example.com/a&amp;",
        "<p><a href=\"http://example.com/a\">http://example.com/a</a>&amp;</p>",
    ),
    (
        "http://example.com/a&amp;b",
        "<p><a href=\"http://example.com/a&amp;amp;b\">http://example.com/a&amp;amp;b</a></p>",
    ),
    // An unmatched ] can close the link text even when the query contains
    // brackets
    (
        "[see http://x.com/?a=1](https://y.com)",
        "<p><a href=\"https://y.com\">see http://x.com/?a=1</a></p>",
    ),
    (
        "[see http://x.com/?q=1]\n\n[see http://x.com/?q=1]: /url",
        "<p><a href=\"/url\">see http://x.com/?q=1</a></p>",
    ),
    (
        "[see http://x.com/?filter[name]=x][id]\n\n[id]: /url",
        "<p><a href=\"/url\">see http://x.com/?filter[name]=x</a></p>",
    ),
    (
        "![see http://x.com/?a=1](/img)",
        "<p><img src=\"/img\" alt=\"see http://x.com/?a=1\" /></p>",
    ),
    (
        "[see www.x.com/?a[]=1](https://y.com)",
        "<p><a href=\"https://y.com\">see www.x.com/?a[]=1</a></p>",
    ),
    (
        "[see http://x.com/?a=é[ü]=日本](https://y.com)",
        "<p><a href=\"https://y.com\">see http://x.com/?a=é[ü]=日本</a></p>",
    ),
    (
        "[see http://x.com/?filter[name]=x#frag](https://y.com)",
        "<p><a href=\"https://y.com\">see http://x.com/?filter[name]=x#frag</a></p>",
    ),
    (
        "[see http://x.com] or http://y.com",
        "<p>[see <a href=\"http://x.com\">http://x.com</a>] or <a href=\"http://y.com\">http://y.com</a></p>",
    ),
    (
        "[see http://x.com/?filter[name]=x]",
        "<p>[see <a href=\"http://x.com/?filter[name]=x\">http://x.com/?filter[name]=x</a>]</p>",
    ),
    (
        "[see http://x.com/?a[b][c]=1",
        "<p>[see <a href=\"http://x.com/?a[b][c]=1\">http://x.com/?a[b][c]=1</a></p>",
    ),
    (
        "http://x.com/?a=]x",
        "<p><a href=\"http://x.com/?a=]x\">http://x.com/?a=]x</a></p>",
    ),
    (
        "Google Meet:\u{a0}https://x.y/a",
        "<p>Google Meet:\u{a0}<a href=\"https://x.y/a\">https://x.y/a</a></p>",
    ),
    (
        "请看https://x.y/a 谢谢",
        "<p>请看<a href=\"https://x.y/a\">https://x.y/a</a> 谢谢</p>",
    ),
    (
        "官网：https://x.y/a",
        "<p>官网：<a href=\"https://x.y/a\">https://x.y/a</a></p>",
    ),
    (
        "「https://x.y/a」",
        "<p>「<a href=\"https://x.y/a\">https://x.y/a</a>」</p>",
    ),
    (
        "👉https://x.y/a",
        "<p>👉<a href=\"https://x.y/a\">https://x.y/a</a></p>",
    ),
    (
        "[官网：https://x.y/a](/url)",
        "<p><a href=\"/url\">官网：https://x.y/a</a></p>",
    ),
    (
        "Google Meet:\u{a0}www.x.y",
        "<p>Google Meet:\u{a0}www.x.y</p>",
    ),
    (
        "{% embed url=\"https://x.y/a\" %}",
        "<p>{% embed url=&quot;https://x.y/a&quot; %}</p>",
    ),
    ("sftp://x.y/a", "<p>sftp://x.y/a</p>"),
    (
        "www.a.com<br>www.b.com",
        "<p><a href=\"http://www.a.com\">www.a.com</a><br>www.b.com</p>",
    ),
    (
        "http://www.a.com<br>b.com",
        "<p><a href=\"http://www.a.com\">http://www.a.com</a><br>b.com</p>",
    ),
    (
        "www.a.com<b>www.b.com</b>",
        "<p><a href=\"http://www.a.com\">www.a.com</a><b>www.b.com</b></p>",
    ),
    (
        "http://localhost<br>b.com",
        "<p><a href=\"http://localhost\">http://localhost</a><br>b.com</p>",
    ),
    (
        "http://a.com:80<br>b.com",
        "<p><a href=\"http://a.com:80\">http://a.com:80</a><br>b.com</p>",
    ),
    (
        "http://☎.a<br>b.com",
        "<p><a href=\"http://☎.a\">http://☎.a</a><br>b.com</p>",
    ),
    (
        "http://a<b.com",
        "<p><a href=\"http://a\">http://a</a>&lt;b.com</p>",
    ),
    ("www.<br>b.com", "<p>www.<br>b.com</p>"),
    (
        "http://☎.com www.a💩b.com",
        "<p><a href=\"http://☎.com\">http://☎.com</a> <a href=\"http://www.a💩b.com\">www.a💩b.com</a></p>",
    ),
    (
        "www.a$b+c=d>e^f`g|h~i.com",
        "<p><a href=\"http://www.a$b+c=d&gt;e^f`g|h~i.com\">www.a$b+c=d&gt;e^f`g|h~i.com</a></p>",
    ),
    (
        "https://hi.wikipedia.org/wiki/हिन्दी end",
        "<p><a href=\"https://hi.wikipedia.org/wiki/हिन्दी\">https://hi.wikipedia.org/wiki/हिन्दी</a> end</p>",
    ),
    (
        "https://x.y/?q=हिन्दी#हिन्दी end",
        "<p><a href=\"https://x.y/?q=हिन्दी#हिन्दी\">https://x.y/?q=हिन्दी#हिन्दी</a> end</p>",
    ),
    (
        "www.x.y/cafe\u{301}/a. end",
        "<p><a href=\"http://www.x.y/cafe\u{301}/a\">www.x.y/cafe\u{301}/a</a>. end</p>",
    ),
    (
        "[see https://x.y/?q=हिन्दी] end",
        "<p>[see <a href=\"https://x.y/?q=हिन्दी\">https://x.y/?q=हिन्दी</a>] end</p>",
    ),
    (
        "https://x.y/می\u{200c}خواهم end",
        "<p><a href=\"https://x.y/می\u{200c}خواهم\">https://x.y/می\u{200c}خواهم</a> end</p>",
    ),
    (
        "https://x.y/?q=ക്\u{200d}ഷ#ക്\u{200d}ഷ end",
        "<p><a href=\"https://x.y/?q=ക്\u{200d}ഷ#ക്\u{200d}ഷ\">https://x.y/?q=ക്\u{200d}ഷ#ക്\u{200d}ഷ</a> end</p>",
    ),
    (
        "[see https://x.y/?q=می\u{200c}خواهم] end",
        "<p>[see <a href=\"https://x.y/?q=می\u{200c}خواهم\">https://x.y/?q=می\u{200c}خواهم</a>] end</p>",
    ),
    (
        "http://x.com/?a[]=1&b[x]=2",
        "<p><a href=\"http://x.com/?a[]=1&amp;b[x]=2\">http://x.com/?a[]=1&amp;b[x]=2</a></p>",
    ),
    (
        "[http://x.com/?a[x]=1](/u)",
        "<p><a href=\"/u\">http://x.com/?a[x]=1</a></p>",
    ),
    (
        "http://x.com/?a[ b",
        "<p><a href=\"http://x.com/?a[\">http://x.com/?a[</a> b</p>",
    ),
    (
        "http://x.com/?a=1[^1] b",
        "<p><a href=\"http://x.com/?a=1\">http://x.com/?a=1</a>[^1] b</p>",
    ),
    (
        "http://x.com/?a=1.[^1] b",
        "<p><a href=\"http://x.com/?a=1\">http://x.com/?a=1</a>.[^1] b</p>",
    ),
    (
        "请看http://x.com/?a=1[^1]",
        "<p>请看<a href=\"http://x.com/?a=1\">http://x.com/?a=1</a>[^1]</p>",
    ),
    (
        "http://x.com/?a[x]=1[^1]",
        "<p><a href=\"http://x.com/?a[x]=1\">http://x.com/?a[x]=1</a>[^1]</p>",
    ),
    (
        "[see http://x.com/?a[x]=1[^1]](/u)",
        "<p><a href=\"/u\">see http://x.com/?a[x]=1[^1]</a></p>",
    ),
];

/// `dataProviderForAutolinkTests()`.
fn data_provider_for_autolink_tests() -> Vec<(String, String)> {
    let mut data: Vec<(String, String)> = SHORT_ROWS
        .iter()
        .map(|&(input, expected)| (input.to_owned(), expected.to_owned()))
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

    // Alternating unbalanced parens and punctuation are trimmed in a single pass
    for tail in [").".repeat(2000), "&amp;".repeat(2000)] {
        data.push((
            format!("https://example.com/a{tail}"),
            format!("<p><a href=\"https://example.com/a\">https://example.com/a</a>{tail}</p>"),
        ));
    }
    data
}

/// The data provider has every row.
#[test]
fn data_provider_has_every_row() {
    assert_eq!(data_provider_for_autolink_tests().len(), 191);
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

#[test]
fn testAllowedProtocolsWithRegexCharacters() {
    let converter = MarkdownConverter::new(environment(&json_array(
        r#"{"autolink": {"allowed_protocols": ["https", "git+ssh", "iris.beep"]}}"#,
    )));

    assert_eq!(
        convert(&converter, "Clone git+ssh://git@example.com/repo.git"),
        "<p>Clone <a href=\"git+ssh://git@example.com/repo.git\">git+ssh://git@example.com/repo.git</a></p>\n"
    );
    assert_eq!(
        convert(&converter, "iris.beep://example.com"),
        "<p><a href=\"iris.beep://example.com\">iris.beep://example.com</a></p>\n"
    );
}
