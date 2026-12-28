//! `OscaroteroEmbedAdapter`: finds the embed codes with an embed library.
//!
//! Upstream's library is embed/embed, which has no port: it reads the pages
//! and has rules of its own for many sites. A program gives its library as an
//! [`EmbedLibrary`], for example over an oEmbed crate.
//!
//! Upstream: league/commonmark src/Extension/Embed/Bridge/OscaroteroEmbedAdapter.php

use std::time::{Duration, Instant};
use std::{fmt, slice};

use crate::exception::{Error, Result};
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
    /// What the library fails with, for example a failed request. An error of
    /// the whole call makes the adapter get the URLs one by one. An error in
    /// the list is of that page only, such as one while its code is read.
    fn get_multi(&self, urls: &[String]) -> Result<Vec<Result<Option<String>>>>;

    /// `get($url)->code?->html`: the embed code of one URL.
    ///
    /// # Errors
    ///
    /// As [`EmbedLibrary::get_multi`].
    fn get(&self, url: &str) -> Result<Option<String>> {
        self.get_multi(&[url.to_owned()])?
            .into_iter()
            .next()
            .unwrap_or(Ok(None))
    }
}

/// The `$onError` of the adapter.
type OnError = Box<dyn Fn(&Error, &[Node]) -> Result<()> + Send + Sync>;

/// `$retrySeconds` when none are given.
const DEFAULT_RETRY_TIME: Duration = Duration::from_secs(5);

/// `OscaroteroEmbedAdapter`.
pub struct OscaroteroEmbedAdapter<L> {
    embed_lib: L,
    on_error: Option<OnError>,
    retry_time: Duration,
}

impl<L: fmt::Debug> fmt::Debug for OscaroteroEmbedAdapter<L> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("OscaroteroEmbedAdapter")
            .field("embed_lib", &self.embed_lib)
            .field("retry_time", &self.retry_time)
            .finish_non_exhaustive()
    }
}

impl<L: EmbedLibrary> OscaroteroEmbedAdapter<L> {
    /// `new OscaroteroEmbedAdapter($embed)`.
    pub const fn new(embed: L) -> Self {
        Self {
            embed_lib: embed,
            on_error: None,
            retry_time: DEFAULT_RETRY_TIME,
        }
    }

    /// `$onError`: called with each error and the [`Embed`]s which use the
    /// fallback because of it. An error it returns is the adapter's.
    #[must_use]
    pub fn on_error(
        mut self,
        on_error: impl Fn(&Error, &[Node]) -> Result<()> + Send + Sync + 'static,
    ) -> Self {
        self.on_error = Some(Box::new(on_error));
        self
    }

    /// `$retrySeconds`: if any URL fails, they are fetched one by one until
    /// this much time has passed since the start (5 seconds by default).
    #[must_use]
    pub const fn retry_time(mut self, retry_time: Duration) -> Self {
        self.retry_time = retry_time;
        self
    }

    fn update_one_by_one(
        &self,
        embeds: &[Node],
        batch_error: &Error,
        start: Instant,
    ) -> Result<()> {
        let mut embeds = embeds;
        // Fetching a lone URL again would only repeat the same error
        if embeds.len() > 1 {
            while let Some((embed, rest)) = embeds.split_first()
                && start.elapsed() < self.retry_time
            {
                embeds = rest;
                self.update_embed(embed, self.embed_lib.get(&url_of(embed)))?;
            }
        }

        if embeds.is_empty() {
            Ok(())
        } else {
            self.report_error(batch_error, embeds)
        }
    }

    fn update_embed(&self, embed: &Node, code: Result<Option<String>>) -> Result<()> {
        match code {
            Ok(Some(code)) => {
                if let Some(mut embed) = embed.downcast_mut::<Embed>() {
                    embed.set_embed_code(Some(code));
                }
                Ok(())
            }
            Ok(None) => Ok(()),
            Err(error) => self.report_error(&error, slice::from_ref(embed)),
        }
    }

    fn report_error(&self, error: &Error, embeds: &[Node]) -> Result<()> {
        self.on_error
            .as_ref()
            .map_or(Ok(()), |on_error| on_error(error, embeds))
    }
}

impl<L: EmbedLibrary> EmbedAdapterInterface for OscaroteroEmbedAdapter<L> {
    fn update_embeds(&self, embeds: &[Node]) -> Result<()> {
        let start = Instant::now();
        let urls: Vec<String> = embeds.iter().map(url_of).collect();
        match self.embed_lib.get_multi(&urls) {
            Ok(codes) => embeds
                .iter()
                .zip(codes)
                .try_for_each(|(embed, code)| self.update_embed(embed, code)),
            // The library rejects the whole batch if any URL in it fails
            Err(error) => self.update_one_by_one(embeds, &error, start),
        }
    }
}
