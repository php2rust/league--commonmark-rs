//! `OscaroteroEmbedAdapter`: finds the embed codes with an embed library.
//!
//! Upstream's library is embed/embed, which has no port: it reads the pages
//! and has rules of its own for many sites. A program gives its library as an
//! [`EmbedLibrary`], for example over an oEmbed crate.
//!
//! Upstream: league/commonmark src/Extension/Embed/Bridge/OscaroteroEmbedAdapter.php

use std::fmt;

use crate::exception::Result;
use crate::extension::embed::{Embed, EmbedAdapterInterface, url_of};
use crate::node::Node;

/// What the adapter asks of `Embed\Embed`.
pub trait EmbedLibrary: fmt::Debug {
    /// `getMulti(...$urls)`, and of each extractor `$extractor->code?->html`:
    /// the embed code of each URL, in the same order, or `None` for a page
    /// that has none.
    ///
    /// # Errors
    ///
    /// What the library fails with, for example a failed request.
    fn get_multi(&self, urls: &[String]) -> Result<Vec<Option<String>>>;
}

/// `OscaroteroEmbedAdapter`.
#[derive(Debug, Clone)]
pub struct OscaroteroEmbedAdapter<L> {
    embed_lib: L,
}

impl<L: EmbedLibrary> OscaroteroEmbedAdapter<L> {
    /// `new OscaroteroEmbedAdapter($embed)`.
    pub const fn new(embed: L) -> Self {
        Self { embed_lib: embed }
    }
}

impl<L: EmbedLibrary> EmbedAdapterInterface for OscaroteroEmbedAdapter<L> {
    fn update_embeds(&self, embeds: &[Node]) -> Result<()> {
        let urls: Vec<String> = embeds.iter().map(url_of).collect();
        for (embed, code) in embeds.iter().zip(self.embed_lib.get_multi(&urls)?) {
            if code.is_some()
                && let Some(mut embed) = embed.downcast_mut::<Embed>()
            {
                embed.set_embed_code(code);
            }
        }
        Ok(())
    }
}
