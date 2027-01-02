# Differences from PHP

This is the complete list of the known differences between `php2rs-league-commonmark` and
`league/commonmark` 2.13.3 (with `league/config` 1.2.0 and `dflydev/dot-access-data` 3.0.3).
Each one has its reason, and the test that fixes the behaviour of the port. "Types" in the last
column means that the compiler enforces it. "None" means that no test covers the difference.

Review: the list was made from the crate README and compared with the source on 2026-12-25. Approved by
the owner on 2026-12-26.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | `OscaroteroEmbedAdapter` gets the embed codes from the package `embed/embed`. Without the package, it throws a `MissingDependencyException` | It gets them from a library that the program supplies as an `EmbedLibrary`. The program must always supply one. The library gives the embed code, or an error, for each page. `$onError` and `$retrySeconds` are the methods `on_error()` and `retry_time()` | `embed/embed` has no port. It requests pages from the internet and has rules for many sites | `oscarotero_embed_adapter_test.rs`, `oscarotero_embed_adapter_failure_test.rs` |
| 2 | `LibYamlFrontMatterParser` uses the extension `ext-yaml` when PHP has it, and Symfony YAML when PHP does not have it | `LibYamlFrontMatterParser::capable()` is always `None`, so `FrontMatterExtension` always uses Symfony YAML | There is no port of `ext-yaml` | `front_matter_extension_test.rs` |
| 3 | `symfony/yaml` is an optional package | It is the optional Cargo feature `symfony-yaml`. Without it, `SymfonyYamlFrontMatterParser` gives the `MissingDependencyException` of PHP | A crate selects its dependencies when it is compiled | None |
| 4 | Some parsers get text that is not valid UTF-8 and refuse it | They take a `&str`, which is always valid UTF-8. `MarkdownParser::parse()` takes bytes and refuses them as PHP does. Four tests are `n/a` for this reason | The type makes the error impossible | Types |
| 5 | A regular expression from the program fails after `pcre.backtrack_limit` steps | It fails after a limit of the Rust engine, which counts other steps. A pattern near the limit can fail in one and not in the other | The engine is not PCRE | `inline_parser_engine_test.rs` |
| 6 | The context of a slug normalizer has the entry `node` | It does not have this entry | A node is not a PHP value here. The normalizers of the package do not read the entry | None |
| 7 | A PHP callable can be an option: a mention callback, a mention generator, an embed adapter, an emoji provider or a normalizer | The option is a Rust closure or trait object in a `MentionCallable`, `MentionGeneratorObject`, `EmbedAdapterObject`, `EmojiCallable`, `EmojiProviderObject` or `NormalizerObject`. The name of a PHP function is not an emoji provider. A mention callback returns a `CallbackResult` | Rust closures are not PHP values | `mention_extension_test.rs`, `embed_extension_test.rs`, `emoji_extension_test.rs`, `environment_test.rs` |
| 8 | The `default_attributes` option accepts each PHP callable, also the name of a function | It accepts a `Callback`, or a `Class::method` name that the program registers with `register_callable`. Of the PHP functions, only `link`, `header` and `range` are known. Another function name is a literal string | Rust cannot call a function by its name | `default_attributes_extension_test.rs` |
| 9 | `StringTemplateLinkGenerator` formats the URL with `sprintf()` | It knows `%s`, `%d` and `%%`, with flags, width, precision and argument numbers | A URL template has no use for the other conversions | `string_template_link_generator_test.rs` |
| 10 | The event dispatcher is a PSR-14 `EventDispatcherInterface` | It is a trait of this crate with the one method that the environment calls | There was no port of `psr/event-dispatcher` when this was written | `environment_test.rs` |
| 11 | `RenderedContentWithFrontMatter` is a subclass of `RenderedContent`, and a converter returns it | A converter returns a `RenderedContent` that holds the front matter. `RenderedContentWithFrontMatter::try_from(output)` takes the place of `instanceof` | Rust has no class inheritance | `front_matter_extension_test.rs` |
| 12 | After the front matter is removed, a later listener of `DocumentPreParsedEvent` can get it from the input of the event (`MarkdownInputWithFrontMatter`) | The input is a `MarkdownInput` without it. The listener gets it from the document data, key `front_matter` | Rust has no class inheritance | None |
| 13 | `TableOfContents` is a subclass of `ListBlock` | It is a `ListBlock` with another class name: `node.is::<ListBlock>()` is true, and `node.is_instance_of(TABLE_OF_CONTENTS)` finds it | Rust has no class inheritance | `table_of_contents_extension_test.rs` |
| 14 | `MarkdownInputInterface` is an interface, and a program can write its own input class | The input is always the `MarkdownInput` of this crate | The parser reads the lines of the input directly | Types |
| 15 | The emoji parser looks at the letters, numbers and marks next to a shortcode. PCRE2 10.44 of PHP 8.4.27 knows those of Unicode 15 | It knows those of Unicode 16, which are 4,433 more characters. All other code points give the same result (compared on 2027-01-02) | The regex engines have different Unicode data | None |
