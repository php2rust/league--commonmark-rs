//! Upstream: league/commonmark tests/unit/Normalizer/TextNormalizerTest.php

use php2rs_compatibility_tools::value::PhpArray;
use php2rs_league_commonmark::normalizer::TextNormalizerInterface;
use php2rs_league_commonmark::normalizer::text_normalizer::TextNormalizer;
use rstest::rstest;

#[rstest]
#[case("", "")]
#[case("hello world", "hello world")]
#[case("hello-world", "hello-world")]
#[case("hello     world", "hello world")]
#[case("Hello World!", "hello world!")]
#[case("456*(&^3484389462342#$#$#$#$", "456*(&^3484389462342#$#$#$#$")]
#[case("me&you", "me&you")]
#[case("special char υ\u{313} here", "special char υ\u{313} here")]
#[case("ПРИСТАНЯМ СТРЕМЯТСЯ", "пристаням стремятся")]
#[case("пристаням стремятся", "пристаням стремятся")]
#[case("emoji 😂 example", "emoji 😂 example")]
#[case("One ½ half", "one ½ half")]
#[case("Roman ↁ example", "roman ↁ example")]
#[case("Here's a Ǆ digraph", "here's a ǆ digraph")]
#[case("Here's another ǆ digraph", "here's another ǆ digraph")]
#[case("Unicode x² superscript", "unicode x² superscript")]
#[case("Equal = sign", "equal = sign")]
#[case("Tabs\tin\there", "tabs in here")]
#[case("Tabs-\t-in-\t-here-too", "tabs- -in- -here-too")]
#[case(
    "We-love---dashes even with -lots- of    spaces",
    "we-love---dashes even with -lots- of spaces"
)]
#[case("LOUD NOISES", "loud noises")]
#[case("ťęŝŧ", "ťęŝŧ")]
#[case("ŤĘŜŦ", "ťęŝŧ")]
#[case("\nWho\nput\n\n newlines  \nin here?!\n", "who put newlines in here?!")]
#[case("අත්හදා බලන මාතෘකාව", "අත්හදා බලන මාතෘකාව")]
#[case("අත්හදා බලන මාතෘකාව -", "අත්හදා බලන මාතෘකාව -")]
#[case("අත්හදා බලන මාතෘකාව - ", "අත්හදා බලන මාතෘකාව -")]
#[case("අත්හදා බලන මාතෘකාව - අ", "අත්හදා බලන මාතෘකාව - අ")]
#[case("测试标题", "测试标题")]
#[case("测试 # 标题", "测试 # 标题")]
#[case("测试 x² 标题", "测试 x² 标题")]
#[case("試験タイトル", "試験タイトル")]
fn testNormalize(#[case] input: &str, #[case] expected: &str) {
    assert_eq!(TextNormalizer.normalize(input, &PhpArray::new()), expected);
}
