#!/usr/bin/env bash
source "$(dirname "$0")/common.sh"
exec python3 "$IRIX_ROOT/Tooling/build_android.py" "$@"
