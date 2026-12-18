# php2rust-league-commonmark

Private workspace crate (library name `commonmark`): a port of
[league/commonmark](https://github.com/thephpleague/commonmark) 2.10.12
(`a5f8f142`), with the parts of league/config v1.2.0 (`754b3604`) and
dflydev/dot-access-data v3.0.3 (`a23a2bf4`) that it uses. The scope is
what symfony--ux-rs's ux-toolkit crate needs: the CommonMark core, the
Table, HeadingPermalink and Xml parts and the extension API, and the
Attributes, DescriptionList, Embed, Mention and SmartPunct extensions. This port
is MIT; the upstream notices (league/commonmark: BSD 3-Clause, Colin
O'Dell) are in `LICENSE-UPSTREAM`. Unofficial, not affiliated with or endorsed by The
PHP League or the CommonMark project.

Each PHP file ported adds a row here; nothing outside this table is
claimed. The per-test status is in `parity/league/commonmark.tsv`,
`parity/league/config.tsv` and `parity/dflydev/dot-access-data.tsv`.

| Contract | Source | Evidence |
|---|---|---|
| Dot-path data: get, set, append, remove, has, getData, import (merge modes), export; the exception texts | dflydev `Data.php`, `Util.php`, `Exception/*.php` | DataTest, UtilTest (18 of 18) |
| Configuration: schemas, merge, get, exists, set, read-only reader, the validation and unknown-option messages (nette/schema 1.4 types, structures, `anyOf`, `arrayOf` with a key type, `listOf`, min and max, defaults, `mergeDefaults`) | league/config `Configuration.php`, `ReadOnlyConfiguration.php`, `Exception/*.php` | ConfigurationTest, InvalidConfigurationExceptionTest (13 of 13), messages recorded from PHP (`config-messages`) |
| Parsing: Cursor, block start and continue parsers, paragraphs and link reference definitions, inline parser engine (`\K` patterns, the empty-match retry), delimiter stack and processors, emphasis, maximum nesting level, max delimiters per line | `Parser/*`, `Delimiter/*`, `Reference/*`, `Extension/CommonMark/Parser/*`, `Extension/CommonMark/Delimiter/*` | CursorTest (29), InlineParserEngineTest (8), DelimiterStackTest (11), ReferenceParserTest, ListBlockStartParserTest, BacktickParserTest, MaximumNestingLevelTest, MaxDelimitersPerLineTest (all) |
| CommonMark output: the spec (652 of 652 examples), cmark and commonmark.js regressions, local data, HTML input modes, safe links, long lines, link label length | `Extension/CommonMark/*`, `Renderer/*`, `Util/*` | SpecTest, CMarkRegressionTest, CommonMarkJSRegressionTest, LocalDataTest, HtmlInputTest, SafeLinksTest (3 of 3), LongLineTest, LinkLabelLengthTest; all renderer tests |
| Nodes: tree operations, walker, iterator, query, text merging, the CommonMark node classes | `Node/*`, `Extension/CommonMark/Node/*` | NodeTest, NodeWalkerTest, NodeIteratorTest, QueryTest, AdjacentTextMergerTest, node tests (all) |
| Environment: extensions, parsers, renderers, events and listeners (with an event dispatcher), `mergeConfig`, slug normalizers (unique per document or environment, reserved slugs) | `Environment/*`, `Event/*`, `Normalizer/*` | EnvironmentTest (41 of 42), event and normalizer tests (all) |
| Converters: `CommonMarkConverter`, `MarkdownConverter`, rendered content | `CommonMarkConverter.php`, `MarkdownConverter.php`, `Output/*` | CommonMarkConverterTest, MarkdownConverterTest, RenderedContentTest (all) |
| Xml: `XmlRenderer` (indentation, max indentation level), `FallbackNodeXmlRenderer` (properties in PHP's reflection order), `MarkdownToXmlConverter` | `Xml/*` | FallbackNodeXmlRendererTest, MarkdownToXmlConverterTest, CommonMarkXmlTest (all), 21 cases recorded from PHP (`fallback-xml`) |
| Tables: delimiter rows and alignment, header cell count, escaped pipes, lazy rows, max autocompleted cells, the wrap decorator, alignment attributes (merged as `AttributesHelper::mergeAttributes`) | `Extension/Table/*`, `Extension/Attributes/Util/AttributesHelper.php` (`mergeAttributes`, `classList`) | Table unit tests (19), TableMarkdownTest (24 fixtures), TableXmlTest (all) |
| Heading permalinks: levels, insert before, after or none, id and fragment prefixes, id on the heading, heading class, aria-hidden and tabindex, symbol escaping, reserved slugs | `Extension/HeadingPermalink/*` | HeadingPermalinkProcessorTest (5 of 5), HeadingPermalinkExtensionTest (14 of 14) |
| Attributes: `{#id .class name=value}` lists on blocks and inlines (8192-byte limit, possessive patterns, lowercased names, boolean `true`), targets before, after or around, class and key order of the merges, the allow list, `on*` handlers and unsafe links filtered | `Extension/Attributes/*` | AttributesHelperTest (3 of 3), AttributesListenerTest, ObfuscatedAttributeNameTest (2 of 2), LocalDataTest (12 fixtures), SafeLinksTest (3 of 3) |
| Description lists: terms, tight and loose descriptions, consecutive lists merged | `Extension/DescriptionList/*` | DescriptionList unit tests (7 of 7), DescriptionListSpecTest, DescriptionListRegressionTest (2 of 2) |
| Embeds: a URL alone on a line, the adapter interface, domain filtering, link or remove fallback | `Extension/Embed/*` (not `Bridge/OscaroteroEmbedAdapter.php`) | Embed unit tests (8 of 8) |
| Mentions: prefix and pattern, string template, callback and generator object generators, the configuration checks | `Extension/Mention/*` | MentionTest (5 of 5), generator tests (7 of 7), MentionParserTest (10 of 10), MentionExtensionTest (9 of 9) |
| Smart punctuation: quotes (unpaired ones restored), dashes, ellipses and their escapes, custom quote characters | `Extension/SmartPunct/*` | SmartPunct unit tests (7 of 7), SmartPunctFunctionalTest (15 commonmark.js examples and 18 more), SmartPunctWithOtherParsersTest (2 of 2), SmartPunctXmlTest |

Differences from PHP:

- PHP's `pcre.backtrack_limit` has no equivalent: fancy-regex's linear
  engine does not hit it for plain patterns. The InlineParserEngine
  backtrack test uses a pattern with a lookahead, which fails in PHP and
  in Rust; its result was recorded from PHP.
- The slug normalizer context has no `node` entry: a node is not a PHP
  value here. The bundled normalizers do not read it.
- Normalizers are `TextNormalizerInterface` trait objects in a
  `NormalizerObject`; a PHP closure as `slug_normalizer/instance` is
  refused with nette/schema's message, as in PHP.
- psr/event-dispatcher has no port: `EventDispatcherInterface` here has
  the one method that the environment calls.
- A PHP callable is a Rust closure. In the configuration, a mention
  callable is a `MentionCallable` object and a mention generator or an
  embed adapter is wrapped in a `MentionGeneratorObject` or an
  `EmbedAdapterObject`. A callable returns a `CallbackResult`.
- `StringTemplateLinkGenerator` formats with the `sprintf()` conversions
  a URL template uses: `%s`, `%d` and `%%`, with flags, width,
  precision and argument numbers.
- `OscaroteroEmbedAdapter` (embed/embed) is not ported: bring an
  `EmbedAdapterInterface`.
- The Attributes LocalDataTest uses the `TableExtension` in place of the
  `GithubFlavoredMarkdownExtension`, the only part of it the fixtures use.

Pending: the other extensions (Autolink, GFM, Footnotes,
TableOfContents, FrontMatter and more), with the tests that use them
(`testCreateGFMEnvironment`, `AttributeNameCaseTest`,
`EmbedExtensionTest`), and `OscaroteroEmbedAdapterTest` (embed/embed).
