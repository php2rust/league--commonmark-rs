<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# league--commonmark-rs

## Purpose

The main purpose of php2rust is to support the migration of applications
built on PHP's Symfony framework to Rust. The long-term goal is to replace
all non-Rust code in those applications while preserving application behavior.

Dependencies are ported as separate projects to keep the code modular,
reduce complexity, and make each component easier to develop and maintain.

**These ports are migration components, not drop-in replacements for PHP
packages.** They provide building blocks for converting applications to Rust;
they are not intended to be installed in an existing PHP application as
package substitutes. Supported behavior is limited to each project's
documented scope.

An unofficial Rust port of [league/commonmark](https://github.com/thephpleague/commonmark)
2.13.3: the CommonMark core, all bundled extensions and the extension API
(block and inline parsers, renderers, events). The crate is
`php2rs-league-commonmark` in `crates/commonmark`; `old-names/` has its old
name, for repositories that still use it. The upstream revisions are recorded
in `parity/packages.tsv`, the scope is in the
[crate README](crates/commonmark/README.md), and the known differences from
PHP are in [docs/differences.md](docs/differences.md).

Existing Rust Markdown crates (comrak, pulldown-cmark, markdown-rs) were
checked first: none has league/commonmark's extension API (custom block start
and continue parsers, node renderers that take a child renderer, document
events) or its exact HTML output, which the ux-toolkit tests compare byte for
byte.

## Checks

There is no hosted CI. Run every gate locally, from any directory:

```sh
python scripts/port_check.py
```

It runs `cargo +nightly fmt --check` (rustfmt.toml has nightly-only options),
clippy with `-D warnings` (with `--all-features`), `cargo test --workspace --all-features`,
the script tests and the sources, parity and classes checks.
It reuses `dev_check.py full`, which runs the same with
the pinned toolchain's `cargo fmt`. Every check runs even after a
failure; the failures are listed at the end.

Not affiliated with or endorsed by The PHP League or the CommonMark project. See LICENSE and LICENSE-UPSTREAM for the licences and copyright notices.
