//! Where the emoji of a shortcode come from: GitHub's list, a callable, or an
//! object of the program.
//!
//! Upstream: league/commonmark src/Extension/Emoji/Provider/EmojiProviderInterface.php src/Extension/Emoji/Provider/CallbackEmojiProvider.php src/Extension/Emoji/Provider/GitHubEmojiProvider.php src/Extension/Emoji/Resources/github.php

use std::collections::HashMap;
use std::fmt;
use std::sync::LazyLock;

use php2rs_compatibility_tools::value::{Object, PhpArray, PhpObject};

use super::{EMOJI, Emoji};
use crate::exception::{Error, Result};
use crate::node::Node;

/// `League\CommonMark\Extension\Emoji\Provider\EmojiProviderInterface`.
pub const EMOJI_PROVIDER_INTERFACE: &str =
    "League\\CommonMark\\Extension\\Emoji\\Provider\\EmojiProviderInterface";

/// `EmojiProviderInterface`.
pub trait EmojiProviderInterface: fmt::Debug {
    /// `getEmoji($shortcode)`: the [`Emoji`] node for the given shortcode
    /// (without the surrounding colons), or `None` if the shortcode isn't
    /// known.
    ///
    /// The parser adds a copy to the document, so the same node may be
    /// returned more than once.
    ///
    /// # Errors
    ///
    /// What the provider fails with.
    fn get_emoji(&self, shortcode: &str) -> Result<Option<Node>>;
}

/// `CallbackEmojiProvider`.
pub struct CallbackEmojiProvider {
    callback: Box<EmojiCallableFn>,
}

impl fmt::Debug for CallbackEmojiProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("CallbackEmojiProvider")
            .finish_non_exhaustive()
    }
}

impl CallbackEmojiProvider {
    /// `new CallbackEmojiProvider($callback)`.
    pub fn new(callback: impl Fn(&str) -> Result<Option<Node>> + Send + Sync + 'static) -> Self {
        Self {
            callback: Box::new(callback),
        }
    }
}

impl EmojiProviderInterface for CallbackEmojiProvider {
    fn get_emoji(&self, shortcode: &str) -> Result<Option<Node>> {
        check_emoji((self.callback)(shortcode)?)
    }
}

/// The return type `?Emoji` of `CallbackEmojiProvider::getEmoji()`.
fn check_emoji(emoji: Option<Node>) -> Result<Option<Node>> {
    match emoji {
        Some(node) if !node.is::<Emoji>() => Err(Error::Php {
            class: "TypeError",
            message: format!(
                "League\\CommonMark\\Extension\\Emoji\\Provider\\CallbackEmojiProvider::getEmoji(): Return value must be of type ?{EMOJI}, {} returned",
                node.class()
            ),
        }),
        emoji => Ok(emoji),
    }
}

/// GitHub's shortcodes and their emoji.
static GITHUB: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| github_emoji().collect());

/// The rows of `Resources/github.php`, in its order.
fn github_emoji() -> impl Iterator<Item = (&'static str, &'static str)> {
    include_str!("github.tsv")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('\t'))
}

/// `GitHubEmojiProvider`: provides all of the Unicode emoji that GitHub has
/// shortcodes for.
///
/// GitHub's own custom emoji, like `:octocat:`, are not included as those are
/// images hosted by GitHub.
#[derive(Debug, Default, Clone, Copy)]
pub struct GitHubEmojiProvider;

impl GitHubEmojiProvider {
    /// The shortcodes this provider knows, in the order of upstream's
    /// `Resources/github.php`.
    pub fn shortcodes() -> impl Iterator<Item = &'static str> {
        github_emoji().map(|(shortcode, _)| shortcode)
    }
}

impl EmojiProviderInterface for GitHubEmojiProvider {
    fn get_emoji(&self, shortcode: &str) -> Result<Option<Node>> {
        GITHUB
            .get(shortcode)
            .map(|unicode| Emoji::node(Some(shortcode), Some(unicode)))
            .transpose()
    }
}

/// The function an [`EmojiCallable`] runs.
pub type EmojiCallableFn = dyn Fn(&str) -> Result<Option<Node>> + Send + Sync;

/// A `\Closure` taking a shortcode, as the `emoji/provider` option holds it.
pub struct EmojiCallable(Box<EmojiCallableFn>);

impl EmojiCallable {
    /// The closure `f`.
    pub fn new(f: impl Fn(&str) -> Result<Option<Node>> + Send + Sync + 'static) -> Self {
        Self(Box::new(f))
    }
}

impl fmt::Debug for EmojiCallable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Closure")
    }
}

impl PhpObject for EmojiCallable {
    fn class(&self) -> &'static str {
        "Closure"
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }
}

/// An `EmojiProviderInterface` object, as the `emoji/provider` option holds it
/// (its class is reported as the interface).
#[derive(Debug)]
pub struct EmojiProviderObject(Box<dyn EmojiProviderInterface + Send + Sync>);

impl EmojiProviderObject {
    /// The object of `provider`.
    pub fn new(provider: impl EmojiProviderInterface + Send + Sync + 'static) -> Self {
        Self(Box::new(provider))
    }
}

impl PhpObject for EmojiProviderObject {
    fn class(&self) -> &'static str {
        EMOJI_PROVIDER_INTERFACE
    }

    fn properties(&self) -> PhpArray {
        PhpArray::new()
    }

    fn instance_of(&self, class: &str) -> bool {
        class == EMOJI_PROVIDER_INTERFACE
    }
}

/// The provider of an [`EmojiProviderObject`] or an [`EmojiCallable`] option.
#[derive(Debug, Clone)]
pub struct ObjectProvider(Object);

impl ObjectProvider {
    /// The provider of `object`.
    pub const fn new(object: Object) -> Self {
        Self(object)
    }
}

impl EmojiProviderInterface for ObjectProvider {
    fn get_emoji(&self, shortcode: &str) -> Result<Option<Node>> {
        if let Some(provider) = self.0.downcast_ref::<EmojiProviderObject>() {
            return provider.0.get_emoji(shortcode);
        }

        self.0
            .downcast_ref::<EmojiCallable>()
            .map_or(Ok(None), |callable| check_emoji((callable.0)(shortcode)?))
    }
}
