//! Upstream: league/commonmark tests/unit/Extension/Table/TableParserTest.php

use php2rs_league_commonmark::extension::table::TableParser;

#[test]
fn testSplitPreservesEmptyCellsAndOptionalOuterPipes() {
    assert_eq!(TableParser::split("|"), Vec::<String>::new());
    assert_eq!(TableParser::split(" ||α||| "), ["", "α", "", ""]);
    assert_eq!(TableParser::split("one||two"), ["one", "", "two"]);
}

#[test]
fn testOnlyTheLastBackslashEscapesThePipe() {
    assert_eq!(
        TableParser::split(r"|a\|b\|c|d\\|e|\|"),
        ["a|b|c", r"d\|e", "|"]
    );
    assert_eq!(TableParser::split(r"λ\||中\"), ["λ|", r"中\"]);
}
