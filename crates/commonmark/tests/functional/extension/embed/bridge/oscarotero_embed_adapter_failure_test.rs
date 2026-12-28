//! Upstream: league/commonmark tests/functional/Extension/Embed/Bridge/OscaroteroEmbedAdapterFailureTest.php tests/functional/Extension/Embed/Bridge/FailingCodeDetector.php

#![expect(
    clippy::disallowed_types,
    reason = "the adapter owns its library and callback, and the test reads what they recorded"
)]

use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use php2rs_compatibility_tools::value::{PhpArray, Value};
use php2rs_league_commonmark::converter::MarkdownConverter;
use php2rs_league_commonmark::environment::Environment;
use php2rs_league_commonmark::exception::{Error, Result};
use php2rs_league_commonmark::extension::common_mark::CommonMarkCoreExtension;
use php2rs_league_commonmark::extension::embed::{
    Embed, EmbedAdapterInterface, EmbedAdapterObject, EmbedExtension, EmbedLibrary,
    OscaroteroEmbedAdapter,
};
use php2rs_league_commonmark::node::Node;
use php2rs_league_commonmark::share;

use crate::support::{assert_error, convert};

const GOOD_URL: &str = "https://1.1.1.1/video";
const BROKEN_URL: &str = "https://1.1.1.1/broken";
const BROKEN_OEMBED_URL: &str = "https://1.1.1.1/broken-oembed";
const MALFORMED_URL: &str = "https://1.1.1.1:99999/";
const PHP_ERROR_URL: &str = "https://1.1.1.1/php-error";
const SLOW_URL: &str = "https://1.1.1.1/slow-video";
const SLOW_BROKEN_URL: &str = "https://1.1.1.1/slow-broken";

const GOOD_HTML: &str = "<iframe src=\"https://1.1.1.1/player\"";

/// `provideFailingUrls()`.
const FAILING_URLS: [(&str, &str); 4] = [
    ("request fails", BROKEN_URL),
    ("oEmbed request fails", BROKEN_OEMBED_URL),
    ("malformed URL", MALFORMED_URL),
    ("PHP error", PHP_ERROR_URL),
];

/// The error of a failed request, with embed/embed's class for it.
const fn network_error(class: &'static str, message: String) -> Error {
    Error::Php { class, message }
}

const NETWORK_EXCEPTION: &str = "Embed\\Http\\NetworkException";

/// What `createEmbedLib()` makes: a library whose requests are recorded, and
/// which as embed/embed fails as a whole when any of its URLs does.
#[derive(Debug, Clone, Default)]
struct Library {
    requests: Arc<Mutex<Vec<String>>>,
}

impl Library {
    /// `$client->sendRequest()`.
    fn send_request(&self, path: &str) -> Result<()> {
        self.requests.lock().unwrap().push(path.to_owned());
        if path.starts_with("/slow") {
            thread::sleep(Duration::from_millis(500));
        }

        match path {
            "/video" | "/slow-video" | "/broken-oembed" => Ok(()),
            "/php-error" => Err(network_error(
                "TypeError",
                "This may be caused by an unexpected response".to_owned(),
            )),
            _ => Err(network_error(
                NETWORK_EXCEPTION,
                "Could not connect".to_owned(),
            )),
        }
    }

    fn requests(&self) -> Vec<String> {
        self.requests.lock().unwrap().clone()
    }
}

impl EmbedLibrary for Library {
    fn get_multi(&self, urls: &[String]) -> Result<Vec<Result<Option<String>>>> {
        // A malformed URL fails before any request is sent
        if urls.iter().any(|url| url == MALFORMED_URL) {
            return Err(network_error(
                "InvalidArgumentException",
                "Invalid port".to_owned(),
            ));
        }

        let mut paths = Vec::new();
        for url in urls {
            let path = url.strip_prefix("https://1.1.1.1").unwrap();
            paths.push(path.split_once('?').unwrap_or((path, "")));
        }
        // All are requested, also after one that failed
        paths
            .iter()
            .map(|(path, _)| self.send_request(path))
            .fold(Ok(()), Result::and)?;

        paths
            .into_iter()
            .map(|(path, query)| {
                if path == "/broken-oembed" {
                    self.send_request("/broken")?;
                }
                // `FailingCodeDetector`
                Ok(if query == "fail" {
                    Err(network_error(
                        "RuntimeException",
                        "Could not extract the code".to_owned(),
                    ))
                } else {
                    Ok(Some(format!("{GOOD_HTML}></iframe>")))
                })
            })
            .collect()
    }
}

