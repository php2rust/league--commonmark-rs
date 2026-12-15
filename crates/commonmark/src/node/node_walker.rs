//! `NodeWalker`: visits a tree depth first, entering and leaving each
//! container.
//!
//! Upstream: league/commonmark src/Node/NodeWalker.php src/Node/NodeWalkerEvent.php

use super::Node;

/// `NodeWalkerEvent`.
#[derive(Debug, Clone)]
pub struct NodeWalkerEvent {
    node: Node,
    is_entering: bool,
}

impl NodeWalkerEvent {
    /// `new NodeWalkerEvent($node, $isEntering)`.
    pub const fn new(node: Node, is_entering: bool) -> Self {
        Self { node, is_entering }
    }

    /// `getNode()`.
    pub const fn get_node(&self) -> &Node {
        &self.node
    }

    /// `isEntering()`.
    pub const fn is_entering(&self) -> bool {
        self.is_entering
    }
}

/// `NodeWalker`.
#[derive(Debug, Clone)]
pub struct NodeWalker {
    root: Node,
    current: Option<Node>,
    entering: bool,
}

impl NodeWalker {
    /// `new NodeWalker($root)`.
    pub fn new(root: Node) -> Self {
        Self {
            current: Some(root.clone()),
            root,
            entering: true,
        }
    }

    /// `resumeAt($node, $entering)`.
    pub fn resume_at(&mut self, node: Node, entering: bool) {
        self.current = Some(node);
        self.entering = entering;
    }
}

/// `next()`: each node, once when entering and once when leaving (a
/// leaf inline only when entering).
impl Iterator for NodeWalker {
    type Item = NodeWalkerEvent;

    fn next(&mut self) -> Option<NodeWalkerEvent> {
        let current = self.current.clone()?;
        let entering = self.entering;

        if entering && (current.is_block() || current.has_children()) {
            if let Some(first_child) = current.first_child() {
                self.current = Some(first_child);
                self.entering = true;
            } else {
                self.entering = false;
            }
        } else if current.ptr_eq(&self.root) {
            self.current = None;
        } else if let Some(next) = current.next() {
            self.current = Some(next);
            self.entering = true;
        } else {
            self.current = current.parent();
            self.entering = false;
        }

        Some(NodeWalkerEvent::new(current, entering))
    }
}
