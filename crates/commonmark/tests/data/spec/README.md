<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# Spec test data

Copied unchanged for the spec tests (`tests/functional/spec_test.rs`,
the regression tests and the GFM extension test), as league/commonmark's tests read them from its
`vendor/` directory:

| File | Source | Licence |
|---|---|---|
| `commonmark.js-spec.txt` | commonmark/commonmark.js 0.31.1 (16ff08a7f86c2b958474bf94b515e4626a4fb8f3), `test/spec.txt`: the CommonMark Spec 0.31.2 by John MacFarlane | CC BY-SA 4.0 (https://creativecommons.org/licenses/by-sa/4.0/) |
| `commonmark.js-regression.txt` | commonmark/commonmark.js 0.31.1, `test/regression.txt` | BSD 2-Clause, see `LICENSE-commonmark.js` |
| `cmark-regression.txt` | commonmark/cmark 0.31.1 (bb3678d7a73cb02d35c8876ecd097072636200a8), `test/regression.txt` | BSD 2-Clause, see `COPYING-cmark` |
| `commonmark.js-smart_punct.txt` | commonmark/commonmark.js 0.31.1, `test/smart_punct.txt` | BSD 2-Clause, see `LICENSE-commonmark.js` |
| `gfm-spec.txt` | github/cmark-gfm 0.29.0.gfm.13 (587a12bb54d95ac37241377e6ddc93ea0e45439b), `test/spec.txt` (league/commonmark's `github/gfm` 0.29.0 package): the GitHub Flavored Markdown Spec 0.29 | CC BY-SA 4.0 (https://creativecommons.org/licenses/by-sa/4.0/) |
