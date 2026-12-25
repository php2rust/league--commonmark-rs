//! Upstream: league/commonmark tests/unit/Extension/Embed/DomainFilteringAdapterTest.php

use php2rs_league_commonmark::extension::embed::{
    DomainFilteringAdapter, Embed, EmbedAdapterInterface,
};
use php2rs_league_commonmark::share;

use super::fake_adapter::MockAdapter;

#[test]
#[expect(clippy::similar_names, reason = "the names of the PHP test")]
fn testUpdateEmbeds() {
    let embed1 = Embed::node("example.com", None);
    let embed2 = Embed::node("foo.example.com", None);
    let embed3 = Embed::node("HTTP://foo.bar.com", None);
    let embed4 = Embed::node("hTtPs://foo.bar.com/baz", None);
    let embeds = [
        Embed::node("google.com", None),
        embed1.clone(),
        embed2.clone(),
        Embed::node("www.bar.com", None),
        Embed::node("badexample.com", None),
        embed3.clone(),
        embed4.clone(),
        Embed::node("https://bar.com", None),
        Embed::node("https://example.com.evil", None),
        Embed::node("https://example.com.evil/path", None),
        Embed::node("https://foo.bar.com.evil", None),
        Embed::node("example.com.evil", None),
        Embed::node("example.com.evil/path", None),
        Embed::node("foo.bar.com.evil", None),
        Embed::node("https://example.com@evil.com", None),
        Embed::node("https://user:pass@evil.com", None),
        Embed::node("https://example.com:pass@evil.com/path", None),
        Embed::node("javascript:alert(1)", None),
        Embed::node("ftp://example.com", None),
        Embed::node("file:///etc/passwd", None),
        Embed::node("data:text/html,<script>alert(1)</script>", None),
        Embed::node("//example.com/path", None),
    ];

    let inner = share(MockAdapter::default());

    let adapter = DomainFilteringAdapter::new(
        inner.clone(),
        &["example.com".to_owned(), "foo.bar.com".to_owned()],
    );
    adapter.update_embeds(&embeds).unwrap();

    // It is critical that the filtered values have their keys re-indexed
    // See https://github.com/thephpleague/commonmark/issues/884
    assert_eq!(
        *inner.calls.borrow(),
        [vec![embed1, embed2, embed3, embed4]]
    );
}
