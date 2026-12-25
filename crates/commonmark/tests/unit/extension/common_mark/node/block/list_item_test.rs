//! Upstream: league/commonmark tests/unit/Extension/CommonMark/Node/Block/ListItemTest.php

use php2rs_league_commonmark::extension::common_mark::node::block::{
    ListData, ListItem, TYPE_BULLET,
};

#[test]
fn testConstructorAndGetListData() {
    // Stands in for `createMock(ListData::class)`.
    let list_data = ListData {
        padding: 2,
        r#type: TYPE_BULLET.to_owned(),
        bullet_char: Some("*".to_owned()),
        ..ListData::default()
    };
    let list_block = ListItem::node(list_data.clone());

    assert_eq!(
        list_block.downcast::<ListItem>().unwrap().list_data,
        list_data
    );
}
