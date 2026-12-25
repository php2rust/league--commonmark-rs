//! `League\CommonMark\Node\Node`: a node of the document tree, linked to
//! its parent, siblings and children.
//!
//! A [`Node`] is a handle, like a PHP object reference: clones of it are
//! the same node (`===` is [`Node::ptr_eq`]). What the node is (a
//! paragraph, a link, an extension's own node ...) is its
//! [`NodeValue`], reached with [`Node::value`] and [`Node::downcast`].
//! Children and the next sibling are owned; the parent, the previous
//! sibling and the last child are weak links, so a tree is freed when its
//! root is dropped.
//!
//! Upstream: league/commonmark src/Node/Node.php src/Node/Block/AbstractBlock.php src/Node/Inline/AbstractInline.php src/Node/StringContainerInterface.php src/Node/RawMarkupContainerInterface.php src/Node/Block/TightBlockInterface.php

#![expect(
    clippy::disallowed_types,
    reason = "a node is shared like a PHP object: the tree, parsers and renderers hold the same node"
)]

pub mod adjacent_text_merger;
pub mod block;
pub mod inline;
pub mod node_iterator;
pub mod node_walker;
pub mod query;
pub mod string_container_helper;

use std::any::Any;
use std::cell::{Cell, Ref, RefCell, RefMut};
use std::fmt;
use std::rc::{Rc, Weak};

use php2rs_compatibility_tools::value::{PhpArray, Value};

pub use self::node_iterator::NodeIterator;
pub use self::node_walker::{NodeWalker, NodeWalkerEvent};
use crate::dot_access_data::Data;
use crate::exception::{Error, Result};

/// `League\CommonMark\Node\Node`.
pub const NODE: &str = "League\\CommonMark\\Node\\Node";
/// `League\CommonMark\Node\Block\AbstractBlock`.
pub const ABSTRACT_BLOCK: &str = "League\\CommonMark\\Node\\Block\\AbstractBlock";
/// `League\CommonMark\Node\Inline\AbstractInline`.
pub const ABSTRACT_INLINE: &str = "League\\CommonMark\\Node\\Inline\\AbstractInline";
/// `League\CommonMark\Node\StringContainerInterface`.
pub const STRING_CONTAINER_INTERFACE: &str = "League\\CommonMark\\Node\\StringContainerInterface";
/// `League\CommonMark\Node\RawMarkupContainerInterface`.
pub const RAW_MARKUP_CONTAINER_INTERFACE: &str =
    "League\\CommonMark\\Node\\RawMarkupContainerInterface";
/// `League\CommonMark\Node\Block\TightBlockInterface`.
pub const TIGHT_BLOCK_INTERFACE: &str = "League\\CommonMark\\Node\\Block\\TightBlockInterface";

/// What a node is: its class and its own properties.
///
/// `class_chain()` lists the class and its parent classes, nearest first,
/// ending with `AbstractBlock` or `AbstractInline` (`Node` is implied);
/// `interfaces()` lists the interfaces it implements. Both feed
/// [`Node::is_instance_of`] and renderer lookup.
pub trait NodeValue: AsAnyNode + fmt::Debug {
    /// The class and its parents (`get_class()`, then
    /// `get_parent_class()` ...).
    fn class_chain(&self) -> &'static [&'static str];

    /// The interfaces the class implements.
    fn interfaces(&self) -> &'static [&'static str] {
        &[]
    }

    /// `getLiteral()` of a `StringContainerInterface`.
    fn literal(&self) -> Option<&str> {
        None
    }

    /// `setLiteral()` of a `StringContainerInterface`; other nodes ignore
    /// it.
    fn set_literal(&mut self, _literal: String) {}

    /// `isTight()` of a `TightBlockInterface`.
    fn tight(&self) -> Option<bool> {
        None
    }

    /// `setTight()` of a `TightBlockInterface`; other nodes ignore it.
    fn set_tight(&mut self, _tight: bool) {}

    /// The properties that `ReflectionClass::getProperties()` lists, in
    /// its order, less those that `Node`, `AbstractBlock` and
    /// `AbstractInline` declare (what `FallbackNodeXmlRenderer` reads).
    /// A property that is `null` is left out.
    fn properties(&self) -> Vec<(&'static str, Value)> {
        Vec::new()
    }
}

