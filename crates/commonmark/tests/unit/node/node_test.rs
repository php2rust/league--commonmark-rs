//! Upstream: league/commonmark tests/unit/Node/NodeTest.php

use std::array;

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::node::Node;

use super::simple_node::{SimpleNode, set_value, value};

/// `assertSame($expected, $actual)` for optional nodes.
#[track_caller]
fn assert_same(expected: Option<&Node>, actual: Option<Node>) {
    match (expected, actual) {
        (None, None) => {}
        (Some(e), Some(a)) => assert!(e.ptr_eq(&a), "not the same node"),
        (e, a) => panic!("expected {e:?}, got {a:?}"),
    }
}

#[test]
fn testInsertBeforeElementWhichDoesNotHaveAPreviousOne() {
    let root = SimpleNode::node();
    let target_node = SimpleNode::node();
    root.append_child(&target_node).unwrap();
    let new_node = SimpleNode::node();
    target_node.insert_before(&new_node).unwrap();

    assert_same(None, new_node.previous());
    assert_same(Some(&target_node), new_node.next());
    assert_same(Some(&new_node), target_node.previous());
}

#[test]
fn testInsertBeforeElementWhichAlreadyHasPrevious() {
    let root = SimpleNode::node();
    let first_node = SimpleNode::node();
    root.append_child(&first_node).unwrap();
    let target_node = SimpleNode::node();
    root.append_child(&target_node).unwrap();
    let new_node = SimpleNode::node();
    target_node.insert_before(&new_node).unwrap();

    assert_same(Some(&first_node), new_node.previous());
    assert_same(Some(&target_node), new_node.next());
    assert_same(Some(&new_node), target_node.previous());
}

#[test]
fn testPrependChildToChildlessParent() {
    let root = SimpleNode::node();
    let new_node = SimpleNode::node();
    root.prepend_child(&new_node).unwrap();

    assert_same(Some(&new_node), root.first_child());
    assert_same(Some(&root), new_node.parent());
    assert_same(None, new_node.previous());
}

#[test]
fn testPrependChildToParentWhichAlreadyHasChildren() {
    let root = SimpleNode::node();
    let existing_child = SimpleNode::node();
    root.prepend_child(&existing_child).unwrap();
    assert_same(Some(&existing_child), root.first_child());

    let new_node = SimpleNode::node();
    root.prepend_child(&new_node).unwrap();

    assert_eq!(root.children().len(), 2);
    assert_same(Some(&new_node), root.first_child());
    assert_same(Some(&root), new_node.parent());
    assert_same(None, new_node.previous());
    assert_same(Some(&existing_child), new_node.next());
    assert_same(Some(&new_node), existing_child.previous());
}

#[test]
fn testDetachChildren() {
    let root = SimpleNode::node();
    let child1 = SimpleNode::node();
    root.append_child(&child1).unwrap();
    let child2 = SimpleNode::node();
    root.append_child(&child2).unwrap();

    root.detach_children();

    assert_eq!(root.children().len(), 0);
    assert_same(None, root.first_child());
    assert_same(None, root.last_child());
    assert_same(None, child1.parent());
    assert_same(None, child2.parent());
    assert_same(Some(&child2), child1.next());
    assert_same(Some(&child1), child2.previous());
}

#[test]
fn testReplaceChildren() {
    let root = SimpleNode::node();
    let old_child = SimpleNode::node();
    root.append_child(&old_child).unwrap();

    let new_child1 = SimpleNode::node();
    let new_child2 = SimpleNode::node();
    root.replace_children([new_child1.clone(), new_child2.clone()])
        .unwrap();

    assert_eq!(root.children().len(), 2);
    assert_same(Some(&new_child1), root.first_child());
    assert_same(Some(&new_child2), root.last_child());
    assert_same(Some(&root), new_child1.parent());
    assert_same(Some(&root), new_child2.parent());
    assert_same(None, old_child.parent());
}

#[test]
fn testInsertAfterWithParent() {
    let root = SimpleNode::node();
    let child1 = SimpleNode::node();
    root.append_child(&child1).unwrap();
    let child2 = SimpleNode::node();
    root.append_child(&child2).unwrap();

    let other_root = SimpleNode::node();
    let child3 = SimpleNode::node();
    other_root.append_child(&child3).unwrap();
    let child4 = SimpleNode::node();
    other_root.append_child(&child4).unwrap();

    child1.insert_after(&child3).unwrap();

    assert_eq!(root.children().len(), 3);
    assert_eq!(other_root.children().len(), 1);
    assert_same(Some(&child1), root.first_child());
    assert_same(Some(&child2), root.last_child());
    assert_same(Some(&root), child2.parent());
}

