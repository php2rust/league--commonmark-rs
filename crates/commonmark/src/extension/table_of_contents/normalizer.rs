//! The strategies that nest the table of contents' items.
//!
//! Upstream: league/commonmark src/Extension/TableOfContents/Normalizer/AsIsNormalizerStrategy.php src/Extension/TableOfContents/Normalizer/FlatNormalizerStrategy.php src/Extension/TableOfContents/Normalizer/NormalizerStrategyInterface.php src/Extension/TableOfContents/Normalizer/RelativeNormalizerStrategy.php

use crate::exception::{Error, Result};
use crate::extension::common_mark::node::block::{ListBlock, ListData, ListItem};
use crate::node::Node;

/// `NormalizerStrategyInterface`.
pub trait NormalizerStrategyInterface {
    /// `addItem($level, $listItemToAdd)`.
    ///
    /// # Errors
    ///
    /// When the tree cannot be changed.
    fn add_item(&mut self, level: i64, list_item_to_add: &Node) -> Result<()>;
}

/// `getListData()` of a list block or a list item.
fn list_data(node: &Node) -> ListData {
    if let Some(list_block) = node.downcast::<ListBlock>() {
        return list_block.list_data.clone();
    }
    node.downcast::<ListItem>()
        .map_or_else(ListData::default, |list_item| list_item.list_data.clone())
}

/// `new ListBlock($listData)` on the lines of `list_item`.
fn list_block_for(list_data: ListData, list_item: &Node) -> Node {
    let list_block = ListBlock::node(list_data);
    list_block.set_start_line(list_item.start_line());
    list_block.set_end_line(list_item.end_line());
    list_block
}

/// `AsIsNormalizerStrategy`: nests items as their heading levels say,
/// adding empty items for skipped levels.
#[derive(Debug)]
pub struct AsIsNormalizerStrategy {
    parent_list_block: Node,
    parent_level: i64,
    last_list_item: Option<Node>,
}

impl AsIsNormalizerStrategy {
    /// `new AsIsNormalizerStrategy($toc)`.
    pub fn new(toc: &Node) -> Self {
        Self {
            parent_list_block: toc.clone(),
            parent_level: 1,
            last_list_item: None,
        }
    }
}

impl NormalizerStrategyInterface for AsIsNormalizerStrategy {
    fn add_item(&mut self, level: i64, list_item_to_add: &Node) -> Result<()> {
        while level > self.parent_level {
            // Descend downwards, creating new ListBlocks if needed, until we
            // reach the correct depth
            let last_list_item = if let Some(last_list_item) = &self.last_list_item {
                last_list_item.clone()
            } else {
                let last_list_item = ListItem::node(list_data(&self.parent_list_block));
                self.parent_list_block.append_child(&last_list_item)?;
                last_list_item
            };

            let new_list_block =
                list_block_for(list_data(&self.parent_list_block), list_item_to_add);
            last_list_item.append_child(&new_list_block)?;
            self.parent_list_block = new_list_block;
            self.last_list_item = None;

            self.parent_level += 1;
        }

        while level < self.parent_level {
            // Search upwards for the previous parent list block
            let mut search = self.parent_list_block.parent();
            while let Some(node) = search {
                if node.is::<ListBlock>() {
                    self.parent_list_block = node;
                    break;
                }
                search = node.parent();
            }

            self.parent_level -= 1;
        }

        self.parent_list_block.append_child(list_item_to_add)?;

        self.last_list_item = Some(list_item_to_add.clone());

        Ok(())
    }
}

/// `FlatNormalizerStrategy`: every item at the top level.
#[derive(Debug)]
pub struct FlatNormalizerStrategy {
    toc: Node,
}

impl FlatNormalizerStrategy {
    /// `new FlatNormalizerStrategy($toc)`.
    pub fn new(toc: &Node) -> Self {
        Self { toc: toc.clone() }
    }
}

impl NormalizerStrategyInterface for FlatNormalizerStrategy {
    fn add_item(&mut self, _level: i64, list_item_to_add: &Node) -> Result<()> {
        self.toc.append_child(list_item_to_add)
    }
}

/// `RelativeNormalizerStrategy`: nests an item one level under the
/// previous item of a lower heading level.
#[derive(Debug)]
pub struct RelativeNormalizerStrategy {
    toc: Node,
    /// The last item of each level (a PHP array keyed by level: a level
    /// set again keeps its place).
    list_item_stack: Vec<(i64, Node)>,
}

impl RelativeNormalizerStrategy {
    /// `new RelativeNormalizerStrategy($toc)`.
    pub fn new(toc: &Node) -> Self {
        Self {
            toc: toc.clone(),
            list_item_stack: Vec::new(),
        }
    }
}

impl NormalizerStrategyInterface for RelativeNormalizerStrategy {
    fn add_item(&mut self, level: i64, list_item_to_add: &Node) -> Result<()> {
        let mut previous_level = self.list_item_stack.last().map(|(level, _)| *level);

        // Pop the stack if we're too deep
        while let Some(previous) = previous_level
            && level < previous
        {
            self.list_item_stack.pop();
            previous_level = self.list_item_stack.last().map(|(level, _)| *level);
        }

        let last_list_item = self.list_item_stack.last().map(|(_, item)| item.clone());

        let target_list_block = match (&last_list_item, previous_level) {
            // Need to go one level deeper? Add that level
            (Some(last_list_item), Some(previous)) if level > previous => {
                let target_list_block = list_block_for(list_data(last_list_item), list_item_to_add);
                last_list_item.append_child(&target_list_block)?;
                target_list_block
            }
            // Otherwise we're at the right level
            // If there's no stack we're adding this item directly to the TOC
            // element
            (None, _) => self.toc.clone(),
            // Otherwise add it to the last list item
            (Some(last_list_item), _) => last_list_item.parent().ok_or_else(|| Error::Php {
                class: "Error",
                message: "Call to a member function appendChild() on null".to_owned(),
            })?,
        };

        target_list_block.append_child(list_item_to_add)?;

        if let Some(slot) = self
            .list_item_stack
            .iter_mut()
            .find(|(slot_level, _)| *slot_level == level)
        {
            slot.1 = list_item_to_add.clone();
        } else {
            self.list_item_stack.push((level, list_item_to_add.clone()));
        }

        Ok(())
    }
}
