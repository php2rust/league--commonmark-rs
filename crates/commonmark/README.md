# php2rust-league-commonmark

Private workspace crate (library name `commonmark`): a port of
[league/commonmark](https://github.com/thephpleague/commonmark) 2.10.12
(`a5f8f142`), with the parts of league/config v1.2.0 (`754b3604`) and
dflydev/dot-access-data v3.0.3 (`a23a2bf4`) that it uses. The scope is
what symfony--ux-rs's ux-toolkit crate needs: the CommonMark core, the
Table, HeadingPermalink and Xml parts and the extension API, plus the
GitHub-flavored extensions and the smaller bundled ones. This port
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
| CommonMark output: the spec (652 of 652 examples), cmark and commonmark.js regressions, local data, HTML input modes, safe links, long lines, link label length | `Extension/CommonMark/*`, `Renderer/*`, `Util/*` | SpecTest, CMarkRegressionTest, CommonMarkJSRegressionTest, LocalDataTest, HtmlInputTest, SafeLinksTest (2 of 3), LongLineTest, LinkLabelLengthTest; all renderer tests |
| Nodes: tree operations, walker, iterator, query, text merging, the CommonMark node classes | `Node/*`, `Extension/CommonMark/Node/*` | NodeTest, NodeWalkerTest, NodeIteratorTest, QueryTest, AdjacentTextMergerTest, node tests (all) |
| Environment: extensions, parsers, renderers, events and listeners (with an event dispatcher), `mergeConfig`, slug normalizers (unique per document or environment, reserved slugs), `createGFMEnvironment` | `Environment/*`, `Event/*`, `Normalizer/*` | EnvironmentTest (42 of 42), event and normalizer tests (all) |
| Converters: `CommonMarkConverter`, `GithubFlavoredMarkdownConverter`, `MarkdownConverter`, rendered content | `CommonMarkConverter.php`, `GithubFlavoredMarkdownConverter.php`, `MarkdownConverter.php`, `Output/*` | CommonMarkConverterTest, GithubFlavoredMarkdownConverterTest, MarkdownConverterTest, RenderedContentTest (all) |
| Xml: `XmlRenderer` (indentation, max indentation level), `FallbackNodeXmlRenderer` (properties in PHP's reflection order), `MarkdownToXmlConverter` | `Xml/*` | FallbackNodeXmlRendererTest, MarkdownToXmlConverterTest, CommonMarkXmlTest (all), 21 cases recorded from PHP (`fallback-xml`) |
| Footnotes: definitions, references, anonymous (inline) footnotes with unique labels, numbering, backrefs, orphaned references and definitions, the container, the configurable classes, id prefixes and backref symbol, Xml | `Extension/Footnote/*` | FootnoteStartParserTest, the four renderer tests (15), FootnoteExtensionTest, FootnoteExtensionMarkdownTest (20 fixtures), FootnoteExtensionXmlTest (11 fixtures), FootnoteSpecTest |
| Front matter: the `---` block found exactly where `/\A---\R.*?\R---\R/s` finds it (also past 1MB), YAML through symfony/yaml (the `symfony-yaml` feature), the line offset of the Markdown, the front matter in the document data and the rendered content, the exception and its message | `Extension/FrontMatter/*` | FrontMatterParserTest (6), SymfonyYamlFrontMatterParserTest, InvalidFrontMatterExceptionTest, MarkdownInputWithFrontMatterTest, RenderedContentWithFrontMatterTest, FrontMatterExtensionTest (6) |
| Tables: delimiter rows and alignment, header cell count, escaped pipes, lazy rows, max autocompleted cells, the wrap decorator, alignment attributes (merged as `AttributesHelper::mergeAttributes`) | `Extension/Table/*`, `Extension/Attributes/Util/AttributesHelper.php` (`mergeAttributes`, `classList`) | Table unit tests (19), TableMarkdownTest (24 fixtures), TableXmlTest (all) |
| Heading permalinks: levels, insert before, after or none, id and fragment prefixes, id on the heading, heading class, aria-hidden and tabindex, symbol escaping, reserved slugs | `Extension/HeadingPermalink/*` | HeadingPermalinkProcessorTest (5 of 5), HeadingPermalinkExtensionTest (13 of 14) |
| Autolinks: URLs (allowed protocols, default protocol for `www.`, trailing punctuation, entities and unbalanced parentheses) and email addresses | `Extension/Autolink/*` | AutolinkXmlTest, EmailAutolinkParserTest, UrlAutolinkParserTest (all) |
| Default attributes: per node class, literal values, closures and invokable objects, the legacy flat shape, `strict_callables`, the colliding-callable message | `Extension/DefaultAttributes/*` | DefaultAttributesConfigurationTest, DefaultAttributesExtensionTest (all) |
| Disallowed raw HTML: the tag filter on HTML blocks and inline HTML, custom tag lists | `Extension/DisallowedRawHtml/*` | DisallowedRawHtmlExtensionTest (all), DisallowedRawHtmlRendererTest (3 of 4) |
| External links: internal hosts (strings and regexes), host detection like a browser, new window, class, `nofollow`, `noopener` and `noreferrer` | `Extension/ExternalLink/*` | ExternalLinkExtensionTest, ExternalLinkProcessorTest (all) |
| GitHub-flavored Markdown: the GFM extension set and the GFM spec's extension examples (24 of 24) | `Extension/GithubFlavoredMarkdownExtension.php` | GithubFlavoredMarkdownExtensionTest (all) |
| Highlight (`==mark==`) and strikethrough (`~~del~~`) | `Extension/Highlight/*`, `Extension/Strikethrough/*` | Highlight and Strikethrough tests (all) |
| Inlines only: inline parsing and rendering without blocks | `Extension/InlinesOnly/*` | InlinesOnlyFunctionalTest (all) |
| Normalize headings: min and max level, repaired skipped levels, rebasing to the min level | `Extension/NormalizeHeadings/*` | NormalizeHeadingsProcessorTest (all), NormalizeHeadingsExtensionTest (2 of 3) |
| Table of contents: positions top, before headings and placeholder (several placeholders sharing one render, the entry budget), bullet or ordered style, as-is, relative and flat nesting, min and max levels, the class, Xml | `Extension/TableOfContents/*` | TableOfContentsExtensionTest (18 fixtures and 2 tests), TableOfContentsXmlTest (17 fixtures) |
| Task lists: `[ ]` and `[x]` markers in list items | `Extension/TaskList/*` | TaskList tests (all) |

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
- The disallowed raw HTML renderer's fallback for a regex error is
  ported, but php2rust-regex has no `pcre.backtrack_limit` or JIT
  setting to trigger it.
- league/config's `assert()` message shows a structure's value as
  `object stdClass`, as nette/schema does for the object it builds.

Pending: the Attributes extension and the other extensions not listed
above, with the tests that use them
(`testHeadingPermalinksWithAttributesExtension`,
`SafeLinksTest::testObfuscatedUnsafeSchemesInAttributes`),
and
`DisallowedRawHtmlRendererTest::testRegexErrorIsNotTreatedAsNoMatch`
(no backtrack limit to lower).
