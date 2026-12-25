//! Upstream: league/commonmark tests/unit/Reference/ReferenceParserTest.php

use php2rs_league_commonmark::reference::ReferenceParser;

/// `parse()` of each line.
fn parser(lines: &[&str]) -> ReferenceParser {
    let mut parser = ReferenceParser::default();
    for line in lines {
        parser.parse(line).unwrap();
    }
    parser
}

#[test]
fn testUnclosedTitleIsNotUsed() {
    let mut parser = parser(&["[foo]: /url", "\"unclosed"]);
    let references = parser.get_references();

    assert_eq!(references.len(), 1);
    assert_eq!(references[0].get_label(), "foo");
    assert_eq!(references[0].get_destination(), "/url");
    assert_eq!(references[0].get_title(), "");
    assert_eq!(parser.get_paragraph_content(), "\"unclosed");
}

#[test]
fn testTitleFollowedByOtherTextIsNotUsed() {
    let mut parser = parser(&["[foo]: /url", "\"title\" ok"]);
    let references = parser.get_references();

    assert_eq!(references.len(), 1);
    assert_eq!(references[0].get_title(), "");
    assert_eq!(parser.get_paragraph_content(), "\"title\" ok");
}

#[test]
fn testParenthesizedTitleCannotContainUnescapedOpeningParen() {
    let mut parser = parser(&["[foo]: /url", "(foo(bar)"]);
    let references = parser.get_references();

    assert_eq!(references.len(), 1);
    assert_eq!(references[0].get_title(), "");
    assert_eq!(parser.get_paragraph_content(), "(foo(bar)");
}

#[test]
fn testGettingReferencesKeepsATitleThatIsStillOpen() {
    let mut parser = parser(&["[first]: /one \"good\"", "[second]: /two \"multi"]);
    assert_eq!(parser.get_references().len(), 1);

    parser.parse("line\"").unwrap();
    let references = parser.get_references();

    assert_eq!(references.len(), 2);
    assert_eq!(references[1].get_label(), "second");
    assert_eq!(references[1].get_title(), "multi\nline");
    assert_eq!(parser.get_paragraph_content(), "");
}

#[test]
fn testTextAfterDestinationOnSameLineIsNotADefinition() {
    let mut parser = parser(&["[foo]: /url [bar]: /other"]);

    assert_eq!(parser.get_references().len(), 0);
    assert_eq!(parser.get_paragraph_content(), "[foo]: /url [bar]: /other");
}

#[test]
fn testDefinitionAfterParagraphTextRemainsLiteral() {
    let mut parser = parser(&["Привет", "[foo]: /url"]);

    assert_eq!(parser.get_references().len(), 0);
    assert_eq!(parser.get_paragraph_content(), "Привет\n[foo]: /url");
}

#[test]
fn testEmptyLineBeforeIndentedMultilineDefinition() {
    let mut parser = parser(&["", " \t[foo]:", "/url", "\"title\""]);
    let references = parser.get_references();

    assert_eq!(references.len(), 1);
    assert_eq!(references[0].get_destination(), "/url");
    assert_eq!(references[0].get_title(), "title");
    assert_eq!(parser.get_paragraph_content(), "");
}
