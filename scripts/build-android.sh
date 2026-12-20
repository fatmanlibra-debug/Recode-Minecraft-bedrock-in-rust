#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

command -v cargo >/dev/null || { echo "Install Rust: https://rustup.rs"; exit 1; }
command -v cargo-ndk >/dev/null || cargo install cargo-ndk
command -v gradle >/dev/null || { echo "Install Gradle 8.9+ and Android SDK/NDK."; exit 1; }

rustup target add aarch64-linux-android
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release
cd android
gradle --no-daemon assembleDebug
echo "APK: android/app/build/outputs/apk/debug/app-debug.apk"
