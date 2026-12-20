# Voxelwild

**Explore. Build. Shape your world.**

Voxelwild is an independent Rust-powered voxel sandbox for Android, Windows, and Linux. It is built with Bevy and uses original project code and generated assets; it does not include Minecraft/Bedrock source code or Mojang assets.

## Frontier 0.7.0 source — build verification in progress

Android launcher Play / Locker / Versions, three instant built-in packs, imported supported data recipes and PNG block textures, isolated Classic 0.6 edition workflow, six local worlds, legacy/new terrain generation, 36 placeable blocks across four pages, nine biome types including broad oceans, food, oxygen, health, fall damage and 21 built-in recipes. New worlds default to Survival. Safe rendering uses independent HUD icon textures, flat opaque water and reduced rendering effects; physical Galaxy A16 testing is still required. See [launcher and pack compatibility](LAUNCHER.md).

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

