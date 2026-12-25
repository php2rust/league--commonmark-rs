# php2rust-league-commonmark

Private workspace crate (library name `commonmark`): a port of
[league/commonmark](https://github.com/thephpleague/commonmark) 2.11.5
(`e2a3df68`), with the parts of league/config v1.2.0 (`754b3604`) and
dflydev/dot-access-data v3.0.3 (`a23a2bf4`) that it uses. The scope is
what symfony--ux-rs's ux-toolkit crate needs: the CommonMark core, the
Table, HeadingPermalink and Xml parts and the extension API, plus the
GitHub-flavored extensions and the other bundled ones. This port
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
| Parsing: Cursor, block start and continue parsers, paragraphs and link reference definitions, inline parser engine (`\K` patterns, the empty-match retry), delimiter stack and processors, emphasis, maximum nesting level, max delimiters per line, custom list markers, the fast path for the lines of code blocks | `Parser/*`, `Delimiter/*`, `Reference/*`, `Extension/CommonMark/Parser/*`, `Extension/CommonMark/Delimiter/*` | CursorTest (29), InlineParserEngineTest (10 of 12), MarkdownParserTest (3 of 4), DelimiterStackTest (11), ReferenceParserTest (all but the invalid UTF-8 test), ListBlockStartParserTest, ThematicBreakStartParserTest, FencedCodeParserTest, IndentedCodeParserTest, CodeBlockFastPathTest, BacktickParserTest, CustomListMarkersTest, MaximumNestingLevelTest, MaxDelimitersPerLineTest (all) |
| CommonMark output: the spec (652 of 652 examples), cmark and commonmark.js regressions, local data, HTML input modes, safe links, long lines, link label length | `Extension/CommonMark/*`, `Renderer/*`, `Util/*` | SpecTest, CMarkRegressionTest, CommonMarkJSRegressionTest, LocalDataTest, HtmlInputTest, SafeLinksTest (3 of 3), LongLineTest, LinkLabelLengthTest; all renderer tests |
| Nodes: tree operations, walker, iterator, query, text merging, the CommonMark node classes | `Node/*`, `Extension/CommonMark/Node/*` | NodeTest, NodeWalkerTest, NodeIteratorTest, QueryTest, AdjacentTextMergerTest, node tests (all) |
| Environment: extensions, parsers, renderers, events and listeners (with an event dispatcher), `mergeConfig`, slug normalizers (unique per document or environment, reserved slugs), `createGFMEnvironment` | `Environment/*`, `Event/*`, `Normalizer/*` | EnvironmentTest (42 of 42), event and normalizer tests (all) |
| Converters: `CommonMarkConverter`, `GithubFlavoredMarkdownConverter`, `MarkdownConverter`, rendered content | `CommonMarkConverter.php`, `GithubFlavoredMarkdownConverter.php`, `MarkdownConverter.php`, `Output/*` | CommonMarkConverterTest, GithubFlavoredMarkdownConverterTest, MarkdownConverterTest, RenderedContentTest (all) |
| Xml: `XmlRenderer` (indentation, max indentation level), `FallbackNodeXmlRenderer` (properties in PHP's reflection order), `MarkdownToXmlConverter` | `Xml/*` | FallbackNodeXmlRendererTest, MarkdownToXmlConverterTest, CommonMarkXmlTest (all), 21 cases recorded from PHP (`fallback-xml`) |
| Footnotes: definitions, references, anonymous (inline) footnotes with unique labels, numbering, backrefs, orphaned references and definitions, the container, the configurable classes, id prefixes and backref symbol, Xml | `Extension/Footnote/*` | FootnoteStartParserTest, the four renderer tests (15), FootnoteExtensionTest, FootnoteExtensionMarkdownTest (27 fixtures), FootnoteExtensionXmlTest (11 fixtures), FootnoteSpecTest |
| Front matter: the `---` block found exactly where `/\A---\R.*?\R---(?:\R|\z)/s` finds it, with U+0085 not a line break (also past 1MB), YAML through symfony/yaml (the `symfony-yaml` feature), the line offset of the Markdown, the front matter in the document data and the rendered content, the exception and its message | `Extension/FrontMatter/*` | FrontMatterParserTest (9), SymfonyYamlFrontMatterParserTest, InvalidFrontMatterExceptionTest, MarkdownInputWithFrontMatterTest, RenderedContentWithFrontMatterTest, FrontMatterExtensionTest (6) |
| Tables: delimiter rows and alignment, header cell count, escaped pipes, lazy rows, max autocompleted cells (`max_autocompleted_cells`, shared by the tables of a document), the wrap decorator, alignment attributes (merged as `AttributesHelper::mergeAttributes`) | `Extension/Table/*`, `Extension/Attributes/Util/AttributesHelper.php` (`mergeAttributes`, `classList`) | Table unit tests (21), TableMarkdownTest (26 fixtures and 4 tests), TableXmlTest (all) |
| Heading permalinks: levels, insert before, after or none, id and fragment prefixes, id on the heading, heading class, aria-hidden and tabindex, symbol escaping, reserved slugs | `Extension/HeadingPermalink/*` | HeadingPermalinkProcessorTest (5 of 5), HeadingPermalinkExtensionTest (14 of 14) |
| Attributes: `{#id .class name=value}` lists on blocks and inlines (8192-byte limit, possessive patterns, lowercased names, boolean `true`), targets before, after or around, class and key order of the merges, the allow list, `on*` handlers and unsafe links filtered | `Extension/Attributes/*` | AttributesHelperTest (3 of 3), AttributesListenerTest, AttributeNameCaseTest (18 cases), ObfuscatedAttributeNameTest (2 of 2), LocalDataTest (12 fixtures), SafeLinksTest (3 of 3) |
| Autolinks: URLs (allowed protocols, default protocol for `www.`, trailing punctuation, entities and unbalanced parentheses, the domain checks of cmark-gfm) and email addresses, also after `mailto:` and `xmpp:` | `Extension/Autolink/*` | AutolinkXmlTest, EmailAutolinkParserTest, UrlAutolinkParserTest (all), and the inputs that 2.11 added to the pathological script (`pathological_test.rs`) |
| Default attributes: per node class, literal values, closures and invokable objects, the legacy flat shape, `strict_callables`, the colliding-callable message | `Extension/DefaultAttributes/*` | DefaultAttributesConfigurationTest, DefaultAttributesExtensionTest (all) |
| Description lists: terms, tight and loose descriptions, consecutive lists merged, attributes | `Extension/DescriptionList/*` | DescriptionList unit tests (7 of 7), DescriptionListSpecTest, DescriptionListRegressionTest (9 of 9), DescriptionListAttributesTest (2 of 2) |
| Disallowed raw HTML: the tag filter on HTML blocks and inline HTML, custom tag lists | `Extension/DisallowedRawHtml/*` | DisallowedRawHtmlExtensionTest (all), DisallowedRawHtmlRendererTest (4 of 4) |
| Embeds: a URL alone on a line, the adapter interface, domain filtering, link or remove fallback | `Extension/Embed/*` (not `Bridge/OscaroteroEmbedAdapter.php`) | Embed unit tests (8 of 8), EmbedExtensionTest (5 fixtures) |
| External links: internal hosts (strings and regexes), host detection like a browser, new window, class, `nofollow`, `noopener` and `noreferrer` | `Extension/ExternalLink/*` | ExternalLinkExtensionTest, ExternalLinkProcessorTest (all) |
| GitHub-flavored Markdown: the GFM extension set and the GFM spec's extension examples (24 of 24) | `Extension/GithubFlavoredMarkdownExtension.php` | GithubFlavoredMarkdownExtensionTest (all) |
| Highlight (`==mark==`) and strikethrough (`~~del~~`) | `Extension/Highlight/*`, `Extension/Strikethrough/*` | Highlight and Strikethrough tests (all) |
| Inlines only: inline parsing and rendering without blocks | `Extension/InlinesOnly/*` | InlinesOnlyFunctionalTest (all) |
| Mentions: prefix and pattern, string template, callback and generator object generators, the configuration checks | `Extension/Mention/*` | MentionTest (5 of 5), generator tests (7 of 7), MentionParserTest (10 of 10), MentionExtensionTest (9 of 9) |
| Normalize headings: min and max level, repaired skipped levels, rebasing to the min level | `Extension/NormalizeHeadings/*` | NormalizeHeadingsProcessorTest (all), NormalizeHeadingsExtensionTest (2 of 3) |
| Smart punctuation: quotes (unpaired ones restored), dashes, ellipses and their escapes, custom quote characters | `Extension/SmartPunct/*` | SmartPunct unit tests (7 of 7), SmartPunctFunctionalTest (15 commonmark.js examples and 21 more), SmartPunctWithOtherParsersTest (2 of 2), SmartPunctXmlTest |
| Table of contents: positions top, before headings and placeholder (several placeholders sharing one render, the entry budget, which counts a long entry more than once), bullet or ordered style, as-is, relative and flat nesting, min and max levels, the class, Xml | `Extension/TableOfContents/*` | TableOfContentsExtensionTest (19 fixtures and 2 tests), TableOfContentsXmlTest (18 fixtures) |
| Task lists: `[ ]` and `[x]` markers in list items | `Extension/TaskList/*` | TaskList tests (all) |

Differences from PHP:

- PHP's `pcre.backtrack_limit` counts other steps than fancy-regex's
  limit, and its linear engine does not hit it for plain patterns. The InlineParserEngine
  backtrack test uses a pattern with a lookahead, which fails in PHP and
  in Rust; its result was recorded from PHP.
- The slug normalizer context has no `node` entry: a node is not a PHP
  value here. The bundled normalizers do not read it.
- Normalizers are `TextNormalizerInterface` trait objects in a
  `NormalizerObject`; a PHP closure as `slug_normalizer/instance` is
  refused with nette/schema's message, as in PHP.
- psr/event-dispatcher has no port: `EventDispatcherInterface` here has
  the one method that the environment calls.
- `TableOfContents` is a `ListBlock` value whose class chain names the
  subclass: `node.is::<ListBlock>()` holds as `instanceof ListBlock`
  does, and `node.is_instance_of(TABLE_OF_CONTENTS)` tells it apart.
- `FootnoteRefParser`'s pattern drops `(*SKIP)(*FAIL)`, which
  php2rust-regex does not support; the verbs only skip retries that
  fail anyway, so the matches are the same.
- `LibYamlFrontMatterParser::capable()` is always `None` (no
  `ext-yaml`), so `FrontMatterExtension` uses symfony/yaml. Without the
  `symfony-yaml` feature, `SymfonyYamlFrontMatterParser` fails with
  upstream's `MissingDependencyException` message.
- `RenderedContentWithFrontMatter` wraps a `RenderedContent` that
  carries the front matter: converters return the `RenderedContent`,
  and `RenderedContentWithFrontMatter::try_from(output)` is the
  `instanceof` check. `MarkdownInputWithFrontMatter` likewise becomes a
  `MarkdownInput` in `DocumentPreParsedEvent::replace_markdown`, so a
  later listener cannot get the front matter from the event's input;
  it is in the document data (`front_matter`), as upstream sets it.
- `FrontMatterParser` counts the front matter's line breaks and trims
  its closing line without running the regex on the whole front matter:
  php2rust-regex hits its backtracking limit there on a front matter
  over about 1MB, where PCRE does not. The results are the same.
- Default attributes: a PHP callable is a `Callback` value (a closure,
  or an invokable object with its class), or a `Class::method` name
  made callable with `register_callable`. Of PHP's own functions, only
  `link`, `header` and `range` are known as callables (for the legacy
  colliding-string message); any other function name is a literal.
- league/config's `assert()` message shows a structure's value as
  `object stdClass`, as nette/schema does for the object it builds.
- A PHP callable is a Rust closure. In the configuration, a mention
  callable is a `MentionCallable` object and a mention generator or an
  embed adapter is wrapped in a `MentionGeneratorObject` or an
  `EmbedAdapterObject`. A callable returns a `CallbackResult`.
- `StringTemplateLinkGenerator` formats with the `sprintf()` conversions
  a URL template uses: `%s`, `%d` and `%%`, with flags, width,
  precision and argument numbers.
- `OscaroteroEmbedAdapter` (embed/embed) is not ported: bring an
  `EmbedAdapterInterface`.

Pending: `OscaroteroEmbedAdapterTest` (the embed/embed library is not
ported). Four tests give a parser bytes that are not UTF-8; those parsers
take a `&str`, so the tests do not apply (`MarkdownParser::parse()` takes
bytes and refuses them, as upstream does).
