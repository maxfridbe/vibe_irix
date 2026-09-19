# Native Rust Clay layout module

An altered, safe Rust adaptation of Nic Barker's **Clay v0.14 layout core**.
Upstream: https://github.com/nicbarker/clay/tree/v0.14
License: zlib/libpng; upstream notice retained in LICENSE.md. The pinned C header
in `../../vendor/clay/` is a reference/test oracle, never linked into the app.

This standalone crate has zero dependencies, no FFI, unsafe code, GUI types,
global context or platform access. The shell exposes it as `vibe_irix::clay`.
Each `Layout` owns its tree; caller IDs and parent-before-child insertion prevent
cycles. Coordinates are logical units, so hosts apply DPI/desktop zoom once.

Implemented: row/column nesting; fixed, fit, grow and percentage sizing; min/max
constraints; padding, gaps and alignment; Clay's smallest-first growth and
largest-first compression; clip-axis overflow and explicit scroll offsets;
content-size queries; host text measurement with width-before-wrap-before-height
ordering. The window manager uses it for title-bar buttons and the drag region.

Extensions now include floating attachments to earlier nodes, width-driven aspect
ratios, a host-neutral element/clip command stream, clipped hit testing and
`inspect()` geometry diagnostics. `TextCache` provides bounded, font-keyed word
measurement and reflow; `ScrollState` provides bounded drag/wheel offsets and
time-based momentum. The shell's JS scroll controls use its existing native
Motif scroll-pane adapter and egui input physics.

This remains an adapted layout API, not a drop-in clay.h binding. Rendering
commands carry IDs and geometry: adapters supply text, image and border visuals.
Debugging is exposed as structured data rather than Clay's built-in graphical
inspector. Floating nodes inherit ancestor clips, and targets must precede them.
Aspect ratios derive an unfixed height from width; fixed heights take precedence.
Text tokenization wraps at whitespace, preserves explicit newlines and leaves
oversized words unbroken; hosts supply shaping/measurement and font identity.
`compute_with` still supports richer host wrapping without using TextCache.

```rust
use clay_layout::{Id, Layout, Measure, Rect, Sizing, Style};
let mut layout = Layout::new();
layout.add(Id(0), None, Style {
    sizing: [Sizing::GROW; 2], ..Style::default()
}, Measure::default())?;
layout.compute(Rect { position: [0.; 2], size: [800., 600.] })?;
# Ok::<(), clay_layout::Error>(())
```

Validation:

```sh
cargo test --manifest-path crates/clay-layout/Cargo.toml
cc -std=c99 -O2 crates/clay-layout/tests/oracle.c -lm -o /tmp/clay-oracle
/tmp/clay-oracle > /tmp/clay-oracle.txt
diff -u crates/clay-layout/tests/oracle.txt /tmp/clay-oracle.txt
```

The checked-in oracle contains 168 element bounds from 24 actual upstream C
layouts. Ordinary Rust tests need no C compiler. Regenerate/review the oracle
when changing the upstream reference; never replace it with Rust output.
