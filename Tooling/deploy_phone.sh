#!/usr/bin/env bash
# Explicitly install a packaged NativeActivity APK on one selected device.
source "$(dirname "$0")/common.sh"
if [[ $# -lt 1 || $# -gt 2 ]]; then echo "Usage: $0 <packaged.apk> [device-serial]" >&2; exit 2; fi
apk="$1"
[[ -f "$apk" ]] || { echo "APK not found: $apk" >&2; exit 1; }
adb_bin="${ANDROID_HOME}/platform-tools/adb"
args=()
if [[ $# == 2 ]]; then args=(-s "$2"); else args=(-d); fi
"$adb_bin" "${args[@]}" install -r "$apk"
