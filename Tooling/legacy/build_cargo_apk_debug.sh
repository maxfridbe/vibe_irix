#!/bin/bash
# Android path A (primary): cargo-apk, debug variant. Faster builds, larger APK.
source "$(dirname "$0")/../game.env"
cd "$(dirname "$0")/../.."

BUILD_MODE="debug"
CARGO_FLAG=""

echo "Building Emulator APK (x86_64) [$BUILD_MODE]..."
cargo apk build $CARGO_FLAG --lib --target x86_64-linux-android
mv Artifacts/build/cargo/$BUILD_MODE/apk/$GAME_NAME.apk Artifacts/build/cargo/$BUILD_MODE/apk/${GAME_NAME}_emulator.apk

echo "Building Phone APK (ARM64) [$BUILD_MODE]..."
cargo apk build $CARGO_FLAG --lib --target aarch64-linux-android
mv Artifacts/build/cargo/$BUILD_MODE/apk/$GAME_NAME.apk Artifacts/build/cargo/$BUILD_MODE/apk/${GAME_NAME}_phone.apk

echo ""
echo "Done! Generated two $BUILD_MODE APKs:"
echo "1. Artifacts/build/cargo/$BUILD_MODE/apk/${GAME_NAME}_emulator.apk (For Emulator)"
echo "2. Artifacts/build/cargo/$BUILD_MODE/apk/${GAME_NAME}_phone.apk (For a physical phone)"
