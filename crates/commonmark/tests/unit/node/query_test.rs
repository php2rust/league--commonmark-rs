//! Upstream: league/commonmark tests/unit/Node/QueryTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::node::block::Paragraph;
use php2rs_league_commonmark::node::query::{Condition, Query};

use super::simple_node::SimpleNode;

const SIMPLE_NODE: &str = "League\\CommonMark\\Tests\\Unit\\Node\\SimpleNode";

/// `$node->data->get('number')`.
fn number(node: &Node) -> i64 {
    match node.data().get("number").unwrap() {
        Value::Int(n) => n,
        other => panic!("not a number: {other:?}"),
    }
}

fn numbers(nodes: &[Node]) -> Vec<i64> {
    nodes.iter().map(number).collect()
}

fn condition(f: impl Fn(&Node) -> bool + 'static) -> Condition {
    Box::new(f)
}

/// A node whose `number` data is `n`.
fn numbered(n: i64) -> Node {
    let node = SimpleNode::node();
    node.data_mut().set("number", Value::Int(n)).unwrap();
    node
}

/// `createAST()`.
fn create_ast() -> Node {
    let parent = numbered(1);
    let children: Vec<Node> = (2..=5).map(numbered).collect();
    for child in &children {
        parent.append_child(child).unwrap();
    }
    children[1].append_child(&numbered(6)).unwrap();
    children[2].append_child(&numbered(7)).unwrap();
    parent
}

#[test]
fn testFindOne() {
    let result = Query::new()
        .r#where(vec![condition(|n| number(n) == 7)])
        .find_one(&create_ast());
    assert_eq!(result.as_ref().map(number), Some(7));
}

#[test]
fn testFindOneWhenNothingMatches() {
    let result = Query::new()
        .r#where(vec![Query::has_parent(None)])
        .find_one(&SimpleNode::node());
    assert!(result.is_none());
}

#[test]
fn testFindOneWithNoCriteria() {
    let result = Query::new().find_one(&create_ast());
    assert_eq!(result.as_ref().map(number), Some(1));
}

#[test]
fn testFindAll() {
    let result = Query::new()
        .r#where(vec![Query::has_parent(None)])
        .find_all(&create_ast(), None);
    // The order is based on node walking
    assert_eq!(numbers(&result), [2, 3, 6, 4, 7, 5]);
}

#[test]
fn testFindAllWithLimit() {
    let result = Query::new()
        .r#where(vec![Query::has_parent(None)])
        .find_all(&create_ast(), Some(3));
    assert_eq!(numbers(&result), [2, 3, 6]);
}

#[test]
fn testFindAllWithMixedConditions() {
    let ast = create_ast();

    // "class is SimpleNode AND has parent"
    let query = Query::new().r#where(vec![Query::r#type(SIMPLE_NODE), Query::has_parent(None)]);
    assert_eq!(query.find_all(&ast, None).len(), 6);

    // "class is SimpleNode AND has parent AND number > 2"
    let query = query.and_where(vec![condition(|n| number(n) > 2)]);
    assert_eq!(query.find_all(&ast, None).len(), 5);

    // "class is SimpleNode AND has parent AND number > 2 AND number > 3 AND number > 7"
    let query = query.and_where(vec![
        condition(|n| number(n) > 3),
        condition(|n| number(n) < 7),
    ]);
    assert_eq!(query.find_all(&ast, None).len(), 3);

    // "has child OR (class is SimpleNode AND has parent AND number > 2 AND number > 3 AND number > 7)"
    let query = query.or_where(vec![Query::has_child(None)]);
    assert_eq!(query.find_all(&ast, None).len(), 5);

    // "has child OR (...) OR has parent OR class is SimpleNode"
    let query = query.or_where(vec![Query::has_parent(None), Query::r#type(SIMPLE_NODE)]);
    assert_eq!(query.find_all(&ast, None).len(), 7);

    // "number > 4 AND (has child OR (...) OR has parent OR class is SimpleNode)"
    let query = query.and_where(vec![condition(|n| number(n) > 4)]);
    assert_eq!(query.find_all(&ast, None).len(), 3);
}

/// `Query\ExpressionInterface` objects are closures in this port.
#[test]
fn testWhereUsingExpressionInterface() {
    let query = Query::new().r#where(vec![condition(|n| number(n) % 2 == 0)]);
    assert_eq!(query.find_all(&create_ast(), None).len(), 3);
}

#[test]
fn testWhereClausesUsingExpressionInterface() {
    let result = Query::new()
        .r#where(vec![condition(|n| number(n) % 2 == 0)])
        .or_where(vec![condition(|n| number(n) == 5)])
        .and_where(vec![condition(|n| number(n) > 3)])
        .find_all(&create_ast(), None);
    assert_eq!(numbers(&result), [6, 4, 5]);
}

#[test]
fn testOrWhereUsingExpressionInterface() {
    let query = Query::new()
        .r#where(vec![Query::has_child(None)])
        .or_where(vec![condition(|n| number(n) % 2 == 0)]);
    assert_eq!(query.find_all(&create_ast(), None).len(), 5);
}

#[test]
fn testFindAllWhenNothingMatches() {
    let result = Query::new()
        .r#where(vec![condition(|_| false)])
        .find_all(&create_ast(), None);
    assert_eq!(result.len(), 0);
}

#[test]
fn testFindAllWithNoCriteria() {
    assert_eq!(Query::new().find_all(&create_ast(), None).len(), 7);
}

/// Upstream's mock `Node` is another class here.
#[test]
fn testType() {
    let test = Query::r#type(SIMPLE_NODE);
    assert_eq!(
        [
            test(&SimpleNode::node()),
            test(&Node::new(Paragraph::default()))
        ],
        [true, false]
    );
}

/// A parent and its child.
fn family() -> (Node, Node) {
    let parent = SimpleNode::node();
    let child = SimpleNode::node();
    parent.append_child(&child).unwrap();
    (parent, child)
}

#[test]
fn testHasChild() {
    let test = Query::has_child(None);
    let (parent, child) = family();
    assert_eq!([test(&parent), test(&child)], [true, false]);
}

#[test]
fn testHasChildWithCondition() {
    let test = Query::has_child(Some(condition(|n| n.data().has("test").unwrap())));
    let (parent, child) = family();
    assert_eq!([test(&parent), test(&child)], [false, false]);
    child.data_mut().set("test", Value::Bool(true)).unwrap();
    assert_eq!([test(&parent), test(&child)], [true, false]);
}

#[test]
fn testHasParent() {
    let test = Query::has_parent(None);
    let (parent, child) = family();
    assert_eq!([test(&parent), test(&child)], [false, true]);
}

#[test]
fn testHasParentWithCondition() {
    let test = Query::has_parent(Some(condition(|n| n.data().has("test").unwrap())));
    let (parent, child) = family();
    assert_eq!([test(&parent), test(&child)], [false, false]);
    parent.data_mut().set("test", Value::Bool(true)).unwrap();
    assert_eq!([test(&parent), test(&child)], [false, true]);
}
