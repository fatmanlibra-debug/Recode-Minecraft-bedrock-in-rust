# Voxelwild

**Explore. Build. Shape your world.**

Voxelwild is an independent Rust-powered voxel sandbox for Android, Windows, and Linux. It is built with Bevy and uses original project code and generated assets; it does not include Minecraft/Bedrock source code or Mojang assets.

## Current source — 0.6.0 (release pending CI)

This development update adds an Android launcher, local world slots, Creative and early Survival gameplay, and scoped behavior-pack recipe imports. See [launcher and compatibility details](LAUNCHER.md). The last verified public APK remains available on Releases.

Existing foundation:

- Procedural 3D voxel terrain with plains, forest, and desert regions.
- Chunk meshing with hidden-face removal and asynchronous chunk work.
- Grass, dirt, stone, sand, logs, leaves, planks, bricks, water, snow, bedrock, coal, and iron blocks.
- Basic first-person movement, flying, block placement and breaking.
- Mobile touch movement/look and touch action zones.
- A nine-slot block hotbar.
- Local save/load of placed world edits.
- Startup Rhai mod scripts and block metadata registration.
- ARM64 Android packaging and automated emulator smoke tests.

## Get Voxelwild

- **Android APK:** [Download the latest release](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases/latest)
- **Website:** [Voxelwild home](https://voxelwild.evenhoneydew4.chatgpt.site)
- **Updates:** [Release notes](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases)

Install note: Android may ask you to allow installs from your browser or file manager. Only install APKs published in this repository's Releases.

## Controls

### Desktop
- WASD: move
- Space / Left Shift: rise / descend while flying
- F: toggle flying
- E / middle click: place; left click: break or attack; right drag: look
- Q: switch block page; C: craft in Survival
- F5: save

### Touch
- Drag left side: move
- Drag right side: look
- Tap the look zone: place; hold: break or attack
- BLOCKS: switch page; CRAFT: craft in Survival

Touch controls are still being refined.

## Roadmap

The roadmap is ambitious, but every item below is **planned** until it appears in a release note.

### World and terrain
- [ ] Editable chunk palette and persistent block changes
- [ ] Larger and more varied biomes
- [ ] Mountains, rivers, lakes, beaches, and improved caves
- [ ] Ore distribution, underground features, and structures
- [ ] Better trees, plants, and environmental decoration

### Survival and building
- [ ] Proper inventory and item stacks
- [ ] Crafting, tools, durability, and progression
- [ ] Health, hunger, damage, and respawning
- [ ] Reliable block targeting, placement, and breaking
- [ ] Furnaces, storage, doors, and interactive blocks

### Living world
- [ ] Passive wildlife and hostile creatures
- [ ] Creature navigation, behaviors, and drops
- [ ] Day/night gameplay and weather
- [ ] Ambient audio, sound effects, and music

### Technology and community
- [ ] Safer, documented mod API with manifests and permissions
- [ ] Mod asset loading and custom block definitions
- [ ] World import/export and backup tools
- [ ] Multiplayer architecture and dedicated-server research
- [ ] Windows and Linux packaging and release automation

### Quality
- [ ] Galaxy A16 and broader real-device performance profiling
- [ ] Graphics settings and battery-aware quality presets
- [ ] Accessibility and reduced-motion settings
- [ ] Save migration and crash recovery
- [ ] Automated gameplay regression tests

## Development and builds

- Rust stable + Cargo
- Bevy 0.15
- Android: Java 17, Android SDK/NDK, Gradle, and cargo-ndk

See [ANDROID_BUILD.md](ANDROID_BUILD.md) for Android build instructions.

## Project status and honesty

The Android build and emulator smoke tests run in GitHub Actions. Emulator success is not a substitute for testing on physical phones. In particular, performance and compatibility on the Samsung Galaxy A16 5G still need real-device verification.

The current prototype includes an early survival loop and simple hostile creatures, but not a complete survival loop, full inventory/crafting, multiplayer, or a production-ready mod sandbox. These are development goals, not advertised existing features.

## License

Project code: MIT. Third-party dependencies retain their respective licenses.