#[test]
fn testInsertAfterWithoutParent() {
    let node1 = SimpleNode::node();
    let node2 = SimpleNode::node();
    node1.insert_after(&node2).unwrap();

    assert_same(Some(&node2), node1.next());
    assert_same(Some(&node1), node2.previous());
}

#[test]
fn testInsertBeforeWithParent() {
    let root = SimpleNode::node();
    let children: Vec<Node> = (0..3).map(|_| SimpleNode::node()).collect();
    for child in &children {
        root.append_child(child).unwrap();
    }

    let other_root = SimpleNode::node();
    let child4 = SimpleNode::node();
    other_root.append_child(&child4).unwrap();
    let child5 = SimpleNode::node();
    other_root.append_child(&child5).unwrap();

    children[1].insert_before(&child4).unwrap();

    let actual = root.children();
    assert_eq!(actual.len(), 4);
    assert_eq!(other_root.children().len(), 1);
    let expected = [&children[0], &child4, &children[1], &children[2]];
    assert!(expected.iter().zip(&actual).all(|(e, a)| e.ptr_eq(a)));
    assert_same(Some(&root), child4.parent());
}

#[test]
fn testInsertBeforeWithoutParent() {
    let node1 = SimpleNode::node();
    let node2 = SimpleNode::node();
    node1.insert_before(&node2).unwrap();

    assert_same(Some(&node1), node2.next());
    assert_same(Some(&node2), node1.previous());
}

#[test]
fn testClone() {
    // Build our intial AST
    let root = SimpleNode::node();
    let child1 = SimpleNode::node();
    root.append_child(&child1).unwrap();
    root.append_child(&SimpleNode::node()).unwrap();
    child1.append_child(&SimpleNode::node()).unwrap();
    let grand_child2 = SimpleNode::node();
    child1.append_child(&grand_child2).unwrap();
    grand_child2.append_child(&SimpleNode::node()).unwrap();

    // Set values on each node to indicate they are originals
    for event in root.walker() {
        set_value(event.get_node(), "original");
    }

    // Clone one of the children
    let clone_of_child1 = child1.deep_clone();

    // Set values throught the cloned node to indicate they are clones
    for event in clone_of_child1.walker() {
        set_value(event.get_node(), "cloned");
    }

    // Now check the original to ensure nothing changed there
    let values: Vec<String> = root.walker().map(|e| value(e.get_node())).collect();
    assert!(values.iter().all(|v| v == "original"), "{values:?}");
}

#[test]
fn testCloneLeavesTheOriginalChildrenAttached() {
    let root = SimpleNode::node();
    let child = SimpleNode::node();
    root.append_child(&child).unwrap();
    let grand_child1 = SimpleNode::node();
    child.append_child(&grand_child1).unwrap();
    let grand_child2 = SimpleNode::node();
    child.append_child(&grand_child2).unwrap();

    let copy = child.deep_clone();

    // The original keeps its children, which still point back to it
    assert_same(Some(&root), child.parent());
    assert_same(Some(&child), grand_child1.parent());
    assert_same(Some(&child), grand_child2.parent());

    // The copy has its own children, which point back to the copy
    let copied_children = copy.children();
    assert_same(None, copy.parent());
    assert_eq!(copied_children.len(), 2);
    assert!(!grand_child1.ptr_eq(&copied_children[0]));
    assert!(!grand_child2.ptr_eq(&copied_children[1]));
    assert_same(Some(&copy), copied_children[0].parent());
    assert_same(Some(&copy), copied_children[1].parent());
}

#[test]
fn testCloneGivesEveryNodeInTheSubtreeItsOwnData() {
    let node = SimpleNode::node();
    let child = SimpleNode::node();
    node.append_child(&child).unwrap();
    node.data_mut()
        .set("attributes/class", Value::from("original"))
        .unwrap();
    child
        .data_mut()
        .set("attributes/class", Value::from("original-child"))
        .unwrap();

    let copy = node.deep_clone();
    copy.data_mut()
        .set("attributes/class", Value::from("copy"))
        .unwrap();
    let copy_child = copy.first_child().unwrap();
    copy_child
        .data_mut()
        .set("attributes/class", Value::from("copy-child"))
        .unwrap();

    let get = |n: &Node| n.data().get("attributes/class").unwrap();
    assert_eq!(
        [get(&node), get(&child), get(&copy), get(&copy_child)],
        [
            Value::from("original"),
            Value::from("original-child"),
            Value::from("copy"),
            Value::from("copy-child")
        ]
    );
}

