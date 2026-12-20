# Rust Voxel Sandbox 0.4

An original, cross-platform Rust voxel sandbox project for Android, Windows, and Linux. This is an independent project and does not contain Minecraft/Bedrock source code or Mojang assets.

## Implemented in this source snapshot

- Bevy 0.15 application and 3D rendering.
- Procedurally generated **3D block voxel chunks** (16 × 32 × 16).
- Surface blocks and subsurface dirt/stone layers.
- Face culling: only voxel faces adjacent to air are emitted.
- Procedural OpenSimplex terrain with a deterministic seed.
- Free-fly desktop controls.
- Basic mobile touch movement and camera drag controls.
- Tap zones for placing and removing test blocks.
- Place/remove test blocks on desktop using F/G.
- Save/load placed block records using F5/F9 and an app data directory.
- Rhai startup mod loader and block metadata registration.
- Android GameActivity/Gradle wrapper and ARM64 APK build workflow.

## Controls

**Desktop**
- WASD: fly relative to camera
- Space / Left Shift: rise / descend
- F: place a test block in front of the camera
- G: remove the nearest placed test block in the camera direction
- F5: save placed blocks
- F9: reload placed blocks

**Touchscreen**
- Drag on the left side: move
- Drag on the right side: look around
- Tap bottom-right: place a test block
- Tap top-right: remove a nearby test block

Touch zones are deliberately simple prototype controls, not a polished virtual joystick/HUD.

## Build desktop

Install Rust stable, then run:

```bash
cargo run
```

Release build:

```bash
cargo build --release
```

Linux may need Bevy/wgpu system dependencies (Vulkan drivers, udev, ALSA, and X11/Wayland development libraries).

## Build Android APK

See [ANDROID_BUILD.md](ANDROID_BUILD.md).

The project includes a GameActivity launcher, Gradle wrapper configuration, an ARM64 Rust native-library build script, and a GitHub Actions workflow that uploads a debug APK artifact.

Local requirements:
- Rust stable
- Android Studio / SDK
- Android NDK
- Java 17
- Gradle 8.9+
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

Expected output:
`android/app/build/outputs/apk/debug/app-debug.apk`

**Important:** This package has not been compiled or run on a physical Android device in this environment. The APK build still must be executed with the Android SDK/NDK and a Rust toolchain. The GitHub Actions workflow can perform that build after the project is pushed to a GitHub repository.

## Modding

Add a `.rhai` file under `mods/`:

```rhai
log("Loaded my first mod");
register_block("ruby_ore", 4.0);
```

Scripts are evaluated at startup. Current registered blocks are metadata only and are not yet connected to the chunk palette or in-world block placement. Only install trusted scripts: a production mod sandbox still needs permission prompts, execution quotas, manifests, asset APIs, and compatibility rules.

## Known limitations — this is not yet a complete commercial game

- No full player collision, gravity, jumping, or first-person mouse capture.
- No real inventory, crafting, survival progression, mobs, fluids, redstone, lighting propagation, or audio.
- Placed blocks are a separate prototype layer and do not yet edit the generated chunk voxel data.
- Chunk streaming is currently a fixed initial area, not infinite streaming.
- No multiplayer or dedicated server.
- No polished touch HUD.
- Android packaging and GPU compatibility have not been device-tested.
- The Android workflow targets `arm64-v8a`; other ABIs need additional testing.

## Structure

```text
src/
  main.rs
  gameplay.rs
  persistence.rs
  mods.rs
  world/
    mod.rs
    terrain.rs
android/
  app/
  build.gradle
  settings.gradle
scripts/
  build-android.sh
  build-android.ps1
mods/
  example.rhai
```

## License

Project code: MIT. Third-party dependencies retain their respective licenses.
