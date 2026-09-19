# Generated artifacts

- `build/cargo/`: Cargo cache, native binaries, cross-compiled libraries and raw APKs.
- `build/`: Java/Dex, legacy Gradle and other tool caches.
- `packages/<platform>/<version>/`: current build packages, organized by profile.
- `packages/demos/<version>/`: distributable example bundles.
- `logs/full-build-<UTC timestamp>/`: per-target logs and a machine-readable summary.
- `tools/`: optional repository-local build executables.
- `archive/<platform>/`: preserved releases from the previous `dist/` directory.

Nothing here is uploaded or deployed by `full_build.sh`. Existing releases and
caches were retained during cleanup. The old `target/web_dist` and miscellaneous
historical intermediates are preserved inside `build/cargo`; new builds use the
organized package paths above. Maintained screenshots are in `/screenshots`.
