//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Node/Block/FencedCodeTest.php

use php2rs_league_commonmark::extension::common_mark::node::block::FencedCode;

#[test]
fn testConstructorAndGetters() {
    let fenced_code = FencedCode::new(3, "~", 4);

    assert_eq!(fenced_code.length, 3);
    assert_eq!(fenced_code.char, "~");
    assert_eq!(fenced_code.offset, 4);
}

#[test]
fn testSetChar() {
    let mut fenced_code = FencedCode::new(3, "~", 4);

    "`".clone_into(&mut fenced_code.char);
    assert_eq!(fenced_code.char, "`");
}

#[test]
fn testSetLength() {
    let mut fenced_code = FencedCode::new(3, "~", 4);

    fenced_code.length = 4;
    assert_eq!(fenced_code.length, 4);
}

#[test]
fn testSetOffset() {
    let mut fenced_code = FencedCode::new(3, "~", 4);

    fenced_code.offset = 6;
    assert_eq!(fenced_code.offset, 6);
}

#[test]
fn testGetAndSetInfo() {
    let mut fenced_code = FencedCode::new(3, "~", 4);
    fenced_code.info = Some("ruby startline=3".to_owned());

    assert_eq!(fenced_code.info.as_deref(), Some("ruby startline=3"));
    assert_eq!(fenced_code.get_info_words(), ["ruby", "startline=3"]);
}
