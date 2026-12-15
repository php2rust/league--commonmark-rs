//! `NodeIterator`: a node and its descendants, depth first, in document
//! order.
//!
//! Upstream: league/commonmark src/Node/NodeIterator.php

use super::Node;

/// `NodeIterator::FLAG_BLOCKS_ONLY`.
pub const FLAG_BLOCKS_ONLY: i64 = 1;

/// `NodeIterator`.
#[derive(Debug, Clone)]
pub struct NodeIterator {
    stack: Vec<Node>,
    blocks_only: bool,
}

impl NodeIterator {
    /// `new NodeIterator($node, $flags)`.
    pub fn new(node: Node, flags: i64) -> Self {
        Self {
            stack: vec![node],
            blocks_only: (flags & FLAG_BLOCKS_ONLY) == FLAG_BLOCKS_ONLY,
        }
    }
}

impl Iterator for NodeIterator {
    type Item = Node;

    fn next(&mut self) -> Option<Node> {
        let node = self.stack.pop()?;

        // Push all children onto the stack in reverse order
        let mut child = node.last_child();
        while let Some(c) = child {
            if !self.blocks_only || c.is_block() {
                self.stack.push(c.clone());
            }

            child = c.previous();
        }

        Some(node)
    }
}
