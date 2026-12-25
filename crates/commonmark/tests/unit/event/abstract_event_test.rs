//! Upstream: league/commonmark tests/unit/Event/AbstractEventTest.php

use php2rs_league_commonmark::event::Propagation;

/// `AbstractEvent`'s propagation flag (upstream's `FakeEvent` adds
/// nothing to it).
#[test]
fn testStopPropagation() {
    let mut event = Propagation::default();
    assert!(!event.is_stopped());
    event.stop();
    assert!(event.is_stopped());
}
