//! Upstream: league/commonmark tests/unit/Extension/TaskList/TaskListItemMarkerTest.php

use php2rs_league_commonmark::extension::task_list::TaskListItemMarker;

#[test]
fn testIt() {
    let mut marker = TaskListItemMarker::new(true);
    assert!(marker.is_checked());

    marker.set_checked(false);
    assert!(!marker.is_checked());
}
