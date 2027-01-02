<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-league-commonmark

A port of
[league/commonmark](https://github.com/thephpleague/commonmark) 2.13.3
(`cec95a47`), with the parts of league/config v1.2.0 (`754b3604`) and
dflydev/dot-access-data v3.0.3 (`a23a2bf4`) that it uses. It has
the CommonMark core, all bundled extensions, Xml and the extension API. This port
is MIT; the upstream notices (league/commonmark: BSD 3-Clause, Colin
O'Dell; the emoji shortcodes of github/gemoji: MIT, GitHub, Inc.) are in `LICENSE-UPSTREAM`. Unofficial, not affiliated with or endorsed by The
PHP League or the CommonMark project.

Each PHP file ported adds a row here; nothing outside this table is
claimed. The per-test status is in `parity/league/commonmark.tsv`,
`parity/league/config.tsv` and `parity/dflydev/dot-access-data.tsv`.

| Contract | Source | Evidence |
|---|---|---|
| Dot-path data: get, set, append, remove, has, getData, import (merge modes), export; the exception texts | dflydev `Data.php`, `Util.php`, `Exception/*.php` | DataTest, UtilTest (18 of 18) |
| Configuration: schemas, merge, get, exists, set, read-only reader, the validation and unknown-option messages (nette/schema 1.4 types, structures, `anyOf`, `arrayOf` with a key type, `listOf`, min and max, defaults, `mergeDefaults`) | league/config `Configuration.php`, `ReadOnlyConfiguration.php`, `Exception/*.php` | ConfigurationTest, InvalidConfigurationExceptionTest (13 of 13), messages recorded from PHP (`config-messages`) |
| Parsing: Cursor, block start and continue parsers, paragraphs and link reference definitions, inline parser engine (`\K` patterns, the empty-match retry), delimiter stack (also delimiters without a position) and processors, emphasis, maximum nesting level, max delimiters per line, custom list markers, the fast path for the lines of code blocks | `Parser/*`, `Delimiter/*`, `Reference/*`, `Extension/CommonMark/Parser/*`, `Extension/CommonMark/Delimiter/*` | CursorTest (29), InlineParserEngineTest (10 of 12), MarkdownParserTest (4 of 5), DelimiterStackTest (14), DelimiterWithoutIndexTest, ReferenceParserTest (all but the invalid UTF-8 test), ListBlockStartParserTest, ThematicBreakStartParserTest, FencedCodeParserTest, IndentedCodeParserTest, CodeBlockFastPathTest, BacktickParserTest, CustomListMarkersTest, MaximumNestingLevelTest, MaxDelimitersPerLineTest (all) |
| CommonMark output: the spec (652 of 652 examples), cmark and commonmark.js regressions, local data, HTML input modes, safe links, long lines, link label length | `Extension/CommonMark/*`, `Renderer/*`, `Util/*` | SpecTest, CMarkRegressionTest, CommonMarkJSRegressionTest, LocalDataTest, HtmlInputTest, SafeLinksTest (3 of 3), LongLineTest, LinkLabelLengthTest; all renderer tests |
| Nodes: tree operations, walker, iterator, query, text merging, the CommonMark node classes | `Node/*`, `Extension/CommonMark/Node/*` | NodeTest, NodeWalkerTest, NodeIteratorTest, QueryTest, AdjacentTextMergerTest, node tests (all) |
| Environment: extensions, parsers, renderers, events and listeners (with an event dispatcher), `mergeConfig`, slug normalizers (unique per document or environment, reserved slugs), `createGFMEnvironment` | `Environment/*`, `Event/*`, `Normalizer/*` | EnvironmentTest (43 of 43), event and normalizer tests (all) |
| Converters: `CommonMarkConverter`, `GithubFlavoredMarkdownConverter`, `MarkdownConverter`, rendered content | `CommonMarkConverter.php`, `GithubFlavoredMarkdownConverter.php`, `MarkdownConverter.php`, `Output/*` | CommonMarkConverterTest, GithubFlavoredMarkdownConverterTest, MarkdownConverterTest, RenderedContentTest (all) |
| Xml: `XmlRenderer` (indentation, max indentation level), `FallbackNodeXmlRenderer` (properties in PHP's reflection order), `MarkdownToXmlConverter` | `Xml/*` | FallbackNodeXmlRendererTest, MarkdownToXmlConverterTest, CommonMarkXmlTest (all), 21 cases recorded from PHP (`fallback-xml`) |
| Footnotes: definitions, references, anonymous (inline) footnotes with unique labels, numbering, backrefs, orphaned references and definitions, the container, the configurable classes, id prefixes and backref symbol, Xml | `Extension/Footnote/*` | FootnoteStartParserTest, the four renderer tests (16), FootnoteExtensionTest, FootnoteExtensionMarkdownTest (29 fixtures), FootnoteExtensionXmlTest (11 fixtures), FootnoteSpecTest |
| Front matter: the `---` block found exactly where PHP's pattern finds it (after a byte order mark, with spaces after `---`, also empty or past 1MB), with U+0085 not a line break, YAML through symfony/yaml (the `symfony-yaml` feature), the line offset of the Markdown, the front matter in the document data and the rendered content, the exception and its message | `Extension/FrontMatter/*` | FrontMatterParserTest (13), SymfonyYamlFrontMatterParserTest, InvalidFrontMatterExceptionTest, MarkdownInputWithFrontMatterTest, RenderedContentWithFrontMatterTest, FrontMatterExtensionTest (6) |
| Tables: delimiter rows and alignment, header cell count, escaped pipes, lazy rows, max autocompleted cells (`max_autocompleted_cells`, shared by the tables of a document), the wrap decorator, alignment attributes (merged as `AttributesHelper::mergeAttributes`) | `Extension/Table/*`, `Extension/Attributes/Util/AttributesHelper.php` (`mergeAttributes`, `classList`) | Table unit tests (21), TableMarkdownTest (26 fixtures and 4 tests), TableXmlTest (all) |
| Heading permalinks: levels, insert before, after or none, id and fragment prefixes, id on the heading, heading class, aria-hidden and tabindex, symbol escaping, reserved slugs | `Extension/HeadingPermalink/*` | HeadingPermalinkProcessorTest (6 of 6), HeadingPermalinkExtensionTest (15 of 15) |
| Attributes: `{#id .class name=value}` lists on blocks and inlines (8192-byte limit, possessive patterns, lowercased names, boolean `true`), targets before, after or around, class and key order of the merges, the allow list, `on*` handlers and unsafe links filtered | `Extension/Attributes/*` | AttributesHelperTest (3 of 3), AttributesListenerTest, AttributeNameCaseTest (18 cases), ObfuscatedAttributeNameTest (2 of 2), LocalDataTest (16 fixtures), SafeLinksTest (3 of 3) |
| Autolinks: URLs (allowed protocols, default protocol for `www.`, trailing punctuation, entities and unbalanced parentheses, the domain checks of cmark-gfm) and email addresses, also after `mailto:` and `xmpp:` and between underscores | `Extension/Autolink/*` | AutolinkXmlTest, EmailAutolinkBeforeUnderscoresTest (8 of 8), EmailAutolinkParserTest, UrlAutolinkParserTest (all), and the inputs that 2.11 to 2.13 added to the pathological script (`pathological_test.rs`) |
| Default attributes: per node class, literal values, closures and invokable objects, the legacy flat shape, `strict_callables`, the colliding-callable message, attributes of the author before the defaults | `Extension/DefaultAttributes/*` | DefaultAttributesConfigurationTest, DefaultAttributesExtensionTest (all) |
| Description lists: terms, tight and loose descriptions, consecutive lists merged, attributes | `Extension/DescriptionList/*` | DescriptionList unit tests (7 of 7), DescriptionListSpecTest, DescriptionListRegressionTest (9 of 9), DescriptionListAttributesTest (2 of 2) |
| Disallowed raw HTML: the tag filter on HTML blocks and inline HTML, custom tag lists | `Extension/DisallowedRawHtml/*` | DisallowedRawHtmlExtensionTest (all), DisallowedRawHtmlRendererTest (4 of 4) |
| Embeds: a URL alone on a line, the adapter interface, the adapter for an embed library, domain filtering, the limit per document (`max_embeds`, 20 by default), link or remove fallback | `Extension/Embed/*` | Embed unit tests (8 of 8), LimitingAdapterTest, EmbedExtensionTest (7 fixtures), MaxEmbedsTest, OscaroteroEmbedAdapterTest, OscaroteroEmbedAdapterFailureTest (all that PHP's garbage collector is not part of) |
| Emoji: `:shortcode:` in text, with the shortcodes of GitHub or those of a provider (object or callable), custom emoji for a renderer, the typed shortcode in slugs, Xml | `Extension/Emoji/*` | EmojiTest (4), EmojiRendererTest (4), the provider tests (4), EmojiExtensionTest (12 of 12), EmojiWithOtherExtensionsTest (14 of 14), EmojiXmlTest |
| External links: internal hosts (strings and regexes), host detection like a browser, new window, class, `nofollow`, `noopener` and `noreferrer` | `Extension/ExternalLink/*` | ExternalLinkExtensionTest, ExternalLinkProcessorTest (all) |
| GitHub-flavored Markdown: the GFM extension set and the GFM spec's extension examples (24 of 24) | `Extension/GithubFlavoredMarkdownExtension.php` | GithubFlavoredMarkdownExtensionTest (all) |
| Highlight (`==mark==`) and strikethrough (`~~del~~`) | `Extension/Highlight/*`, `Extension/Strikethrough/*` | Highlight and Strikethrough tests (all) |
| Inlines only: inline parsing and rendering without blocks | `Extension/InlinesOnly/*` | InlinesOnlyFunctionalTest (all) |
| Mentions: prefix and pattern, string template, callback and generator object generators, the configuration checks | `Extension/Mention/*` | MentionTest (5 of 5), generator tests (7 of 7), MentionParserTest (10 of 10), MentionExtensionTest (9 of 9) |
| Normalize headings: min and max level, repaired skipped levels, rebasing to the min level | `Extension/NormalizeHeadings/*` | NormalizeHeadingsProcessorTest (all), NormalizeHeadingsExtensionTest (2 of 3) |
| Smart punctuation: quotes (unpaired ones restored), dashes, ellipses and their escapes, custom quote characters | `Extension/SmartPunct/*` | SmartPunct unit tests (all), SmartPunctFunctionalTest (15 commonmark.js examples and 21 more), SmartPunctWithOtherParsersTest (2 of 2), SmartPunctXmlTest |
| Table of contents: positions top, before headings and placeholder (several placeholders sharing one render, the entry budget, which counts a long entry more than once), bullet or ordered style, as-is, relative and flat nesting, min and max levels, the class, Xml | `Extension/TableOfContents/*` | TableOfContentsExtensionTest (20 fixtures and 8 tests), TableOfContentsXmlTest (18 fixtures) |
| Task lists: `[ ]` and `[x]` markers in list items | `Extension/TaskList/*` | TaskList tests (all) |

## Differences from PHP

They are listed in [docs/differences.md](https://github.com/php2rust/league--commonmark-rs/blob/main/docs/differences.md).

Three parts are written in another way than in PHP and give the same results:

- `FootnoteRefParser`'s pattern does not have `(*SKIP)(*FAIL)`, which the
  regex port does not support. The verbs only skip retries that fail anyway.
- `FrontMatterParser` counts the line breaks of the front matter and trims
  its closing line without the regular expression, which would hit the limit
  of the regex port on a front matter of more than about 1MB.
- `InlineParserEngine` adds the modifier `u` to each pattern with `\p`,
  because the regex port knows `\p` only with it. PHP leaves the modifier out
  for a line of ASCII characters, where it changes no match.
