#!/usr/bin/env bash
# Local Linux launch. OpenGL also works on forwarded/container X11 displays.
set -euo pipefail
source "$(dirname "$0")/common.sh"
export WGPU_BACKEND="${WGPU_BACKEND:-gl}"
if [[ "${1:-release}" == debug ]]; then
    exec cargo run --locked
fi
exec cargo run --locked --release