/// The `Any` view and the deep copy of a [`NodeValue`] (implemented for
/// every `Clone` node value).
pub trait AsAnyNode {
    /// As `Any`, for downcasting.
    fn as_any(&self) -> &dyn Any;
    /// As `Any`, for downcasting.
    fn as_any_mut(&mut self) -> &mut dyn Any;
    /// A copy (`clone $node` copies its properties).
    fn clone_value(&self) -> Box<dyn NodeValue>;
}

impl<T: NodeValue + Clone + 'static> AsAnyNode for T {
    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn clone_value(&self) -> Box<dyn NodeValue> {
        Box::new(self.clone())
    }
}

#[derive(Default)]
struct Links {
    parent: Weak<Inner>,
    previous: Weak<Inner>,
    next: Option<Node>,
    first_child: Option<Node>,
    last_child: Weak<Inner>,
}

struct Inner {
    links: RefCell<Links>,
    value: RefCell<Box<dyn NodeValue>>,
    data: RefCell<Data>,
    start_line: Cell<Option<i64>>,
    end_line: Cell<Option<i64>>,
}

impl Drop for Inner {
    // Children and next siblings are owned: drop long chains without
    // recursion.
    fn drop(&mut self) {
        let links = self.links.get_mut();
        let mut stack: Vec<Node> = links.next.take().into_iter().collect();
        stack.extend(links.first_child.take());
        while let Some(node) = stack.pop() {
            if let Ok(inner) = Rc::try_unwrap(node.0) {
                let mut inner = inner;
                let links = inner.links.get_mut();
                stack.extend(links.next.take());
                stack.extend(links.first_child.take());
            }
        }
    }
}

/// A node of the tree (a handle: clones are the same node).
#[derive(Clone)]
pub struct Node(Rc<Inner>);

impl fmt::Debug for Node {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Node")
            .field("value", &self.0.value.borrow())
            .finish_non_exhaustive()
    }
}

impl PartialEq for Node {
    fn eq(&self, other: &Self) -> bool {
        self.ptr_eq(other)
    }
}

fn upgrade(weak: &Weak<Inner>) -> Option<Node> {
    weak.upgrade().map(Node)
}

impl Node {
    /// `new <class>()`: a detached node whose data is
    /// `['attributes' => []]`.
    pub fn new(value: impl NodeValue + 'static) -> Self {
        Self::from_box(Box::new(value))
    }

    /// [`Node::new`] for a boxed value.
    pub fn from_box(value: Box<dyn NodeValue>) -> Self {
        let mut data = PhpArray::new();
        data.insert("attributes", Value::Array(PhpArray::new()));
        Self(Rc::new(Inner {
            links: RefCell::new(Links::default()),
            value: RefCell::new(value),
            data: RefCell::new(Data::new(data)),
            start_line: Cell::new(None),
            end_line: Cell::new(None),
        }))
    }

