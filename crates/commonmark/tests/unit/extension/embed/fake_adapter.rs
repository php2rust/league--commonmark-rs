//! Upstream: league/commonmark tests/unit/Extension/Embed/FakeAdapter.php

use std::cell::RefCell;

use php2rs_league_commonmark::exception::Result;
use php2rs_league_commonmark::extension::embed::{Embed, EmbedAdapterInterface};
use php2rs_league_commonmark::node::Node;

/// `FakeAdapter`: sets an iframe as the embed code of every embed.
#[derive(Debug, Default)]
pub struct FakeAdapter {
    updated_embeds: RefCell<Vec<Node>>,
}

impl EmbedAdapterInterface for FakeAdapter {
    fn update_embeds(&self, embeds: &[Node]) -> Result<()> {
        for embed in embeds {
            assert!(embed.is::<Embed>());
            if let Some(mut value) = embed.downcast_mut::<Embed>() {
                let code = format!(
                    "<iframe class=\"embed\" src=\"{}\"></iframe>",
                    value.get_url()
                );
                value.set_embed_code(Some(code));
            }

            self.updated_embeds.borrow_mut().push(embed.clone());
        }
        Ok(())
    }
}

impl FakeAdapter {
    /// `getUpdatedEmbeds()`.
    pub fn get_updated_embeds(&self) -> Vec<Node> {
        self.updated_embeds.borrow().clone()
    }
}

/// `$this->createMock(EmbedAdapterInterface::class)`: records its calls
/// and does nothing.
#[derive(Debug, Default)]
pub struct MockAdapter {
    /// The `embeds` of each `updateEmbeds()` call.
    pub calls: RefCell<Vec<Vec<Node>>>,
}

impl EmbedAdapterInterface for MockAdapter {
    fn update_embeds(&self, embeds: &[Node]) -> Result<()> {
        self.calls.borrow_mut().push(embeds.to_vec());
        Ok(())
    }
}
