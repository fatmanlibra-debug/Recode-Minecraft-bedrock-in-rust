$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw "Install Rust from https://rustup.rs" }
if (-not (Get-Command gradle -ErrorAction SilentlyContinue)) { throw "Install Gradle 8.9+ and Android SDK/NDK." }
rustup target add aarch64-linux-android
if (-not (Get-Command cargo-ndk -ErrorAction SilentlyContinue)) { cargo install cargo-ndk }
cargo ndk -t arm64-v8a -o android/app/src/main/jniLibs build --release
Push-Location android
gradle --no-daemon assembleDebug
Pop-Location
Write-Host "APK: android/app/build/outputs/apk/debug/app-debug.apk"
