//! Upstream: league/commonmark tests/unit/Extension/Table/TableSectionTest.php

use php2rs_league_commonmark::extension::table::TableSection;
use php2rs_league_commonmark::extension::table::node::{TYPE_BODY, TYPE_HEAD};

#[test]
fn testIsHeadAndIsBody() {
    let head = TableSection::new(TYPE_HEAD);
    assert!(head.is_head());
    assert!(!head.is_body());

    let body = TableSection::new(TYPE_BODY);
    assert!(!body.is_head());
    assert!(body.is_body());
}
