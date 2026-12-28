//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Node/Block/ListBlockTest.php

use php2rs_league_commonmark::extension::common_mark::node::block::{
    ListBlock, ListData, TYPE_ORDERED,
};

/// Stands in for `createMock(ListData::class)`: list data with values that
/// no default has.
fn list_data() -> ListData {
    ListData {
        start: Some(7),
        padding: 3,
        r#type: TYPE_ORDERED.to_owned(),
        delimiter: Some(")".to_owned()),
        bullet_char: None,
        marker_offset: 1,
    }
}

#[test]
fn testConstructorAndGetListData() {
    let list_data = list_data();
    let list_block = ListBlock::node(list_data.clone());

    assert_eq!(
        list_block.downcast::<ListBlock>().unwrap().list_data,
        list_data
    );
}

#[test]
fn testSetTight() {
    let list_block = ListBlock::node(list_data());

    list_block.downcast_mut::<ListBlock>().unwrap().tight = true;
    assert!(list_block.downcast::<ListBlock>().unwrap().tight);

    list_block.downcast_mut::<ListBlock>().unwrap().tight = false;
    assert!(!list_block.downcast::<ListBlock>().unwrap().tight);
}
