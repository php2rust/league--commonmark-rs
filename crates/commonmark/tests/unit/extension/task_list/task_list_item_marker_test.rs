//! Upstream: league/commonmark tests/unit/Extension/TaskList/TaskListItemMarkerTest.php

use commonmark::extension::task_list::TaskListItemMarker;

#[test]
fn testIt() {
    let mut marker = TaskListItemMarker::new(true);
    assert!(marker.is_checked());

    marker.set_checked(false);
    assert!(!marker.is_checked());
}
