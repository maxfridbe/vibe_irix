# Repository cleanup TODO

- [x] Review the latest Linux/web, mount, persistence and build changes; record findings.
- [x] Inventory active versus legacy tooling and preserve existing build artifacts.
- [x] Consolidate build, packaging, deployment and verification scripts in `Tooling/`.
- [x] Organize all generated outputs and caches under `Artifacts/`.
- [x] Add root `full_build.sh` with target selection, preflight checks, logs and an honest result summary.
- [x] Update moved-script references, Cargo/Gradle output paths and documentation.
- [x] Move maintained application screenshots to `/screenshots` and link selected captures in README.
- [x] Preserve the detailed old README as historical documentation.
- [x] Write a brief README: homage, experimental design playground and historical reenactment.
- [x] Describe the applications and explicitly document liberties taken, especially TypeScript.
- [x] Validate scripts, packaging, regression tests and available builds; document unavailable platforms.
- [x] Send periodic progress screenshots via `notifyf`.
- [x] Finish with a clean layout, updated requirements and a concise build handoff.

No existing releases or build caches will be deleted. Platform builds will not deploy,
install SDKs, bump versions or send artifacts automatically.

## Publication safety (added at your request)

- [x] Inspect accessible Git history and repository configuration for credentials/private material (new repository audited before base bundle).
- [x] Scan publishable source, documentation and legacy tooling without exposing secret values (398 files, no matches).
- [x] Exclude generated artifacts from publication; their contents are not cleared for public upload.
- [x] Add ignore rules for generated releases, caches, logs, local settings and signing files; historical tracked status remains unavailable.
- [x] Record the clean source-pattern scan, unavailable history and token-rotation guidance in the review.

## Review follow-ups

- [x] Add Windows home-directory fallback.
- [ ] Validate Windows/macOS runtime behavior on those systems (Windows cross-build checked; no runtime available here).
- [x] Move native session files into the configured writable platform mount rather than the launch directory.
- [x] Audit the initialized repository history; no prior history existed to recover.

## Validation completed (2026-09-19)

- 162 Rust regression tests and 20 Python tooling tests pass; standalone Clay tests and Clippy also pass.
- Native and WASM Clippy pass with warnings denied; formatting, shell/Node syntax, version consistency and Markdown links pass.
- Linux, web, Android and Windows **debug** builds/package checks pass in the new layout. This cleanup did not produce a new optimized release.
- Native graphical smoke passes: rendering, scaling, pointer interaction, resizing and pen hold.
- Default preflight skips macOS on this Linux host; explicit macOS selection fails as required. Root launcher also works from another working directory.
- Windows was cross-compiled and packaged, not run on a Windows device. Android packaging was checked, not newly tested on a phone.
- Source pattern audit: 398 files, no credential matches or private-file candidates. **History remains blocked: `.git` is empty.**

Logs and package manifests are under `Artifacts/logs/`; build usage is in [BUILDING.md](BUILDING.md).

## Portable source bundle and desktop refinements

- [x] Initialize a local Git repository when no history exists.
- [x] Compact application status bars to about 115% of font line height.
- [x] Verify embedded period-style fonts and attribution.
- [x] Add shared slow-animation timing and a Settings speed slider; wire FSN camera motion.
- [x] Add narrow minus/plus buttons around desktop scale and responsive phone defaults.
- [x] Automatically persist desktop preferences in an X-resources-style file in platform storage.
- [x] Default document/session saves to the writable Vibe IRIX directory.
- [x] Prompt on the web frontend's first interaction to connect a browser directory, with an explicit fallback.
- [x] Add reference-blue text fields with brighter keyboard focus across native and TypeScript applications.
- [x] Test UI/storage/build changes, scan staged source and commit build inputs.
- [x] Verify an independent checkout builds and provide audited bundle tooling for source delivery through notifyf.


The new repository was initialized at the user's request on 2026-09-19. Earlier
history-unavailable notes describe the original empty metadata directory; there
was no prior history to recover. Publication checks apply to the new repository.

## Separate BusyBox experiment (after the base bundle)

- [x] Create a separate branch after committing/delivering the desktop refinements.
- [x] Use WASM BusyBox with Rust virtual system services; inspect applet/shell compatibility.
- [x] Start Winterm with `irixfetch`; connect filesystem operations to VFS/mounts.
- [x] Test the implemented subset, document shell/process limitations, preserve corresponding sources/license.


Base source verification: independent Git checkout builds with `full_build.sh
--debug linux` using the existing compiler cache. The complete suite passes
169 unique Rust tests (the isolated persistence subprocess reports one twice),
20 Python tooling tests, native/WASM Clippy, formatting and browser directory
integration checks. The browser test uses actual OPFS files with a picker substitute.
A focused render verifies the blue input field and brighter focused state.
The source commit uses contributor's GitHub no-reply identity. Bundle exports and
checksums are under `Artifacts/packages/source/v26.0919.00/`.

