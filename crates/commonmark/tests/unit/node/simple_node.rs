//! `SimpleNode`: a node with a public `$value`, for the node tests.
//!
//! Upstream: league/commonmark tests/unit/Node/SimpleNode.php

use php2rs_league_commonmark::node::{Node, NodeValue};

/// `SimpleNode`.
#[derive(Debug, Clone, Default)]
pub struct SimpleNode {
    /// `$value`.
    pub value: String,
}

impl SimpleNode {
    /// `new SimpleNode()`.
    pub fn node() -> Node {
        Node::new(Self::default())
    }
}

impl NodeValue for SimpleNode {
    fn class_chain(&self) -> &'static [&'static str] {
        &["League\\CommonMark\\Tests\\Unit\\Node\\SimpleNode"]
    }
}

/// `$node->value`.
pub fn value(node: &Node) -> String {
    node.downcast::<SimpleNode>().unwrap().value.clone()
}

/// `$node->value = $value`.
pub fn set_value(node: &Node, value: &str) {
    value.clone_into(&mut node.downcast_mut::<SimpleNode>().unwrap().value);
}
