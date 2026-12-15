//! `Query`: finds nodes by conditions.
//!
//! Upstream: league/commonmark src/Node/Query.php src/Node/Query/AndExpr.php src/Node/Query/OrExpr.php src/Node/Query/ExpressionInterface.php

use std::{fmt, mem};

use super::Node;

/// A condition (`callable(Node): bool`).
pub type Condition = Box<dyn Fn(&Node) -> bool>;

/// `AndExpr` or `OrExpr`.
enum Expr {
    And(Vec<Condition>),
    Or(Vec<Condition>),
}

impl Expr {
    fn call(&self, node: &Node) -> bool {
        match self {
            Self::And(conditions) => conditions.iter().all(|c| c(node)),
            Self::Or(conditions) => conditions.iter().any(|c| c(node)),
        }
    }
}

/// `Query`.
pub struct Query {
    condition: Expr,
}

impl fmt::Debug for Query {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Query").finish_non_exhaustive()
    }
}

impl Default for Query {
    fn default() -> Self {
        Self {
            condition: Expr::And(Vec::new()),
        }
    }
}

impl Query {
    /// `new Query()`.
    pub fn new() -> Self {
        Self::default()
    }

    /// `where(...$conditions)`.
    #[must_use]
    pub fn r#where(self, conditions: Vec<Condition>) -> Self {
        self.and_where(conditions)
    }

    /// `andWhere(...$conditions)`.
    #[must_use]
    pub fn and_where(mut self, conditions: Vec<Condition>) -> Self {
        match &mut self.condition {
            Expr::And(existing) => existing.extend(conditions),
            Expr::Or(_) => {
                let previous = mem::replace(&mut self.condition, Expr::And(Vec::new()));
                let mut all: Vec<Condition> = vec![Box::new(move |n| previous.call(n))];
                all.extend(conditions);
                self.condition = Expr::And(all);
            }
        }
        self
    }

    /// `orWhere(...$conditions)`.
    #[must_use]
    pub fn or_where(mut self, conditions: Vec<Condition>) -> Self {
        match &mut self.condition {
            Expr::Or(existing) => existing.extend(conditions),
            Expr::And(_) => {
                let previous = mem::replace(&mut self.condition, Expr::Or(Vec::new()));
                let mut all: Vec<Condition> = vec![Box::new(move |n| previous.call(n))];
                all.extend(conditions);
                self.condition = Expr::Or(all);
            }
        }
        self
    }

    /// `findOne($node)`.
    pub fn find_one(&self, node: &Node) -> Option<Node> {
        node.iterator(0).find(|n| self.condition.call(n))
    }

    /// `findAll($node, $limit)`.
    pub fn find_all(&self, node: &Node, limit: Option<usize>) -> Vec<Node> {
        node.iterator(0)
            .filter(|n| self.condition.call(n))
            .take(limit.unwrap_or(usize::MAX))
            .collect()
    }

    /// `Query::type($class)`: `instanceof $class`.
    pub fn r#type(class: &'static str) -> Condition {
        Box::new(move |node| node.is_instance_of(class))
    }

    /// `Query::hasChild($condition)`.
    pub fn has_child(condition: Option<Condition>) -> Condition {
        Box::new(move |node| {
            node.children()
                .iter()
                .any(|child| condition.as_ref().is_none_or(|c| c(child)))
        })
    }

    /// `Query::hasParent($condition)`.
    pub fn has_parent(condition: Option<Condition>) -> Condition {
        Box::new(move |node| {
            node.parent()
                .is_some_and(|parent| condition.as_ref().is_none_or(|c| c(&parent)))
        })
    }
}
