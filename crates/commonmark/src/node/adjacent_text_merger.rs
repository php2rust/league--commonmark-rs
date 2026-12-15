//! `AdjacentTextMerger`: merges runs of adjacent `Text` nodes.
//!
//! Upstream: league/commonmark src/Node/Inline/AdjacentTextMerger.php

use super::Node;
use super::inline::Text;

/// `mergeChildNodes($node)`.
pub fn merge_child_nodes(node: &Node) {
    // No children or just one child node, no need for merging
    let (Some(first), Some(last)) = (node.first_child(), node.last_child()) else {
        return;
    };
    if first.ptr_eq(&last) {
        return;
    }

    merge_text_nodes_inclusive(&first, &last);
}

/// `mergeTextNodesBetweenExclusive($fromNode, $toNode)`.
pub fn merge_text_nodes_between_exclusive(from_node: &Node, to_node: &Node) {
    // No nodes between them
    if from_node.ptr_eq(to_node) {
        return;
    }
    let (Some(next), Some(previous)) = (from_node.next(), to_node.previous()) else {
        return;
    };
    if next.ptr_eq(to_node) {
        return;
    }

    merge_text_nodes_inclusive(&next, &previous);
}

/// `mergeWithDirectlyAdjacentNodes($node)` for a `Text` node.
pub fn merge_with_directly_adjacent_nodes(node: &Node) {
    let start = node
        .previous()
        .filter(Node::is::<Text>)
        .unwrap_or_else(|| node.clone());
    let end = node
        .next()
        .filter(Node::is::<Text>)
        .unwrap_or_else(|| node.clone());

    merge_if_needed(Some(&start), Some(&end));
}

fn merge_text_nodes_inclusive(from_node: &Node, to_node: &Node) {
    let mut first: Option<Node> = None;
    let mut last: Option<Node> = None;

    let mut node = Some(from_node.clone());
    while let Some(n) = node {
        if n.is::<Text>() {
            if first.is_none() {
                first = Some(n.clone());
            }

            last = Some(n.clone());
        } else {
            merge_if_needed(first.as_ref(), last.as_ref());
            first = None;
            last = None;
        }

        if n.ptr_eq(to_node) {
            break;
        }

        node = n.next();
    }

    merge_if_needed(first.as_ref(), last.as_ref());
}

fn merge_if_needed(first: Option<&Node>, last: Option<&Node>) {
    let (Some(first), Some(last)) = (first, last) else {
        // No merging needed
        return;
    };
    if first.ptr_eq(last) {
        return;
    }

    let mut node = first.next();
    let stop = last.next();
    while let Some(n) = node {
        if stop.as_ref().is_some_and(|s| s.ptr_eq(&n)) || !n.is::<Text>() {
            break;
        }
        let literal = n.literal().unwrap_or_default();
        if let Some(mut text) = first.downcast_mut::<Text>() {
            text.append(&literal);
        }
        node = n.next();
        n.detach();
    }
}
