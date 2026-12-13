[Try Vibe IRIX in your browser](https://maxfridbe.github.io/vibe_irix/)

Smaller Android downloads for all four architectures. The app now ships one copy of its fonts, logo and SQLite module and uses a size-optimized native library. The complete BusyBox source archive is now compressed with XZ.

- **Linux and Windows** — Download the x86_64 archive for your platform.
- **Android preview** — Choose armv8 for 64-bit ARM devices including ARMv9, or armv7 for 32-bit ARM. On Intel devices and emulators, choose the matching x86 or x86_64 APK. ARM64 translation failed at startup on an Android 14 x86_64 emulator.
- **Web** — Extract the WASM archive and serve it over HTTP.

Android builds use disposable development keys. Back up local data before upgrading. A signing key change requires uninstalling the previous APK, which removes its local data.

Download SHA256SUMS to verify the packages with `sha256sum --check --ignore-missing SHA256SUMS`.
