//! `DocumentBlockParser`: the parser of the document block.
//!
//! Upstream: league/commonmark src/Parser/Block/DocumentBlockParser.php

use super::{BlockContinue, BlockContinueParserInterface, SharedBlockContinueParser};
use crate::exception::Result;
use crate::node::Node;
use crate::node::block::{Document, Paragraph};
use crate::parser::Cursor;
use crate::reference::SharedReferenceMap;

/// `DocumentBlockParser`.
#[derive(Debug)]
pub struct DocumentBlockParser {
    document: Node,
}

impl DocumentBlockParser {
    /// `new DocumentBlockParser($referenceMap)`.
    pub fn new(reference_map: SharedReferenceMap) -> Self {
        Self {
            document: Document::node(Some(reference_map)),
        }
    }

    fn remove_link_reference_definitions(&self) {
        let mut empty_nodes = Vec::new();
        for event in self.document.walker() {
            let node = event.get_node();
            if event.is_entering()
                && node
                    .downcast::<Paragraph>()
                    .is_some_and(|p| p.only_contains_link_reference_definitions)
            {
                empty_nodes.push(node.clone());
            }
        }
        for node in empty_nodes {
            node.detach();
        }
    }
}

impl BlockContinueParserInterface for DocumentBlockParser {
    fn get_block(&self) -> Node {
        self.document.clone()
    }

    fn is_container(&self) -> bool {
        true
    }

    fn can_contain(&self, _child_block: &Node) -> bool {
        true
    }

    fn try_continue(
        &mut self,
        cursor: &mut Cursor,
        _active_block_parser: &SharedBlockContinueParser,
    ) -> Result<Option<BlockContinue>> {
        Ok(Some(BlockContinue::at(cursor)))
    }

    fn close_block(&mut self) -> Result<()> {
        self.remove_link_reference_definitions();
        Ok(())
    }
}
