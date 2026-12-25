//! Upstream: league/commonmark tests/functional/Extension/Attributes/ObfuscatedAttributeNameTest.php

use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::extension::attributes::AttributesExtension;
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::share;
use rstest::rstest;

use crate::support::{convert, json_array, trim};

fn converter() -> MarkdownConverter {
    let environment = Environment::new(&json_array(
        r#"{"html_input": "escape", "allow_unsafe_links": false}"#,
    ))
    .unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment
        .add_extension(share(AttributesExtension))
        .unwrap();

    MarkdownConverter::new(environment)
}

#[rstest]
#[case::event_handler("hello {\x0Conclick=\"alert(1)\"}", "<p>hello</p>")]
#[case::event_handler_block_syntax("# heading\n{\x0Conclick=\"alert(1)\"}", "<h1>heading</h1>")]
// Fires without any user interaction once the image fails to load
#[case::event_handler_on_image(
    "![x](https://example.com/x.png){\x0Conerror=\"alert(1)\"}",
    "<p><img src=\"https://example.com/x.png\" alt=\"x\" /></p>"
)]
// The injected href precedes the legitimate one, and HTML5 keeps the first
// of a duplicate pair - so leaving it in place would hand the browser the
// javascript: URI
#[case::unsafe_link(
    "[click](https://example.com){\x0Chref=\"javascript:alert(1)\"}",
    "<p><a href=\"https://example.com\">click</a></p>"
)]
// The byte is interior to the match here, so only the trim of the parsed
// name catches it
#[case::unsafe_link_trailing_byte(
    "[click](https://example.com){href\x0C=\"javascript:alert(1)\"}",
    "<p><a href=\"https://example.com\">click</a></p>"
)]
// Already covered by the default trim charlist; guards against a narrowed
// fix
#[case::vertical_tab_is_still_stripped("hello {\x0Bonclick=\"alert(1)\"}", "<p>hello</p>")]
fn testObfuscatedAttributeNamesAreFiltered(#[case] markdown: &str, #[case] expected: &str) {
    let actual = convert(&converter(), markdown);

    assert_eq!(trim(&actual), expected);
}

#[test]
fn testWellFormedAttributeNamesStillWork() {
    let actual = convert(
        &converter(),
        r#"hello {#one .two data-x="3" aria-label="four" xml:lang="en"}"#,
    );

    assert_eq!(
        trim(&actual),
        r#"<p class="two" id="one" data-x="3" aria-label="four" xml:lang="en">hello</p>"#
    );
}
