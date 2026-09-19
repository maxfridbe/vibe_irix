#!/usr/bin/env bash
# One entry point; all implementation and platform tooling lives in Tooling/.
set -euo pipefail
IRIX_ROOT="$(cd "$(dirname "$0")" && pwd)"
export PYTHONPYCACHEPREFIX="$IRIX_ROOT/Artifacts/build/python-cache"
exec python3 "$IRIX_ROOT/Tooling/full_build.py" "$@"
