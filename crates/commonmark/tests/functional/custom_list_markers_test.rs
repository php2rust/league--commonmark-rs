//! Upstream: league/commonmark tests/functional/CustomListMarkersTest.php

use rstest::rstest;

use crate::support::{common_mark_converter, convert, trim};

/// The first argument is the JSON of `$markers`.
#[rstest]
#[case::same_lead_byte(
    r#"["-", "•"]"#,
    "• bullet\n\n– en dash\n\n€ euro\n",
    "<ul>\n<li>bullet</li>\n</ul>\n<p>– en dash</p>\n<p>€ euro</p>"
)]
#[case::same_lead_byte_interrupting_a_paragraph(
    r#"["•"]"#,
    "para\n– x\n€ y\n",
    "<p>para\n– x\n€ y</p>"
)]
#[case::adjacent_items_form_one_list(
    r#"["•"]"#,
    "• one\n• two\n• three\n",
    "<ul>\n<li>one</li>\n<li>two</li>\n<li>three</li>\n</ul>"
)]
#[case::nested(
    r#"["•", "◦"]"#,
    "• outer\n  ◦ inner\n    • innermost\n• next\n",
    "<ul>\n<li>outer\n<ul>\n<li>inner\n<ul>\n<li>innermost</li>\n</ul>\n</li>\n</ul>\n</li>\n<li>next</li>\n</ul>"
)]
#[case::content_indentation_after_a_multibyte_marker(
    r#"["•"]"#,
    "•   one\n\n    continued\n\n         code\n",
    "<ul>\n<li>\n<p>one</p>\n<p>continued</p>\n<pre><code> code\n</code></pre>\n</li>\n</ul>"
)]
#[case::mixed_ascii_and_multibyte_markers_start_separate_lists(
    r#"["-", "•"]"#,
    "- a\n- b\n• c\n• d\n- e\n",
    "<ul>\n<li>a</li>\n<li>b</li>\n</ul>\n<ul>\n<li>c</li>\n<li>d</li>\n</ul>\n<ul>\n<li>e</li>\n</ul>"
)]
#[case::multibyte_markers_sharing_a_lead_byte_start_separate_lists(
    r#"["•", "◦"]"#,
    "• a\n◦ b\n",
    "<ul>\n<li>a</li>\n</ul>\n<ul>\n<li>b</li>\n</ul>"
)]
#[case::multiple_characters_in_one_entry(
    r#"["-•"]"#,
    "- a\n\n• b\n\n– c\n",
    "<ul>\n<li>a</li>\n</ul>\n<ul>\n<li>b</li>\n</ul>\n<p>– c</p>"
)]
#[case::four_byte_marker(
    r#"["👉"]"#,
    "👉 a\n👉 b\n👀 c\n",
    "<ul>\n<li>a</li>\n<li>b\n👀 c</li>\n</ul>"
)]
fn testIt(#[case] markers: &str, #[case] input: &str, #[case] expected_output: &str) {
    let converter = common_mark_converter(&format!(
        r#"{{"commonmark": {{"unordered_list_markers": {markers}}}}}"#
    ));

    assert_eq!(trim(&convert(&converter, input)), expected_output);
}
