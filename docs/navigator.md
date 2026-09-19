# Markdown Navigator

Open **Toolchest → Internet → Markdown Navigator**, or launch it from Icon Catalog.
Enter an HTTP/HTTPS address in Location and press Enter or Go. Links navigate inside
Navigator. Back/Forward use the last 16 documents; Reload fetches again. Home opens
the built-in welcome page. View and the bottom −/+ controls change page text independently of the
whole-desktop scale. Resizing reflows paragraphs. View → Markdown source shows the
converted document.

Native builds fetch pages directly in a Rust worker with certificate-verified
HTTPS. `htmd` converts HTML to Markdown and `pulldown-cmark` parses the retained
Markdown for the egui viewer. Page scripts are never evaluated. Forms and embedded
media are omitted; inline images display with their alt text used as a loading/error fallback. JavaScript-dependent
sites may provide little readable content. Requests have a 25-second timeout,
eight-redirect limit and 2 MiB body limit. Stop discards the pending result;
the underlying request finishes or times out before another request starts.

The implementation is split into `src/apps/browser/backend.rs` (HTTP/conversion),
`document.rs` (Markdown parsing/reflow) and `mod.rs` (navigation/chrome).
The native Android package requests Internet access and allows entered HTTP URLs.
The browser-hosted WASM build needs a future proxy adapter for general web access.

Dependencies: [htmd](https://docs.rs/htmd/0.5.5/htmd/),
[ureq](https://docs.rs/ureq/3.4.1/ureq/),
[pulldown-cmark](https://docs.rs/pulldown-cmark/0.13.0/pulldown_cmark/).

The browser uses the OS's canonical SVG logo at display density. On browser launch,
a versioned splash closes automatically after 1.4 seconds, or immediately on tap
or navigation. Help → About replays it. Home opens the branded welcome page.
The toolbar Search action reveals a query field for DuckDuckGo's HTML search;
results are fetched and converted just like other pages. Text size is available
in View and through the bottom-bar −/+ controls.

Images load in background workers and fit the current page width and zoom. PNG,
JPEG, WebP, GIF (first frame), SVG and base64 image data are supported. Linked
images navigate inside Navigator. Up to four loads run at once, with an 8 MiB
compressed-image limit, 1024-pixel texture bound and 16 MiB page texture budget.

HTML tables, including headerless layout tables, become Markdown tables. Navigator
keeps their rows and columns, wraps cell content, and displays cell links/images.
Wide grids scroll horizontally. Merged cells keep their text in the first covered
position with blank cells reserving the remaining positions; arbitrary CSS and
nested table layouts are approximations, not a full HTML layout engine.
