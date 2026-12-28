//! Upstream: league/commonmark tests/unit/Normalizer/SlugNormalizerTest.php

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::config::{Configuration, Expect, reader};
use php2rs_league_commonmark::normalizer::TextNormalizerInterface;
use php2rs_league_commonmark::normalizer::slug_normalizer::SlugNormalizer;
use rstest::rstest;

#[rstest]
#[case("", "")]
#[case("hello world", "hello-world")]
#[case("hello-world", "hello-world")]
#[case("hello     world", "hello-world")]
#[case("Hello World!", "hello-world")]
#[case("456*(&^3484389462342#$#$#$#$", "4563484389462342")]
#[case("me&you", "meyou")]
#[case("special char ὐ here", "special-char-ὐ-here")]
#[case("ПРИСТАНЯМ СТРЕМЯТСЯ", "пристаням-стремятся")]
#[case("пристаням стремятся", "пристаням-стремятся")]
#[case("emoji 😂 example", "emoji--example")]
#[case("One ½ half", "one--half")]
#[case("Roman ↁ example", "roman-ↁ-example")]
#[case("Here's a Ǆ digraph", "heres-a-ǆ-digraph")]
#[case("Here's another ǆ digraph", "heres-another-ǆ-digraph")]
#[case("Unicode x² superscript", "unicode-x-superscript")]
#[case("Equal = sign", "equal--sign")]
#[case("Tabs\tin\there", "tabs-in-here")]
#[case("Tabs-\t-in-\t-here-too", "tabs---in---here-too")]
#[case(
    "We-love---dashes even with -lots- of    spaces",
    "we-love---dashes-even-with--lots--of-spaces"
)]
#[case("LOUD NOISES", "loud-noises")]
#[case("ťęŝŧ", "ťęŝŧ")]
#[case("ŤĘŜŦ", "ťęŝŧ")]
#[case("\nWho\nput\n\n newlines  \nin here?!\n", "who-put-newlines-in-here")]
#[case("අත්හදා බලන මාතෘකාව", "අත්හදා-බලන-මාතෘකාව")]
#[case("අත්හදා බලන මාතෘකාව -", "අත්හදා-බලන-මාතෘකාව--")]
#[case("අත්හදා බලන මාතෘකාව - ", "අත්හදා-බලන-මාතෘකාව--")]
#[case("අත්හදා බලන මාතෘකාව - අ", "අත්හදා-බලන-මාතෘකාව---අ")]
#[case("测试标题", "测试标题")]
#[case("测试 # 标题", "测试--标题")]
#[case("测试 x² 标题", "测试-x-标题")]
#[case("試験タイトル", "試験タイトル")]
fn testNormalize(#[case] input: &str, #[case] expected: &str) {
    assert_eq!(
        SlugNormalizer::default().normalize(input, &PhpArray::new()),
        expected
    );
}

#[rstest]
#[case("Hello World", 8, "hello-wo")]
#[case("Hello World", 999, "hello-world")]
#[case("Hello World", 0, "hello-world")]
fn testNormalizeWithMaxLength(
    #[case] input: &str,
    #[case] max_length: i64,
    #[case] expected: &str,
) {
    let mut context = PhpArray::new();
    context.insert("length", Value::Int(max_length));
    assert_eq!(
        SlugNormalizer::default().normalize(input, &context),
        expected
    );
}

/// Upstream's configuration mock returns 8 for `slug_normalizer/max_length`.
#[test]
fn testNormalizerWithDefaultMaxLength() {
    let mut config = Configuration::new([(
        "slug_normalizer",
        Expect::structure([("max_length", Expect::int().default(8))]),
    )]);
    config.set("slug_normalizer/max_length", 8).unwrap();
    let mut normalizer = SlugNormalizer::default();
    normalizer
        .set_configuration(&reader(&config.into_shared()))
        .unwrap();
    assert_eq!(
        normalizer.normalize("Hello World", &PhpArray::new()),
        "hello-wo"
    );
}
