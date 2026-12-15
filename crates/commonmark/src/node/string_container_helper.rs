//! `StringContainerHelper`: the text of a node's descendants.
//!
//! Upstream: league/commonmark src/Node/StringContainerHelper.php

use super::Node;

/// `StringContainerHelper::getChildText($node, $excludeTypes)`: the
/// literals of the node and its descendants that are string containers
/// and none of `exclude_types` (class or interface names).
pub fn get_child_text(node: &Node, exclude_types: &[&str]) -> String {
    let mut text = String::new();

    for child in node.iterator(0) {
        if child.is_string_container()
            && let Some(literal) = child.literal()
            && !exclude_types.iter().any(|t| child.is_instance_of(t))
        {
            text.push_str(&literal);
        }
    }

    text
}
