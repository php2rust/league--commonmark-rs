//! Upstream: league/commonmark tests/unit/Extension/Table/TableCellTest.php

use php2rs_league_commonmark::extension::table::TableCell;
use php2rs_league_commonmark::extension::table::node::{
    ALIGN_CENTER, ALIGN_LEFT, ALIGN_RIGHT, TYPE_DATA, TYPE_HEADER,
};

#[test]
fn testDefaultType() {
    assert_eq!(TableCell::default().get_type(), TYPE_DATA);
}

#[test]
fn testTypeConstructorArgument() {
    assert_eq!(TableCell::new(TYPE_HEADER, None).get_type(), TYPE_HEADER);
    assert_eq!(TableCell::new(TYPE_DATA, None).get_type(), TYPE_DATA);
}

#[test]
fn testSetType() {
    let mut cell = TableCell::new(TYPE_HEADER, None);
    cell.set_type(TYPE_DATA);

    assert_eq!(cell.get_type(), TYPE_DATA);
}

#[test]
fn testDefaultAlign() {
    assert_eq!(TableCell::default().get_align(), None);
}

#[test]
fn testAlignConstructorArgument() {
    assert_eq!(TableCell::new(TYPE_DATA, None).get_align(), None);
    assert_eq!(
        TableCell::new(TYPE_DATA, Some(ALIGN_LEFT)).get_align(),
        Some(ALIGN_LEFT)
    );
    assert_eq!(
        TableCell::new(TYPE_DATA, Some(ALIGN_CENTER)).get_align(),
        Some(ALIGN_CENTER)
    );
    assert_eq!(
        TableCell::new(TYPE_DATA, Some(ALIGN_RIGHT)).get_align(),
        Some(ALIGN_RIGHT)
    );
}

#[test]
fn testSetAlign() {
    let mut cell = TableCell::default();
    cell.set_align(Some(ALIGN_CENTER));

    assert_eq!(cell.get_align(), Some(ALIGN_CENTER));
}
