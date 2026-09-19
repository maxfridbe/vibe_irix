#!/usr/bin/env bash
# Increment today's UTC revision, or start a new day at 00.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 Tooling/version.py "$@"
