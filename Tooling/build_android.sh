#!/usr/bin/env bash
source "$(dirname "$0")/common.sh"
case "${1:-}" in
    '') exec "$IRIX_ROOT/Tooling/build-phone.sh" --release ;;
    --debug) exec "$IRIX_ROOT/Tooling/build-phone.sh" ;;
    *) echo "Usage: $0 [--debug]" >&2; exit 2 ;;
esac
