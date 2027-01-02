//! Upstream: league/commonmark tests/unit/Util/RegexHelperTest.php

use php2rs_league_commonmark::extension::common_mark::node::block::html_block;
use php2rs_league_commonmark::util::preg;
use php2rs_league_commonmark::util::regex_helper::{self as regex_helper, *};
use rstest::rstest;

use crate::support::assert_error;

/// `assertRegexMatches()` / `assertRegexDoesNotMatch()` on
/// `'/^' . $partial . '$/'` for each subject: the subjects whose result
/// differs from the expected one.
fn mismatches(partial: &str, subjects: &[(&str, bool)]) -> Vec<String> {
    let regex = format!("/^{partial}$/");
    subjects
        .iter()
        .filter(|(subject, expected)| regex_helper::matches(&regex, subject).unwrap() != *expected)
        .map(|(subject, _)| (*subject).to_owned())
        .collect()
}

#[test]
fn testEscapable() {
    assert_eq!(
        mismatches(
            PARTIAL_ESCAPABLE,
            &[
                ("&", true),
                ("/", true),
                ("\\", true),
                ("(", true),
                (")", true)
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testEscapedChar() {
    assert_eq!(
        mismatches(
            PARTIAL_ESCAPED_CHAR,
            &[
                (r"\&", true),
                (r"\/", true),
                (r"\\", true),
                (r"\)", true),
                (r"\(", true)
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testInDoubleQuotes() {
    assert_eq!(
        mismatches(
            PARTIAL_IN_DOUBLE_QUOTES,
            &[(r#""\&""#, true), (r#""\/""#, true), (r#""\\""#, true)]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testInSingleQuotes() {
    assert_eq!(
        mismatches(
            PARTIAL_IN_SINGLE_QUOTES,
            &[(r"'\&'", true), (r"'\/'", true), (r"'\\'", true)]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testInParens() {
    assert_eq!(
        mismatches(
            PARTIAL_IN_PARENS,
            &[(r"(\&)", true), (r"(\/)", true), (r"(\\)", true)]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testRegChar() {
    assert_eq!(
        mismatches(
            PARTIAL_REG_CHAR,
            &[("a", true), ("A", true), ("!", true), (" ", false)]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testInParensNoSp() {
    assert_eq!(
        mismatches(
            PARTIAL_IN_PARENS_NOSP,
            &[("(a)", true), ("(A)", true), ("(!)", true), ("(a )", false)]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testTagname() {
    assert_eq!(
        mismatches(
            PARTIAL_TAGNAME,
            &[
                ("a", true),
                ("img", true),
                ("h1", true),
                ("Warning", true),
                ("11", false)
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testBlockTagName() {
    assert_eq!(
        mismatches(
            PARTIAL_BLOCKTAGNAME,
            &[
                ("p", true),
                ("div", true),
                ("h1", true),
                ("a", false),
                ("h7", false)
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testAttributeName() {
    assert_eq!(
        mismatches(
            PARTIAL_ATTRIBUTENAME,
            &[
                ("href", true),
                ("class", true),
                ("data-src", true),
                ("viewBox", true),
                ("-key", false)
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testUnquotedValue() {
    assert_eq!(
        mismatches(
            PARTIAL_UNQUOTEDVALUE,
            &[("foo", true), ("bar", true), ("\"baz\"", false)]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testSingleQuotedValue() {
    assert_eq!(
        mismatches(
            PARTIAL_SINGLEQUOTEDVALUE,
            &[("'foo'", true), ("'bar'", true), ("\"baz\"", false)]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testDoubleQuotedValue() {
    assert_eq!(
        mismatches(
            PARTIAL_DOUBLEQUOTEDVALUE,
            &[("\"foo\"", true), ("\"bar\"", true), ("'baz'", false)]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testAttributeValue() {
    assert_eq!(
        mismatches(
            PARTIAL_ATTRIBUTEVALUE,
            &[("foo", true), ("'bar'", true), ("\"baz\"", true)]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testAttributeValueSpec() {
    assert_eq!(
        mismatches(
            PARTIAL_ATTRIBUTEVALUESPEC,
            &[
                ("=foo", true),
                ("= foo", true),
                (" =foo", true),
                (" = foo", true),
                ("='bar'", true),
                ("= 'bar'", true),
                (" ='bar'", true),
                (" = 'bar'", true),
                ("=\"baz\"", true),
                ("= \"baz\"", true),
                (" =\"baz\"", true),
                (" = \"baz\"", true),
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testAttribute() {
    assert_eq!(
        mismatches(
            PARTIAL_ATTRIBUTE,
            &[
                (" disabled", true),
                (" disabled=\"disabled\"", true),
                (" href=\"http://www.google.com\"", true),
                ("disabled", false),
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testOpenTag() {
    assert_eq!(
        mismatches(
            PARTIAL_OPENTAG,
            &[
                ("<hr>", true),
                ("<a href=\"http://www.google.com\">", true),
                ("<img src=\"http://www.google.com/logo.png\" />", true),
                ("<svg viewBox=\"0 0 4 4\">", true),
                ("<Warning>", true),
                ("<a HREF=\"http://www.google.com\">", true),
                ("</p>", false),
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testCloseTag() {
    assert_eq!(
        mismatches(
            PARTIAL_CLOSETAG,
            &[
                ("</p>", true),
                ("</a>", true),
                ("</Warning>", true),
                ("<hr>", false),
                ("<img src=\"http://www.google.com/logo.png\" />", false),
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testOpenBlockTag() {
    assert_eq!(
        mismatches(
            PARTIAL_OPENBLOCKTAG,
            &[
                ("<body>", true),
                ("<hr>", true),
                ("<hr />", true),
                ("<p id=\"foo\" class=\"bar\">", true),
                ("<a href=\"http://www.google.com\">", false),
                ("</p>", false),
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testCloseBlockTag() {
    assert_eq!(
        mismatches(
            PARTIAL_CLOSEBLOCKTAG,
            &[
                ("</body>", true),
                ("</p>", true),
                ("</a>", false),
                ("<br>", false)
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testHtmlComment() {
    assert_eq!(
        mismatches(
            PARTIAL_HTMLCOMMENT,
            &[
                ("<!---->", true),
                ("<!-- -->", true),
                ("<!-- HELLO WORLD -->", true),
                ("<!-->", true),
                ("<!--->", true),
                ("<!->", false),
                ("<!- ->", false),
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testProcessingInstruction() {
    assert_eq!(
        mismatches(
            PARTIAL_PROCESSINGINSTRUCTION,
            &[
                ("<?PITarget PIContent?>", true),
                (
                    "<?xml-stylesheet type=\"text/xsl\" href=\"style.xsl\"?>",
                    true
                ),
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testDeclaration() {
    assert_eq!(
        mismatches(
            PARTIAL_DECLARATION,
            &[
                ("<!DOCTYPE html>", true),
                (
                    "<!DOCTYPE HTML PUBLIC \"-//W3C//DTD HTML 4.01//EN\" \"http://www.w3.org/TR/html4/strict.dtd\">",
                    true
                ),
                (
                    "<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.0 Transitional//EN\" \"http://www.w3.org/TR/xhtml1/DTD/xhtml1-transitional.dtd\">",
                    true
                ),
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testCDATA() {
    assert_eq!(
        mismatches(
            PARTIAL_CDATA,
            &[
                ("<![CDATA[<sender>John Smith</sender>]]>", true),
                ("<![CDATA[]]]]><![CDATA[>]]>", true)
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testHtmlTag() {
    assert_eq!(
        mismatches(
            PARTIAL_HTMLTAG,
            &[
                ("<body id=\"main\">", true),
                ("</p>", true),
                ("<!-- HELLO WORLD -->", true),
                (
                    "<?xml-stylesheet type=\"text/xsl\" href=\"style.xsl\"?>",
                    true
                ),
                ("<!DOCTYPE html>", true),
                ("<![CDATA[<sender>John Smith</sender>]]>", true),
                ("<![cdata[<sender>John Smith</sender>]]>", false),
            ]
        ),
        Vec::<String>::new()
    );
}

#[test]
fn testHtmlBlockOpen() {
    assert_eq!(
        mismatches(PARTIAL_HTMLBLOCKOPEN, &[("<h1>", true), ("</p>", true)]),
        Vec::<String>::new()
    );
}

#[test]
fn testLinkTitle() {
    assert_eq!(
        mismatches(PARTIAL_HTMLBLOCKOPEN, &[("<h1>", true), ("</p>", true)]),
        Vec::<String>::new()
    );
}

#[rstest]
#[case::escaped_characters(r"foo(and\(bar\))", "foo(and(bar))")]
#[case::character_that_cannot_be_escaped(r"\a", r"\a")]
#[case::entities("&copy; &#42; &#x2A;", "© * *")]
#[case::escaped_entity(r"\&copy; \&#42;", "&copy; &#42;")]
#[case::entity_with_an_escaped_semicolon(r"&copy\;", "&copy;")]
#[case::entity_after_an_escaped_backslash(r"\\&copy;", r"\©")]
#[case::escaped_character_written_as_an_entity("&#92;*", r"\*")]
fn testUnescape(#[case] input: &str, #[case] expected: &str) {
    assert_eq!(unescape(input).unwrap(), expected);
}

#[test]
fn testUnicodeWhitespaceCharacter() {
    let matches = |character: &str| {
        preg::find(REGEX_UNICODE_WHITESPACE_CHAR, character, 0)
            .unwrap()
            .is_some()
    };

    for character in [
        " ", "\t", "\n", "\u{c}", "\r", "\u{a0}", "\u{1680}", "\u{2003}", "\u{202f}", "\u{3000}",
    ] {
        assert!(matches(character), "{character:?}");
    }

    for character in [
        "a", "a ", "\u{b}", "\u{85}", "\u{200b}", "\u{2028}", "\u{2029}",
    ] {
        assert!(!matches(character), "{character:?}");
    }
}

#[test]
fn testIsEscapable() {
    assert_eq!(
        [is_escapable(""), is_escapable("A"), is_escapable("\\")],
        [false, false, true]
    );
}

#[test]
fn testIsWhitespace() {
    let results = ["", "A", " ", "\t", "\n", "\r"].map(is_whitespace);
    assert_eq!(results, [false, false, true, true, true, true]);
}

#[rstest]
#[case("/ /", "foo bar", None, 3)]
#[case("/ /", "foo bar", Some(0), 3)]
#[case("/ /", "foo bar", Some(1), 3)]
#[case("/ /", "это тест", None, 3)]
#[case("/ /", "это тест", Some(0), 3)]
#[case("/ /", "это тест", Some(1), 3)]
fn testMatchAt(
    #[case] regex: &str,
    #[case] string: &str,
    #[case] offset: Option<i64>,
    #[case] expected: i64,
) {
    assert_eq!(
        match_at(regex, string, offset.unwrap_or(0)).unwrap(),
        Some(expected)
    );
}

#[rstest]
#[case("/^bar/", "foobar", 0, None)]
#[case("/^bar/", "foobar", 3, Some(&["bar"][..]))]
#[case("/^(bar)/", "foobar", 3, Some(&["bar", "bar"][..]))]
#[case("/^b(.+)/", "foobar", 3, Some(&["bar", "ar"][..]))]
#[case(
    "/(quick|brown|lazy) (fox|dog)/",
    "The quick brown fox jumps over the lazy dog",
    0,
    Some(&["brown fox", "brown", "fox"][..])
)]
fn testMatchFirst(
    #[case] pattern: &str,
    #[case] subject: &str,
    #[case] offset: usize,
    #[case] expected: Option<&[&str]>,
) {
    let result = match_first(pattern, subject, offset).unwrap();
    assert_eq!(
        result.as_deref(),
        expected
            .map(|e| e.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
            .as_deref()
    );
}

#[rstest]
#[case(html_block::TYPE_1_CODE_CONTAINER)]
#[case(html_block::TYPE_2_COMMENT)]
#[case(html_block::TYPE_3)]
#[case(html_block::TYPE_4)]
#[case(html_block::TYPE_5_CDATA)]
#[case(html_block::TYPE_6_BLOCK_ELEMENT)]
#[case(html_block::TYPE_7_MISC_ELEMENT)]
fn testValidHtmlBlockOpenRegex(#[case] r#type: i64) {
    assert_ne!(get_html_block_open_regex(r#type).unwrap(), "");
}

#[test]
fn testInvalidHtmlBlockOpenRegex() {
    assert_error(
        get_html_block_open_regex(8),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}

/// Upstream calls `getHtmlBlockOpenRegex()` here too.
#[rstest]
#[case(html_block::TYPE_1_CODE_CONTAINER)]
#[case(html_block::TYPE_2_COMMENT)]
#[case(html_block::TYPE_3)]
#[case(html_block::TYPE_4)]
#[case(html_block::TYPE_5_CDATA)]
fn testValidHtmlBlockCloseRegex(#[case] r#type: i64) {
    assert_ne!(get_html_block_open_regex(r#type).unwrap(), "");
}

#[rstest]
#[case(html_block::TYPE_6_BLOCK_ELEMENT)]
#[case(html_block::TYPE_7_MISC_ELEMENT)]
#[case(8)]
fn testInvalidHtmlBlockCloseRegex(#[case] r#type: i64) {
    assert_error(
        get_html_block_close_regex(r#type),
        "League\\CommonMark\\Exception\\InvalidArgumentException",
        "",
    );
}

#[rstest]
#[case("javascript:alert(1)", true)]
#[case("JAVASCRIPT:alert(1)", true)]
#[case("vbscript:msgbox(1)", true)]
#[case("file:///etc/passwd", true)]
#[case("data:text/html,<script>alert(1)</script>", true)]
#[case("data:image/svg+xml,<svg onload=alert(1)>", true)]
#[case("data:image/png;base64,iVBORw0KGgo=", false)]
#[case("data:image/gif;base64,R0lGODlhAQABAAAAACw=", false)]
#[case("data:image/jpeg;base64,/9j/4AAQSkZJRg==", false)]
#[case("data:image/webp;base64,UklGRg==", false)]
#[case("DATA:IMAGE/PNG;BASE64,iVBORw0KGgo=", false)]
#[case("data:image/png,%89PNG", false)]
#[case("data:image/png;charset=utf-8;base64,iVBORw0KGgo=", false)]
#[case("data:image/png;base64, iVBORw0K Ggo=", false)]
#[case("data:image/png+xml,<svg onload=alert(1)>", true)]
#[case("data:image/gif+xml,<svg onload=alert(1)>", true)]
#[case("data:image/jpeg+xml,<svg onload=alert(1)>", true)]
#[case("data:image/webp+xml,<svg onload=alert(1)>", true)]
#[case("DATA:IMAGE/PNG+XML;base64,PHN2Zz4=", true)]
#[case("data:image/png\t+xml,<svg onload=alert(1)>", true)]
#[case("data:image/png%2Bxml,<svg onload=alert(1)>", true)]
#[case("data:image/pngx,foo", true)]
#[case("data:image/png/../svg+xml,<svg onload=alert(1)>", true)]
#[case("data:image/png svg+xml,<svg onload=alert(1)>", true)]
#[case("data:image/png\u{b}svg+xml,<svg onload=alert(1)>", true)]
#[case("data:image/png", true)]
#[case("https://example.com/view?src=data:image/png", false)]
#[case("https://example.com/download?to=file:report", false)]
#[case("https://example.com/wiki/vbscript:_basics", false)]
#[case("https://example.com/ok", false)]
#[case("java\tscript:alert(1)", true)]
#[case("java\nscript:alert(1)", true)]
#[case("java\rscript:alert(1)", true)]
#[case("j\ta\tv\ta\ts\tc\tr\ti\tp\tt:alert(1)", true)]
#[case("JAVA\tSCRIPT:alert(1)", true)]
#[case("vb\tscript:msgbox(1)", true)]
#[case("fi\tle:///etc/passwd", true)]
#[case("da\tta:text/html,<script>alert(1)</script>", true)]
#[case("\x01javascript:alert(1)", true)]
#[case("\x00javascript:alert(1)", true)]
#[case(" javascript:alert(1)", true)]
#[case("\t\njavascript:alert(1)", true)]
#[case("da\tta:image/png;base64,iVBORw0KGgo=", false)]
#[case("\x01data:image/png;base64,iVBORw0KGgo=", false)]
#[case("https://example.com/view?src=java\tscript:alert(1)", false)]
#[case("./java\tscript:alert(1)", false)]
#[case("not-javascript:alert(1)", false)]
fn testIsLinkPotentiallyUnsafe(#[case] url: &str, #[case] expected: bool) {
    assert_eq!(is_link_potentially_unsafe(url).unwrap(), expected);
}

#[test]
fn testAnchoredConstantsKeepTheirHistoricalValues() {
    assert_eq!(
        (PARTIAL_LINK_TITLE, REGEX_LINK_DESTINATION_BRACES),
        (
            r##"^(?:"(\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]|[^"\x00])*+"|'(\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]|[^'\x00])*+'|\((\\[!"#$%&'()*+,.\/:;<=>?@[\\\]^_`{|}~-]|[^()\x00])*+\))"##,
            r"/^(?:<(?:[^<>\n\\\x00]|\\.)*>)/"
        )
    );
}
