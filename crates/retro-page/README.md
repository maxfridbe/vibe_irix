# Retro page conversion

A renderer-independent, synchronous Rust library with no networking or script
execution. Navigator handles asynchronous resource fetching through its virtual
network driver, then supplies stylesheets in document order. Conversion emits
HTML with old-style tables and separate body appearance metadata. Navigator
converts that HTML to Markdown; internal markers preserve borderless layout
versus ordinary data tables and approximate column weights.

`stylesheets(html)` discovers inline styles and linked screen/all stylesheets.
`convert(html, styles)` applies the supplied sheets and inline declarations.
The independent CLI prints intermediate HTML for inspection:

```sh
CARGO_TARGET_DIR="$PWD/Artifacts/build/cargo" cargo test --manifest-path crates/retro-page/Cargo.toml
CARGO_TARGET_DIR="$PWD/Artifacts/build/cargo" cargo run --manifest-path crates/retro-page/Cargo.toml --example convert -- page.html style.css > Artifacts/page-tables.html
```

The CLI adds explicit CSS files after embedded sheets; Navigator preserves the
original interleaving of inline and linked sheets, including failed-sheet gaps.

Supported first pass:

- Tag, class, ID, compound and descendant selectors, `:root`, source order,
  approximate specificity, inline styles and `!important`.
- Body/root backgrounds, text color and serif/sans/monospace font families;
  legacy `bgcolor`/`text` attributes; hex, rgb() and the 16 basic HTML colors.
- Flex rows, fixed grid column counts (up to four), and floated sibling groups
  become borderless tables. Flex columns retain source order. Nested layouts,
  links, images and existing tables survive conversion. Navigator also recognizes
  legacy `border="0"` tables, drops wholly empty decoration columns, and keeps
  small rank/icon columns compact rather than expanding them into empty space.
- Fractional grid weights, percentage child widths and narrow sidebar heuristics
  guide column widths. Navigator stacks layout cells when a column would be too
  narrow; ordinary data tables remain scrollable.
- Hidden/display:none content is omitted; unsupported layout falls back to
  document order. Scripts are not executed.

Limits: this is not a CSS engine. No `@import`, conditional media queries,
combinators other than descendants, attribute selectors, pseudo states,
absolute positioning, grid placement/spans, visual flex ordering, backgrounds
with images/gradients, custom properties, alpha colors or downloaded fonts.
Declaring several layered/shorthand backgrounds may be approximated. The
converter bounds depth, elements and rules; Navigator limits external CSS to
eight concurrent requests, 128 KiB each and 512 KiB total supplied CSS.
Stylesheet failures do not prevent reading the page. Stop cancels pending work.

The explicit classic default is #c0c0c0, black text and blue links. Navigator uses
embedded Liberation Serif/Mono as substitutes for Times/Courier (and Liberation
Sans for requested sans-serif). Netscape's archived help documents Times 12 and
Courier 10; colors differed by version/platform, so gray is a project choice:
[Netscape Navigator help](https://www.cs.vu.nl/~eliens/imm/%40archive/online/archive/netscape-v4.05j/nethelp/netscape/navigatr/nav.htm).

Visual fixtures: `tests/fixtures/navigator/`; comparison images live in
`screenshots/navigator-classic-gray.png`, `navigator-css-tables-wide.png` and
`navigator-css-tables-narrow.png`.
