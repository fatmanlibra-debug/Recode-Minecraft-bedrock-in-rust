# Android APK build

This project contains an Android GameActivity/Gradle wrapper for the Bevy Rust application and a GitHub Actions workflow that can produce an ARM64 debug APK.

## Requirements for a local build

- Rust stable toolchain
- Android Studio and Android SDK
- Android NDK (install with SDK Manager)
- Java 17
- Gradle 8.9+
- `cargo-ndk`

Set `ANDROID_HOME` and `ANDROID_NDK_HOME`, then run:

Linux/macOS:
```bash
chmod +x scripts/build-android.sh
./scripts/build-android.sh
```

Windows PowerShell:
```powershell
./scripts/build-android.ps1
```

Expected APK:
`android/app/build/outputs/apk/debug/app-debug.apk`

## GitHub Actions build

1. Create a GitHub repository.
2. Upload/push the contents of this project.
3. Open **Actions**.
4. Choose **Build Android APK**.
5. Click **Run workflow**.
6. Download the artifact named `rust-voxel-sandbox-android-apk`.

The workflow targets `arm64-v8a`, suitable for most modern Android phones/tablets. The output is a debug APK for testing, not a Play Store release.

## Status and caveats

The Android wrapper is prepared but has not been built or tested on a device in the current environment. A build needs Android SDK/NDK and Rust tooling. This source still represents an early voxel sandbox prototype, not a finished feature-complete Minecraft replacement. Touch controls are prototype drag/tap zones. The world has procedural 3D voxel terrain and face culling, but does not yet support editing the terrain chunk data with tools.