/// `assertTreeIsConsistent($parent, $expectedChildren)`.
#[track_caller]
fn assert_tree_is_consistent(parent: &Node, expected_children: &[&Node]) {
    let children = parent.children();
    assert_eq!(children.len(), expected_children.len());
    assert_same(expected_children.first().copied(), parent.first_child());
    assert_same(expected_children.last().copied(), parent.last_child());

    for (i, &child) in expected_children.iter().enumerate() {
        assert!(children[i].ptr_eq(child), "not the same child {i}");
        assert_same(Some(parent), child.parent());
        let previous = i.checked_sub(1).map(|i| expected_children[i]);
        assert_same(previous, child.previous());
        assert_same(expected_children.get(i + 1).copied(), child.next());
    }
}

/// A root with `N` new children.
fn root_with_children<const N: usize>() -> (Node, [Node; N]) {
    let root = SimpleNode::node();
    let children = array::from_fn(|_| SimpleNode::node());
    for child in &children {
        root.append_child(child).unwrap();
    }
    (root, children)
}

#[test]
fn testAppendingTheLastChildAgainKeepsTheTree() {
    let (root, [child1, child2]) = root_with_children();

    root.append_child(&child2).unwrap();

    assert_tree_is_consistent(&root, &[&child1, &child2]);
}

#[test]
fn testPrependingTheFirstChildAgainKeepsTheTree() {
    let (root, [child1, child2]) = root_with_children();

    root.prepend_child(&child1).unwrap();

    assert_tree_is_consistent(&root, &[&child1, &child2]);
}

#[test]
fn testReAddingAnOnlyChildKeepsTheTree() {
    let (root, [child]) = root_with_children();

    root.append_child(&child).unwrap();
    assert_tree_is_consistent(&root, &[&child]);

    root.prepend_child(&child).unwrap();
    assert_tree_is_consistent(&root, &[&child]);
}

#[test]
fn testUsingANodeAsItsOwnSiblingKeepsTheTree() {
    let (root, [child1, child2, child3]) = root_with_children();

    child2.insert_after(&child2).unwrap();
    assert_tree_is_consistent(&root, &[&child1, &child2, &child3]);

    child2.insert_before(&child2).unwrap();
    assert_tree_is_consistent(&root, &[&child1, &child2, &child3]);

    child2.replace_with(&child2).unwrap();
    assert_tree_is_consistent(&root, &[&child1, &child2, &child3]);
}

#[test]
fn testReplaceChildrenWithARepeatedNode() {
    let root = SimpleNode::node();
    let a = SimpleNode::node();
    let b = SimpleNode::node();

    root.replace_children([a.clone(), a.clone()]).unwrap();
    assert_tree_is_consistent(&root, &[&a]);

    root.replace_children([a.clone(), b.clone(), b.clone()])
        .unwrap();
    assert_tree_is_consistent(&root, &[&a, &b]);
}

#[test]
fn testDepthOfDescendantsFollowsAMovedNode() {
    let (root, [child]) = root_with_children();

    let moved = SimpleNode::node();
    let inner = SimpleNode::node();
    moved.append_child(&inner).unwrap();
    let innermost = SimpleNode::node();
    inner.append_child(&innermost).unwrap();
    let depths = || [moved.depth(), inner.depth(), innermost.depth()];

    assert_eq!(depths(), [0, 1, 2]);

    child.append_child(&moved).unwrap();
    assert_eq!(depths(), [2, 3, 4]);

    child.insert_before(&moved).unwrap();
    assert_eq!(depths(), [1, 2, 3]);

    moved.detach();
    assert_eq!(depths(), [0, 1, 2]);

    root.append_child(&moved).unwrap();
    root.detach_children();
    assert_eq!(depths(), [0, 1, 2]);
}

#[test]
fn testDepthOfAClonedNodeStartsFromTheClone() {
    let (_root, [child]) = root_with_children();
    child.append_child(&SimpleNode::node()).unwrap();

    let copy = child.deep_clone();

    assert_eq!(copy.depth(), 0);
    assert_eq!(copy.first_child().unwrap().depth(), 1);
}