/// The class of each error, and the URLs of its embeds.
type Errors = Arc<Mutex<Vec<(&'static str, Vec<String>)>>>;

/// The library's requests, and the errors, of a conversion.
struct Converted {
    html: String,
    requests: Vec<String>,
    errors: Vec<(&'static str, Vec<String>)>,
}

fn urls_of(embeds: &[Node]) -> Vec<String> {
    embeds
        .iter()
        .map(|embed| embed.downcast::<Embed>().unwrap().get_url().to_owned())
        .collect()
}

fn embed_code(embed: &Node) -> Option<String> {
    embed
        .downcast::<Embed>()
        .unwrap()
        .get_embed_code()
        .map(str::to_owned)
}

/// `convert()`.
fn convert_with(markdown: &str, fallback: &str, retry_time: Duration) -> Converted {
    let library = Library::default();
    let errors = Errors::default();
    let adapter = OscaroteroEmbedAdapter::new(library.clone())
        .on_error({
            let errors = Arc::clone(&errors);
            move |error, embeds| {
                errors
                    .lock()
                    .unwrap()
                    .push((error.class(), urls_of(embeds)));
                Ok(())
            }
        })
        .retry_time(retry_time);

    let mut embed = PhpArray::new();
    embed.insert(
        "adapter",
        Value::new_object(EmbedAdapterObject::new(adapter)),
    );
    embed.insert("fallback", Value::from(fallback));
    let mut config = PhpArray::new();
    config.insert("embed", Value::Array(embed));
    let environment = Environment::new(&config).unwrap();
    environment
        .add_extension(share(CommonMarkCoreExtension))
        .unwrap();
    environment.add_extension(share(EmbedExtension)).unwrap();

    let html = convert(&MarkdownConverter::new(environment), markdown);
    let errors = errors.lock().unwrap().clone();
    Converted {
        html,
        requests: library.requests(),
        errors,
    }
}

fn convert_links(markdown: &str) -> Converted {
    convert_with(markdown, "link", Duration::from_secs(5))
}

#[test]
fn testGoodUrlIsEmbedded() {
    assert!(convert_links(GOOD_URL).html.contains(GOOD_HTML));
}

#[test]
fn testFailureUsesTheLinkFallback() {
    for (name, url) in FAILING_URLS {
        assert_eq!(
            format!("<p>before</p>\n<p><a href=\"{url}\">{url}</a></p>\n<p>after</p>\n"),
            convert_links(&format!("before\n\n{url}\n\nafter")).html,
            "{name}"
        );
    }
}

#[test]
fn testFailureUsesTheRemoveFallback() {
    for (name, url) in FAILING_URLS {
        assert_eq!(
            "<p>before</p>\n<p>after</p>\n",
            convert_with(
                &format!("before\n\n{url}\n\nafter"),
                "remove",
                Duration::from_secs(5)
            )
            .html,
            "{name}"
        );
    }
}

#[test]
fn testOtherUrlsAreStillEmbeddedAfterAFailure() {
    for (name, url) in FAILING_URLS {
        let converted = convert_links(&format!("{GOOD_URL}\n\n{url}\n\n{GOOD_URL}"));

        assert_eq!(converted.html.matches(GOOD_HTML).count(), 2, "{name}");
        assert!(
            converted.html.contains(&format!("<a href=\"{url}\">")),
            "{name}"
        );
        assert_eq!(converted.errors.len(), 1, "{name}");
        assert_eq!(converted.errors[0].1, [url], "{name}");
    }
}

#[test]
fn testUrlsAreNotFetchedOneByOneAfterTheTimeLimit() {
    for retry_time in [Duration::ZERO, Duration::from_millis(10)] {
        let converted = convert_with(
            &format!("{GOOD_URL}\n\n{SLOW_BROKEN_URL}"),
            "link",
            retry_time,
        );

        assert!(!converted.html.contains("<iframe"));
        assert_eq!(converted.requests, ["/video", "/slow-broken"]);
        assert_eq!(
            converted.errors,
            [(
                NETWORK_EXCEPTION,
                vec![GOOD_URL.to_owned(), SLOW_BROKEN_URL.to_owned()]
            )]
        );
    }
}

#[test]
fn testRemainingUrlsAreReportedWhenTheTimeLimitIsReachedPartWay() {
    let converted = convert_with(
        &[SLOW_URL, MALFORMED_URL, GOOD_URL].join("\n\n"),
        "link",
        Duration::from_millis(400),
    );

    // The malformed URL makes the first attempt fail before any request is
    // sent
    assert_eq!(converted.requests, ["/slow-video"]);
    assert_eq!(converted.errors.len(), 1);
    assert_eq!(converted.errors[0].1, [MALFORMED_URL, GOOD_URL]);
}

#[test]
fn testDefaultTimeLimitAllowsForSlowPages() {
    let slow = Embed::node(SLOW_URL, None);
    let good = Embed::node(GOOD_URL, None);
    OscaroteroEmbedAdapter::new(Library::default())
        .update_embeds(&[Embed::node(MALFORMED_URL, None), slow.clone(), good.clone()])
        .unwrap();

    assert!(embed_code(&slow).is_some());
    assert!(embed_code(&good).is_some());
}

#[test]
fn testALoneUrlIsNotFetchedAgain() {
    let converted = convert_links(BROKEN_URL);

    assert_eq!(converted.requests, ["/broken"]);
    assert_eq!(converted.errors.len(), 1);
    assert_eq!(converted.errors[0].1, [BROKEN_URL]);
}

#[test]
fn testNoErrorsAreReportedOnSuccess() {
    let converted = convert_links(&format!("{GOOD_URL}\n\n{GOOD_URL}"));

    assert_eq!(converted.requests, ["/video", "/video"]);
    assert_eq!(converted.errors, []);
}

#[test]
fn testCallbackMayThrow() {
    let adapter = OscaroteroEmbedAdapter::new(Library::default())
        .on_error(|error, _| Err(network_error(error.class(), error.message().to_owned())));

    assert_error(
        adapter.update_embeds(&[Embed::node(BROKEN_URL, None), Embed::node(GOOD_URL, None)]),
        NETWORK_EXCEPTION,
        "Could not connect",
    );
}

#[test]
fn testCallbackIsOptional() {
    let broken = Embed::node(BROKEN_URL, None);
    let good = Embed::node(GOOD_URL, None);
    OscaroteroEmbedAdapter::new(Library::default())
        .update_embeds(&[broken.clone(), good.clone()])
        .unwrap();

    assert!(embed_code(&broken).is_none());
    assert!(embed_code(&good).is_some());
}

#[test]
fn testFailureWhileExtractingTheCodeOnlyAffectsThatEmbed() {
    let converted = convert_links(&format!("{GOOD_URL}?fail\n\n{GOOD_URL}"));

    assert!(
        converted
            .html
            .contains(&format!("<a href=\"{GOOD_URL}?fail\">"))
    );
    assert!(converted.html.contains(GOOD_HTML));
}
