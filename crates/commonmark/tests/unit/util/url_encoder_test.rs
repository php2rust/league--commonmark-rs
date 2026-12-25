//! Upstream: league/commonmark tests/unit/Util/UrlEncoderTest.php

use php2rs_league_commonmark::util::url_encoder;
use rstest::rstest;

use crate::support::assert_error;

#[rstest]
#[case("(foo)", "(foo)")]
#[case("/my uri", "/my%20uri")]
#[case("`", "%60")]
#[case("~", "~")]
#[case("!", "!")]
#[case("@", "@")]
#[case("#", "#")]
#[case("$", "$")]
#[case("%", "%25")]
#[case("^", "%5E")]
#[case("&", "&")]
#[case("*", "*")]
#[case("(", "(")]
#[case(")", ")")]
#[case("-", "-")]
#[case("_", "_")]
#[case("=", "=")]
#[case("+", "+")]
#[case("{", "%7B")]
#[case("}", "%7D")]
#[case("[", "%5B")]
#[case("]", "%5D")]
#[case("\\", "%5C")]
#[case("|", "%7C")]
#[case(";", ";")]
#[case("'", "'")]
#[case(":", ":")]
#[case("\"", "%22")]
#[case(",", ",")]
#[case(".", ".")]
#[case("/", "/")]
#[case("<", "%3C")]
#[case(">", "%3E")]
#[case("?", "?")]
#[case("%21", "%21")]
#[case("%23", "%23")]
#[case("%24", "%24")]
#[case("%26", "%26")]
#[case("%27", "%27")]
#[case("%2A", "%2A")]
#[case("%2B", "%2B")]
#[case("%2C", "%2C")]
#[case("%2D", "%2D")]
#[case("%2E", "%2E")]
#[case("%2F", "%2F")]
#[case("%3A", "%3A")]
#[case("%3B", "%3B")]
#[case("%3D", "%3D")]
#[case("%3F", "%3F")]
#[case("%40", "%40")]
#[case("%5F", "%5F")]
#[case("%7E", "%7E")]
#[case("%ED", "%ED")]
#[case("java%0ascript:alert(\"XSS\")", "java%0ascript:alert(%22XSS%22)")]
#[case("java%0Ascript:alert(\"XSS\")", "java%0Ascript:alert(%22XSS%22)")]
#[case("java\nscript:alert('XSS')", "java%0Ascript:alert('XSS')")]
#[case(
    "javascript&amp;colon;alert%28&#039;XSS&#039;%29",
    "javascript&amp;colon;alert%28&#039;XSS&#039;%29"
)]
#[case(
    "https://en.wikipedia.org/wiki/Markdown#CommonMark",
    "https://en.wikipedia.org/wiki/Markdown#CommonMark"
)]
#[case(
    "https://img.shields.io/badge/help-%23hoaproject-ff0066.svg",
    "https://img.shields.io/badge/help-%23hoaproject-ff0066.svg"
)]
#[case(
    "http://example.com/a%62%63%2fd%3Fe",
    "http://example.com/a%62%63%2fd%3Fe"
)]
#[case(
    "http://ko.wikipedia.org/wiki/위키백과:대문",
    "http://ko.wikipedia.org/wiki/%EC%9C%84%ED%82%A4%EB%B0%B1%EA%B3%BC:%EB%8C%80%EB%AC%B8"
)]
#[case(
    "http://ko.wikipedia.org/wiki/%EC%9C%84%ED%82%A4%EB%B0%B1%EA%B3%BC:%EB%8C%80%EB%AC%B8",
    "http://ko.wikipedia.org/wiki/%EC%9C%84%ED%82%A4%EB%B0%B1%EA%B3%BC:%EB%8C%80%EB%AC%B8"
)]
#[case(
    "http://ko.wikipedia.org/wiki/%EC%9C%84%ED%82%A4%EB%B0%B1%EA%B3%BC:%EB%8C%80%EB%AC%B8",
    "http://ko.wikipedia.org/wiki/%EC%9C%84%ED%82%A4%EB%B0%B1%EA%B3%BC:%EB%8C%80%EB%AC%B8"
)]
#[case(
    "http://www.inpec.gov.co/portal/page/portal/Inpec/Institucion/Estad%EDsticas/Estadisticas/Informes%20y%20Boletines%20Estad%EDsticos/1%20INFORME%20ENERO%202017.pdf",
    "http://www.inpec.gov.co/portal/page/portal/Inpec/Institucion/Estad%EDsticas/Estadisticas/Informes%20y%20Boletines%20Estad%EDsticos/1%20INFORME%20ENERO%202017.pdf"
)]
#[case(
    "https://www.example.com/stocks-rise-50%-today.html",
    "https://www.example.com/stocks-rise-50%25-today.html"
)]
#[case(
    "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAUAAAAFCAYAAACNbyblAAAAHElEQVQI12P4//8/w38GIAXDIBKE0DHxgljNBAAO9TXL0Y4OHwAAAABJRU5ErkJggg==",
    "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAUAAAAFCAYAAACNbyblAAAAHElEQVQI12P4//8/w38GIAXDIBKE0DHxgljNBAAO9TXL0Y4OHwAAAABJRU5ErkJggg=="
)]
#[case(
    "data:image/png;base64, iVBORw0KGgoAAAANSUhEUgAAAAUAAAAFCAYAAACNbyblAAAAHElEQVQI12P4//8/w38GIAXDIBKE0DHxgljNBAAO9TXL0Y4OHwAAAABJRU5ErkJggg==",
    "data:image/png;base64,%20iVBORw0KGgoAAAANSUhEUgAAAAUAAAAFCAYAAACNbyblAAAAHElEQVQI12P4//8/w38GIAXDIBKE0DHxgljNBAAO9TXL0Y4OHwAAAABJRU5ErkJggg=="
)]
fn testUnescapeAndEncode(#[case] input: &str, #[case] expected: &str) {
    assert_eq!(url_encoder::unescape_and_encode(input), expected);
}

#[test]
fn testInvalidUnicodeProducesAnException() {
    assert_error(
        url_encoder::unescape_and_encode_bytes(&[0xa5, 0xa5, 0xa5]),
        "League\\CommonMark\\Exception\\UnexpectedEncodingException",
        "",
    );
}