    /// `===`.
    pub fn ptr_eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// The node's value.
    pub fn value(&self) -> Ref<'_, dyn NodeValue> {
        Ref::map(self.0.value.borrow(), |v| &**v)
    }

    /// The node's value, to change it.
    pub fn value_mut(&self) -> RefMut<'_, dyn NodeValue> {
        RefMut::map(self.0.value.borrow_mut(), |v| &mut **v)
    }

    /// Replaces the node's value (the port's way to change a node's class
    /// in place).
    pub fn set_value(&self, value: Box<dyn NodeValue>) {
        *self.0.value.borrow_mut() = value;
    }

    /// The value as `T`, when the node is a `T`.
    pub fn downcast<T: NodeValue + 'static>(&self) -> Option<Ref<'_, T>> {
        Ref::filter_map(self.0.value.borrow(), |v| v.as_any().downcast_ref::<T>()).ok()
    }

    /// The value as `T`, to change it, when the node is a `T`.
    pub fn downcast_mut<T: NodeValue + 'static>(&self) -> Option<RefMut<'_, T>> {
        RefMut::filter_map(self.0.value.borrow_mut(), |v| {
            v.as_any_mut().downcast_mut::<T>()
        })
        .ok()
    }

    /// `$node instanceof T` for a value type.
    pub fn is<T: NodeValue + 'static>(&self) -> bool {
        self.0.value.borrow().as_any().is::<T>()
    }

    /// `get_class($node)`.
    pub fn class(&self) -> &'static str {
        self.value().class_chain().first().copied().unwrap_or(NODE)
    }

    /// `$node instanceof $class`, by class or interface name.
    pub fn is_instance_of(&self, class: &str) -> bool {
        let value = self.value();
        class == NODE
            || value.class_chain().contains(&class)
            || value.interfaces().contains(&class)
            || (class == STRING_CONTAINER_INTERFACE
                && value.interfaces().contains(&RAW_MARKUP_CONTAINER_INTERFACE))
    }

    /// `instanceof AbstractBlock`.
    pub fn is_block(&self) -> bool {
        self.value().class_chain().contains(&ABSTRACT_BLOCK)
    }

    /// `instanceof AbstractInline`.
    pub fn is_inline(&self) -> bool {
        self.value().class_chain().contains(&ABSTRACT_INLINE)
    }

    /// `instanceof StringContainerInterface`.
    pub fn is_string_container(&self) -> bool {
        self.value().literal().is_some()
    }

    /// `getLiteral()` of a `StringContainerInterface` (`None` for other
    /// nodes).
    pub fn literal(&self) -> Option<String> {
        self.value().literal().map(str::to_owned)
    }

    /// `setLiteral()` of a `StringContainerInterface`.
    pub fn set_literal(&self, literal: impl Into<String>) {
        self.value_mut().set_literal(literal.into());
    }

    /// `$node->data`.
    pub fn data(&self) -> Ref<'_, Data> {
        self.0.data.borrow()
    }

    /// `$node->data`, to change it.
    pub fn data_mut(&self) -> RefMut<'_, Data> {
        self.0.data.borrow_mut()
    }

    /// `previous()`.
    pub fn previous(&self) -> Option<Self> {
        upgrade(&self.0.links.borrow().previous)
    }

    /// `next()`.
    pub fn next(&self) -> Option<Self> {
        self.0.links.borrow().next.clone()
    }

    /// `parent()`.
    pub fn parent(&self) -> Option<Self> {
        upgrade(&self.0.links.borrow().parent)
    }

    /// `firstChild()`.
    pub fn first_child(&self) -> Option<Self> {
        self.0.links.borrow().first_child.clone()
    }

    /// `lastChild()`.
    pub fn last_child(&self) -> Option<Self> {
        upgrade(&self.0.links.borrow().last_child)
    }

    /// `hasChildren()`.
    pub fn has_children(&self) -> bool {
        self.0.links.borrow().first_child.is_some()
    }

    /// `getDepth()`: counted on each call.
    pub fn depth(&self) -> i64 {
        let mut depth = 0;
        let mut node = self.parent();
        while let Some(parent) = node {
            depth += 1;
            node = parent.parent();
        }
        depth
    }

    /// `setParent($node)`: a block's parent must be a block.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` "Parent of block must also be block
    /// (cannot be inline)".
    pub fn set_parent(&self, node: Option<&Self>) -> Result<()> {
        if let Some(parent) = node
            && self.is_block()
            && !parent.is_block()
        {
            return Err(Error::InvalidArgument(
                "Parent of block must also be block (cannot be inline)".to_owned(),
            ));
        }

        self.0.links.borrow_mut().parent = node.map_or_else(Weak::new, |p| Rc::downgrade(&p.0));
        Ok(())
    }

    /// `insertAfter($sibling)`: inserts `sibling` after this node.
    ///
    /// # Errors
    ///
    /// A block inserted next to an inline (see [`Node::set_parent`]).
    pub fn insert_after(&self, sibling: &Self) -> Result<()> {
        if sibling.ptr_eq(self) {
            return Ok(());
        }

        sibling.detach();
        let next = self.next();
        sibling.0.links.borrow_mut().next.clone_from(&next);

        if let Some(next) = &next {
            next.0.links.borrow_mut().previous = Rc::downgrade(&sibling.0);
        }

        sibling.0.links.borrow_mut().previous = Rc::downgrade(&self.0);
        self.0.links.borrow_mut().next = Some(sibling.clone());
        sibling.set_parent(self.parent().as_ref())?;

        if next.is_none()
            && let Some(parent) = sibling.parent()
        {
            parent.0.links.borrow_mut().last_child = Rc::downgrade(&sibling.0);
        }
        Ok(())
    }

    /// `insertBefore($sibling)`: inserts `sibling` before this node.
    ///
    /// # Errors
    ///
    /// A block inserted next to an inline (see [`Node::set_parent`]).
    pub fn insert_before(&self, sibling: &Self) -> Result<()> {
        if sibling.ptr_eq(self) {
            return Ok(());
        }

        sibling.detach();
        let previous = self.previous();
        sibling.0.links.borrow_mut().previous = previous
            .as_ref()
            .map_or_else(Weak::new, |p| Rc::downgrade(&p.0));

        if let Some(previous) = &previous {
            previous.0.links.borrow_mut().next = Some(sibling.clone());
        }

        sibling.0.links.borrow_mut().next = Some(self.clone());
        self.0.links.borrow_mut().previous = Rc::downgrade(&sibling.0);
        sibling.set_parent(self.parent().as_ref())?;

        if previous.is_none()
            && let Some(parent) = sibling.parent()
        {
            parent.0.links.borrow_mut().first_child = Some(sibling.clone());
        }
        Ok(())
    }

    /// `replaceWith($replacement)`.
    ///
    /// # Errors
    ///
    /// A block put in an inline's place (see [`Node::set_parent`]).
    pub fn replace_with(&self, replacement: &Self) -> Result<()> {
        if replacement.ptr_eq(self) {
            return Ok(());
        }

        replacement.detach();
        self.insert_after(replacement)?;
        self.detach();
        Ok(())
    }

    /// `detach()`.
    pub fn detach(&self) {
        let (previous, next, parent) = {
            let links = self.0.links.borrow();
            (
                upgrade(&links.previous),
                links.next.clone(),
                upgrade(&links.parent),
            )
        };
        if let Some(previous) = &previous {
            previous.0.links.borrow_mut().next.clone_from(&next);
        } else if let Some(parent) = &parent {
            parent.0.links.borrow_mut().first_child.clone_from(&next);
        }

        if let Some(next) = &next {
            next.0.links.borrow_mut().previous = previous
                .as_ref()
                .map_or_else(Weak::new, |p| Rc::downgrade(&p.0));
        } else if let Some(parent) = &parent {
            parent.0.links.borrow_mut().last_child = previous
                .as_ref()
                .map_or_else(Weak::new, |p| Rc::downgrade(&p.0));
        }

        let mut links = self.0.links.borrow_mut();
        links.parent = Weak::new();
        links.next = None;
        links.previous = Weak::new();
    }

    /// `children()`.
    pub fn children(&self) -> Vec<Self> {
        let mut children = Vec::new();
        let mut current = self.first_child();
        while let Some(node) = current {
            current = node.next();
            children.push(node);
        }
        children
    }

    /// `appendChild($child)`.
    ///
    /// # Errors
    ///
    /// A block appended to an inline (see [`Node::set_parent`]).
    pub fn append_child(&self, child: &Self) -> Result<()> {
        if let Some(last_child) = self.last_child() {
            last_child.insert_after(child)
        } else {
            child.detach();
            child.set_parent(Some(self))?;
            let mut links = self.0.links.borrow_mut();
            links.last_child = Rc::downgrade(&child.0);
            links.first_child = Some(child.clone());
            Ok(())
        }
    }

    /// `prependChild($child)`: adds `child` as the very first child.
    ///
    /// # Errors
    ///
    /// A block prepended to an inline (see [`Node::set_parent`]).
    pub fn prepend_child(&self, child: &Self) -> Result<()> {
        if let Some(first_child) = self.first_child() {
            first_child.insert_before(child)
        } else {
            child.detach();
            child.set_parent(Some(self))?;
            let mut links = self.0.links.borrow_mut();
            links.last_child = Rc::downgrade(&child.0);
            links.first_child = Some(child.clone());
            Ok(())
        }
    }

    /// `detachChildren()`: the children stay linked to each
    /// other through `next()` and `previous()`; call `detach()` on each child
    /// to clear those links too.
    pub fn detach_children(&self) {
        for child in self.children() {
            // Detaching to no parent never fails.
            let _ = child.set_parent(None);
        }

        let mut links = self.0.links.borrow_mut();
        links.first_child = None;
        links.last_child = Weak::new();
    }

    /// `replaceChildren($children)`.
    ///
    /// # Errors
    ///
    /// A block appended to an inline (see [`Node::set_parent`]).
    pub fn replace_children(&self, children: impl IntoIterator<Item = Self>) -> Result<()> {
        self.detach_children();
        for item in children {
            self.append_child(&item)?;
        }
        Ok(())
    }

    /// `walker()`.
    pub fn walker(&self) -> NodeWalker {
        NodeWalker::new(self.clone())
    }

    /// `iterator($flags)`.
    pub fn iterator(&self, flags: i64) -> NodeIterator {
        NodeIterator::new(self.clone(), flags)
    }

    /// `clone $node`: a detached deep copy of the node and its children,
    /// each with its own data.
    #[must_use]
    pub fn deep_clone(&self) -> Self {
        let copy = Self::from_box(self.value().clone_value());
        *copy.0.data.borrow_mut() = self.data().clone();
        copy.0.start_line.set(self.0.start_line.get());
        copy.0.end_line.set(self.0.end_line.get());
        for child in self.children() {
            // The copy has the original's class, so its children fit.
            let _ = copy.append_child(&child.deep_clone());
        }
        copy
    }

    /// `Node::assertInstanceOf($node)` for `$class`.
    ///
    /// # Errors
    ///
    /// `InvalidArgumentException` "Incompatible node type: expected
    /// `<class>`, got `<class>`".
    pub fn assert_instance_of(class: &str, node: &Self) -> Result<()> {
        if node.is_instance_of(class) {
            return Ok(());
        }
        Err(Error::InvalidArgument(format!(
            "Incompatible node type: expected {class}, got {}",
            node.class()
        )))
    }

    /// `AbstractBlock::setStartLine($startLine)`: also sets the end line
    /// when it has none.
    pub fn set_start_line(&self, start_line: Option<i64>) {
        self.0.start_line.set(start_line);
        if self.0.end_line.get().is_none() {
            self.0.end_line.set(start_line);
        }
    }

    /// `AbstractBlock::getStartLine()`.
    pub fn start_line(&self) -> Option<i64> {
        self.0.start_line.get()
    }

    /// `AbstractBlock::setEndLine($endLine)`.
    pub fn set_end_line(&self, end_line: Option<i64>) {
        self.0.end_line.set(end_line);
    }

    /// `AbstractBlock::getEndLine()`.
    pub fn end_line(&self) -> Option<i64> {
        self.0.end_line.get()
    }

    /// `$node->data->get('attributes')` as an array (empty when missing or
    /// not an array).
    pub fn attributes(&self) -> PhpArray {
        match self.data().get_or("attributes", Value::Null) {
            Ok(Value::Array(attributes)) => attributes,
            _ => PhpArray::new(),
        }
    }
}