## Current follow-through — 2026-09-19

- [x] Finish portable early-OpenGL-style canvas module, clipping, matrices, colored meshes and explicit compatibility limits.
- [x] Finish executable-scoped TypeScript settings and shared `.Xdefaults` persistence without overwriting OS resources.
- [x] Add GL/settings demos, TypeScript declarations, LLM documentation, requirements and regression tests.
- [x] Verify native and web builds; send visual progress through notifyf.
- [x] Complete BusyBox WASM experiment on its separate branch: bounded Rust WASI services, virtual filesystem, responsive Winterm, startup irixfetch.
- [x] Include BusyBox source/provenance/license and document unavailable shell/process/network features.
- [x] Verify experiment and prepare source commit/bundle tooling for delivery through notifyf.

- [x] Verify glteapot application, original web-sourced vector icon, public-API geometry demo, input and animation lifecycle.


Experiment validation (v26.0919.01): 178 unique Rust tests pass across the root
and WASI crate, including actual BusyBox applets, read-only rejection, script
settings namespace/persistence, GL clipping/colors, teapot lifecycle and Winterm
keyboard pipelines. Two legacy console tests now await worker completion; echo
redirection includes BusyBox's normal newline. Twenty tooling tests pass, as do
root/WASI Clippy, formatting, Linux/web debug packages and Chromium glteapot
solid/wireframe interaction. Screenshots were sent through notifyf.

The source/history credential scan is clean. The separately scanned BusyBox
source archive has one documented URL credential example in upstream wget.c
(`example.com`), not a real secret. Corresponding source and third-party notices
are included in platform packages; Android packaging embeds them in APK assets.
This revision was not built/tested on an Android device or run on Windows/macOS.
Full GL depth/lighting/textures and a complete BusyBox ash/PTY/process model are
explicitly outside the implemented experimental subset; see LLM-SCRIPTING.md
and WINTERM.md. The committed bundle export follows this source commit.

## Android feedback — v26.0919.02

- [x] Normalize soft-keyboard committed newlines to Enter; preserve multiline editing.
- [x] Submit Winterm commands without depending solely on focus loss.
- [x] Create preferences immediately; use visible `Xdefaults` on Android, migrating existing `.Xdefaults` without deleting it.
- [x] Recheck Android folder availability after a storage grant; show the exact settings path.
- [x] Give script animation an independent deadline; batch input before painting and fast-path in-view GL triangles.
- [ ] Verify teapot interaction, Samsung keyboard Enter, and Xdefaults persistence on the physical phone.

## Literal Android keyboard input

- [x] Request visible-password/no-suggestions input with no personalized learning for the desktop's command, code and path entry; preserve Unicode/multiline support.
- [ ] Verify Samsung preserves `cd ..`, repeated spaces and punctuation with these hints; investigate composition events if it still rewrites input.
- [x] Add an Android-only Winterm top key strip: one-shot Ctrl, Esc, Tab, arrows, Home/End, and Fn menu (F1 help; unbound F2–F12 disabled). Desktop/web do not show it.

## Navigator CSS-to-tables first pass

- [x] Separate renderer-independent `crates/retro-page` with independent tests and intermediate HTML CLI.
- [x] Fetch linked stylesheets asynchronously through the virtual network monitor, with limits and cancellation.
- [x] Resolve initial body background/text colors and use gray/Times-compatible defaults.
- [x] Approximate flex/grid/float structure with nested borderless tables; stack narrow layouts.
- [x] Capture classic gray, styled wide, and styled narrow comparisons for user evaluation.
- [ ] User evaluation of typography and layout; extend supported CSS based on representative pages.

## Real-site Navigator review

- [x] Exercise live Hacker News, Reddit and old Reddit through the application network driver; capture wide/narrow images and send real results through notifyf.
- [x] Fix borderless legacy table classification, decorative empty columns and compact rank/icon widths exposed by Hacker News.
- [x] Explain script-only or minimal static responses instead of displaying a blank document. Reddit returned no static feed; old Reddit redirected to login in this environment.
- [ ] Preserve table/cell backgrounds and more local typography (e.g. Hacker News orange header and off-white content area).

Repeat the opt-in live review with `cargo test --test browser_live review_real_sites -- --ignored --nocapture`. Results and raw diagnostic responses remain under ignored `Artifacts/screenshots/live-sites/`; they are not published as source fixtures.

## Space Jam review / v26.0919.04

- [x] Test spacejam.com and /1996/ using Navigator's monitored fetch path; capture wide/narrow screenshots after images load.
- [x] Parse noscript as HTML with scripting disabled, retaining fallback content while removing embedded iframe markup.
- [ ] Background image tiling and more faithful legacy rowspan/colspan geometry remain outside the first-pass conversion.

Repeat with `VIBE_REVIEW_SPACEJAM=1 cargo test --test browser_live review_real_sites -- --ignored --nocapture`.
