# Android Build — Voxelwild

Voxelwild builds as an Android GameActivity application with a Rust/Bevy native library.

## Automated build

The **Build Android APK** GitHub Actions workflow:
1. Builds the ARM64 and x86_64 Rust libraries.
2. Packages the native dependencies.
3. Builds the Android debug APK.
4. Runs emulator launch smoke tests on Android API 33 and 35.
5. Publishes the APK to GitHub Releases when a version tag such as `v0.5.0` is pushed, but only after both smoke tests pass.

The build artifact is named `voxelwild-android.apk`. The release APK is currently a debug-signed APK intended for direct testing, not Play Store distribution.

## Local requirements

- Rust stable
- Android SDK and NDK 27.2.12479018
- Java 17
- Gradle 8.10+
- `cargo-ndk`

Linux/macOS:

```bash
chmod +x scripts/build-android.sh
./scripts/build-android.sh
```

Windows PowerShell:

```powershell
./scripts/build-android.ps1
```

Expected APK: `android/app/build/outputs/apk/debug/app-debug.apk`.

## Device compatibility

The automated emulator tests are useful startup checks, but do not guarantee behavior on every phone. The Samsung Galaxy A16 5G still needs physical-device validation for startup, graphics-driver compatibility, thermals, battery use, and sustained frame rate.

## Website

The public website is deployed from the `docs/` directory using GitHub Pages. If Pages has not previously been enabled for this repository, set **Settings → Pages → Build and deployment → Source: GitHub Actions** once.

## Tides release verification and signing

The 0.8 build workflow publishes a numbered tag from main only after Rust core tests plus Android API 33 and 35 land and reef smoke tests. Both Tides release APKs are around 32.35 MB and under the 2 GB limit. The [independent package workflow](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/actions/runs/50670989689) tested co-installation with Frontier. Do not uninstall the existing app just to force a signature-mismatched update. A persistent private release signing key is a future engineering requirement; do not publish a private key in the repository.

Official project site: https://voxelwild.evenhoneydew4.chatgpt.site
