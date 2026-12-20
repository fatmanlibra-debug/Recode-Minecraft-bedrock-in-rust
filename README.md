# Voxelwild

**Explore. Build. Shape your world.**

Voxelwild is an independent Rust-powered voxel sandbox for Android, Windows, and Linux. It is built with Bevy and uses original project code and generated assets; it does not include Minecraft/Bedrock source code or Mojang assets.

## Current release — 0.6.0

This published Android update adds an Android launcher, local world slots, Creative and early Survival gameplay, and scoped behavior-pack recipe imports. See [launcher and compatibility details](LAUNCHER.md). The 0.6.0 APK is published on Releases after Android API 33 and 35 emulator checks.

Current 0.6 source features:

- Original procedural 3D terrain, multiple regions, material layers, and asynchronously generated chunk meshes.
- 18 placeable blocks across two nine-slot hotbar pages; first-person movement, block placement, breaking, and Creative flight.
- Early Survival: per-block inventory counts, resource collection and spending, basic recipes, health, hostile nighttime creatures, melee combat, and respawn.
- Native Android launcher with six local named worlds, seeds, mode and graphics settings, ZIP backup and restore, and a public release-version selector.
- Scoped data-only behavior pack imports for supported shapeless block recipes; see [compatibility limits](LAUNCHER.md).
- Comfort and Low graphics profiles, dedicated UI texture, improved water transitions, capped remeshing, and touch control updates targeting flicker and frame pacing.
- Local save/load of world edits; ARM64 and x86_64 Android packaging and automated emulator smoke tests.
- Windows and Linux native compilation checks and core tests; desktop distributable packages remain planned.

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

The following milestones describe the next work on the original sandbox. Partial implementations in 0.6 are called out; unfinished work is not presented as a released feature.

### World and terrain
- [ ] Editable chunk palette and persistent block changes
- [ ] Larger and more varied biomes
- [ ] Mountains, rivers, lakes, beaches, and improved caves
- [ ] Ore distribution, underground features, and structures
- [ ] Better trees, plants, and environmental decoration

### Survival and building
- [ ] Full inventory screen and item stacks (0.6 has per-block counts)
- [ ] Crafting grid, tools, durability, and progression (0.6 has basic recipes)
- [ ] Hunger, richer damage rules, and progression balance (0.6 has health and respawn)
- [ ] Reliable block targeting, placement, and breaking
- [ ] Furnaces, storage, doors, and interactive blocks

### Living world
- [ ] Passive wildlife and more hostile creature types (0.6 has one nighttime creature)
- [ ] Creature navigation, behaviors, and drops
- [ ] Day/night gameplay and weather
- [ ] Ambient audio, sound effects, and music

### Technology and community
- [ ] Safer, documented mod API with manifests and permissions
- [ ] Mod asset loading and custom block definitions
- [ ] Desktop backup management, save migration, and recovery (0.6 has Android ZIP backup/restore)
- [ ] Multiplayer architecture and dedicated-server research
- [ ] Windows and Linux packaging and release automation

### Quality
- [ ] Galaxy A16 and broader real-device performance profiling
- [ ] Battery-aware quality presets and real-device frame-time profiling (0.6 has fixed and adaptive presets)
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
