# Tooling

Start at `../full_build.sh`. See [build instructions](../docs/BUILDING.md).

| Purpose | Entry points |
| --- | --- |
| Platform builds | `build_linux.sh`, `build_web.sh`, `build_android.sh`, `build_windows.sh`, `build_macos.sh` |
| Shared orchestration | `full_build.py`, `common.sh` |
| Android packaging | `build-phone.sh`, `build-android-java.py`, `package-phone.py`, `apk_checks.py` |
| Run/device utilities | `run_linux.sh`, `deploy_phone.sh <apk> [serial]`, emulator/log helpers |
| Runtime verification | `native-smoke.py`, `web-smoke.cjs`, `check-clay.sh`, `test_*.py` |
| Source delivery | `bundle_source.sh` (committed branches and tags; clean source required) |
| Publication audit | `audit_publication.py` (credentials, Git identities, optional private identifiers; fails if history is unavailable) |
| Sanitized source copy | `prepare_publication.py SOURCE NEW_DESTINATION [--identity-file PRIVATE_JSON]` (preserves source, rewrites branch/tag history) |
| Assets/examples | `generate-logo.py`, `build-sqlite-wasm.py`, `package-demos.py` |
| Versions | `version.py --check`, `increment_version.sh` |
| Historical tooling | `legacy/` (not invoked by full builds) |

The Python tools use only the standard library unless their own docstrings say
otherwise. No credentials belong in this directory. Notification helpers remain
in the user's shell configuration and are never copied into the repository.
