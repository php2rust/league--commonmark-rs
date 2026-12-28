//! Upstream: league/commonmark tests/unit/Extension/Embed/LimitingAdapterTest.php

use php2rs_league_commonmark::extension::embed::{Embed, EmbedAdapterInterface, LimitingAdapter};
use php2rs_league_commonmark::share;
use rstest::rstest;

use super::fake_adapter::FakeAdapter;

#[rstest]
#[case::none_allowed(0, 0)]
#[case::fewer_than_given(2, 2)]
#[case::same_as_given(3, 3)]
#[case::more_than_given(4, 3)]
fn testOnlyPassesTheFirstEmbeds(#[case] limit: usize, #[case] expected: usize) {
    let embeds = ["1", "2", "3"].map(|n| Embed::node(format!("https://example.com/{n}"), None));

    let inner = share(FakeAdapter::default());
    LimitingAdapter::new(inner.clone(), limit)
        .update_embeds(&embeds)
        .unwrap();

    assert_eq!(&embeds[..expected], inner.get_updated_embeds());
}
