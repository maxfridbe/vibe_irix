# Building Vibe IRIX

All development happens locally. Run commands from the repository root; launchers
also resolve their own location when called from another directory.

```sh
./full_build.sh --check
./full_build.sh                   # Require Linux, Windows, WASM and all Android ABIs
./full_build.sh android           # Require all four Android ABIs
./full_build.sh --available       # Build installed targets, explicitly allowing skips
./full_build.sh --debug linux web # Explicit selection; missing prerequisites fail
./full_build.sh --all             # Strict: any unavailable platform fails
```

The default requires every release target and records missing prerequisites as failures. A failed build
always makes the command fail, while the remaining selected targets are attempted.
`--available` opts in to skipping missing tools. `--all` additionally requires macOS:
Linux and macOS currently require their
respective host OS, so a typical machine cannot satisfy every target. Use separate
platform jobs for a complete release. No command in `full_build.sh` installs SDKs,
bump versions, deploys to a device or sends notifications.

## Output layout

```text
Artifacts/
  build/cargo/                         Cargo intermediates (also plain cargo commands)
  build/wasm-bindgen-cli/               Local tool compilation cache
  packages/linux/<version>/<profile>/  Binary and instructions
  packages/web/<version>/<profile>/    Self-contained static website
  packages/android/<version>/          Checked APKs and signing sidecars
  packages/windows/<version>/<profile>/ EXE and available MinGW runtime DLLs
  packages/macos/<version>/<profile>/   Unsigned native binary
  packages/demos/<version>/             Demo archives
  logs/full-build-<UTC timestamp>/      Target logs and summary.json
  tools/bin/                           Optional local tool executables
  archive/<platform>/                  Preserved pre-cleanup releases
```

Profiles are `debug`/`release`, except optimized web uses `wasm-release`.
Archives sit beside the corresponding package directory. Cargo's output location
is configured in `.cargo/config.toml`; supported shell tooling explicitly uses it.
Generated files are ignored by Git. Do not force-add `Artifacts/` when publishing.

## Prerequisites and individual builds

- **Linux:** Rust, C/C++ linker, pkg-config, X11/ALSA development libraries and a
  graphical driver. `Tooling/build_linux.sh [--debug]`; launch with
  `Tooling/run_linux.sh debug`. The launcher defaults to OpenGL for forwarded X11.
- **Web:** Rust `wasm32-unknown-unknown` and the exact `wasm-bindgen-cli` version in
  `Cargo.lock`. `Tooling/build_web.sh [--debug]`. Optional recent `wasm-opt` reduces
  size further. Install tools explicitly, for example:
  `cargo install wasm-bindgen-cli --version 0.2.128 --locked --root Artifacts/tools`.
- **Android:** cargo-apk, Java compiler, SDK 34,
  build-tools 34.0.0, NDK 26.1.10909125 and a local development keystore at `~/.android/debug.keystore`.
  `Tooling/build_android.sh [--debug] [--arch armv7|armv8|x86|x86_64]` is the
  supported NativeActivity pipeline; without `--arch` it builds all four ABIs.
  Install Rust targets `armv7-linux-androideabi`, `aarch64-linux-android`,
  `i686-linux-android`, and `x86_64-linux-android` for the complete matrix.
  `Tooling/build-phone.sh [--release] [--arch ...]` builds one ABI (default ARM64).
  Packaging verifies the exact ABI, signatures, resources, native symbols and JS-value portability.
  Current development packages use the standard Android debug key even when
  optimized; set up private release signing separately before public distribution.
- **Windows:** x86_64-pc-windows-gnu Rust target and MinGW-w64 C/C++ toolchain.
  `Tooling/build_windows.sh [--debug]`. Compilation is separate from Windows runtime validation.
- **macOS:** a Mac, Rust and Xcode command-line tools. `Tooling/build_macos.sh [--debug]`.
  Signing, notarization and app-bundle distribution are not implemented.

Serve a built web package with:

```sh
version=$(cat version.txt)
python3 -m http.server --directory "Artifacts/packages/web/$version/wasm-release" 8080
```

Read [PLATFORMS.md](PLATFORMS.md) for storage mounts and browser limitations.

## Verification and maintenance

```sh
cargo test --locked
cargo clippy --locked --all-targets -- -D warnings
cargo fmt --check
PYTHONPYCACHEPREFIX="$PWD/Artifacts/build/python-cache" python3 -m unittest discover -s Tooling -p 'test_*.py'
./Tooling/check-clay.sh
python3 Tooling/version.py --check
python3 Tooling/audit_publication.py
```

`Tooling/native-smoke.py` and `Tooling/web-smoke.cjs` capture real runtime UI.
Their dependencies and invocation are described in the platform guide. Captures
are maintained under `/screenshots`. `Tooling/increment_version.sh` explicitly
bumps calendar versions; builds never increment a version silently.

Retired GameBase build/deploy/setup scripts live in `Tooling/legacy/`; their
GameActivity scaffold is in `android/gradle/`. They are preserved for reference,
not used by the supported NativeActivity release pipeline. Do not use their
unpatched raw APKs in place of the checked packages.

Browser test tooling is optional and is not an application dependency:

```sh
npm install --prefix Artifacts/tools/browser --cache Artifacts/build/npm-cache playwright-core@1.58.2
NODE_PATH="$PWD/Artifacts/tools/browser/node_modules" CHROMIUM=/path/to/chrome WEB_URL=http://127.0.0.1:8091 node Tooling/web-directory-smoke.cjs
NODE_PATH="$PWD/Artifacts/tools/browser/node_modules" CHROMIUM=/path/to/chrome WEB_URL=http://127.0.0.1:8091 node Tooling/web-phone-directory.cjs
node Tooling/test_directory.mjs
```

The directory browser test uses real browser file operations with an isolated
OPFS-backed picker substitute; it does not automate an OS permission dialog.

To recreate a source checkout from a bundle:

```sh
git clone vibe-irix-v26.0919.00.bundle vibe_irix
cd vibe_irix
./full_build.sh --check
./full_build.sh --debug linux
```

The bundle contains source, embedded assets, locked dependency manifests and tools,
not SDKs, compiler caches or signing keys. `Tooling/bundle_source.sh` creates and
verifies a bundle of committed branches/tags after the redacted publication scan.

## GitHub Actions

Open **Actions → Build packages** and choose a run to download its artifacts.
Pushes to main, version tags, pull requests and manual runs start seven independent
Ubuntu jobs. Each download contains the versioned package and SHA256SUMS.
Extract the outer artifact ZIP and run `sha256sum --check SHA256SUMS` there.
Artifacts expire after 14 days. Desktop and web jobs disable LTO to fit hosted
runners. Android releases use Rust size optimization (`z`), ThinLTO and eight
codegen units both locally and in CI. The APK check verifies the fonts, logo
and SQLite module are embedded in the native library without loose copies.
The Android package retains the full BusyBox source tar stream with XZ compression.
Each Android job uses a disposable development
key. Updates signed by a different key require uninstalling the previous build,
which removes its local data.

### Publish a release

Update `version.txt` to a new `vYY.MMDD.##` version and review
`docs/RELEASE.md`. Commit and push those changes to main. From that commit, run

```sh
version=$(cat version.txt)
git tag "$version"
git push origin "refs/tags/$version"
```

After all seven jobs succeed, the tag workflow checks the tag against
`version.txt`, verifies each package and publishes the downloads with one
combined SHA256SUMS file on [GitHub Releases](https://github.com/maxfridbe/vibe_irix/releases).
Ordinary main builds update Pages and provide temporary Actions artifacts.
