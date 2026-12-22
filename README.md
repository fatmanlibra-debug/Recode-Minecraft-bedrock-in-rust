# Voxelwild

**Explore. Build. Shape your world.**

Voxelwild is an independent Rust-powered voxel sandbox for Android, Windows, and Linux. It is built with Bevy and uses original project code and generated assets; it does not include Minecraft/Bedrock source code or Mojang assets.

## Current Android preview: Expanse 0.14.0

[Download the published APK](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases/download/voxelwild-expanse-0.14.0-1/voxelwild-expanse-0.14.0.apk) · [Release notes](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases/tag/voxelwild-expanse-0.14.0-1) · [Source branch](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/tree/expanse-v014)

Expanse adds 192-block terrain, sea level 58, continental rivers and caverns, baked local lighting, land wildlife and an ingredient-aware recipe book. It passed 39 engine tests and Android 13/15 emulator checks; device-specific flicker is not certified. The independent APK can coexist with previous previews.

Estuary 0.15 is in development on [estuary-v015](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/tree/estuary-v015). Its inventory, fluid and launcher updates are not advertised as released until the validation workflow publishes the APK.

The [live project website](https://voxelwild.evenhoneydew4.chatgpt.site) has been updated to show the current release and archive. Windows and Linux packaging are still planned milestones.

## Tides 0.8.0 — released (build 62)

Tides introduces five marine habitats, 27 new block and item types (63 total selectable slots), 41 built-in recipes, four marine creature species, fishing, rafts, diving equipment, sponges, waterlogged plants, procedural wrecks and ruins, and a direct reef expedition option. Blocks and terrain generators from older saves remain stable. See the [Tides guide](TIDES.md) for the full feature and crafting reference.

**Recommended for existing Frontier users:** [Tides independent APK](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases/download/voxelwild-tides-isolated-0.8/voxelwild-tides-0.8-isolated.apk). Android signing certificates differ between the published Frontier and standard Tides APKs. The independent package avoids deleting existing apps or worlds. The coexistence tests on API 33 and 35 confirmed both packages remained installed and Frontier's test file remained unchanged. Export and restore worlds if you want to copy them into Tides.

## Frontier 0.7.0 — released (build 61)

Android launcher Play / Locker / Versions, three instant built-in packs, imported supported data recipes and PNG block textures, isolated Classic 0.6 edition, six local worlds, legacy/new terrain generation, 36 placeable blocks across four pages, nine biome types including broad oceans, food, oxygen, health, fall damage and 21 built-in recipes. New worlds default to Survival. Safe rendering uses independent HUD icon textures, flat opaque water and reduced rendering effects; physical Galaxy A16 testing is still required. See [launcher and pack compatibility](LAUNCHER.md).

## Get Voxelwild

- **Android APK:** [Browse published APKs](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases)
- **Website:** [Voxelwild home](https://voxelwild.evenhoneydew4.chatgpt.site)
- **Classic 0.6:** [Install the independent legacy edition](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases/tag/voxelwild-legacy-0.6)
- **Sample packs:** [Riverstone and Workshop](packs/README.md)
- **Updates:** [Release notes](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases)

Install note: Android may ask you to allow installs from your browser or file manager. Only install APKs published in this repository's Releases.

## Controls

### Desktop
- WASD: move
- Space / Left Shift: rise / descend while swimming or flying
- F: toggle flying
- E / middle click: place; left click: break or attack; right drag: look
- Q: switch block page; R: next recipe; C: craft; H: eat food; G: use selected raft or fishing rod
- F5: save

### Touch
- Drag left side: move
- Drag right side: look
- Tap the look zone: place; hold: break or attack
- BLOCKS: switch page; RECIPE: cycle recipes; MAKE: craft; EAT: eat food; USE: deploy raft or cast a fishing rod; DOWN: dive

Touch controls are still being refined.

## Roadmap

The following milestones describe the next work on the original sandbox after Tides. Partial implementations in 0.7 are called out; unfinished work is not presented as a released feature.

### World and terrain
- [ ] Editable chunk palette and persistent block changes
- [ ] Larger and more varied biomes
- [ ] Mountains, rivers, lakes, beaches, and improved caves
- [ ] Ore distribution, underground features, and structures
- [ ] Better trees, plants, and environmental decoration

### Survival and building
- [ ] Full inventory screen and item stacks (0.7 has per-block counts)
- [ ] Crafting grid, tools, durability, and progression (0.7 has one- and two-input recipes)
- [ ] Richer damage rules and progression balance (0.7 has hunger, oxygen, fall damage, health and respawn)
- [ ] Reliable block targeting, placement, and breaking
- [ ] Furnaces, storage, doors, and interactive blocks

### Living world
- [ ] Passive wildlife and more hostile creature types (0.7 has one nighttime creature)
- [ ] Creature navigation, behaviors, and drops
- [ ] Day/night gameplay and weather
- [ ] Ambient audio, sound effects, and music

### Technology and community
- [ ] Safer, documented mod API with manifests and permissions
- [ ] Mod asset loading and custom block definitions
- [ ] Desktop backup management, save migration, and recovery (0.7 has Android ZIP backup/restore)
- [ ] Multiplayer architecture and dedicated-server research
- [ ] Windows and Linux packaging and release automation

### Quality
- [ ] Galaxy A16 and broader real-device performance profiling
- [ ] Battery-aware quality presets and real-device frame-time profiling (0.7 has Safe, Low and Adaptive presets)
- [ ] Accessibility and reduced-motion settings
- [ ] Save migration and crash recovery
- [ ] Automated gameplay regression tests

## Development and builds

- Rust stable + Cargo
- Bevy 0.15
- Android: Java 17, Android SDK/NDK, Gradle, and cargo-ndk

See [ANDROID_BUILD.md](ANDROID_BUILD.md) for Android build instructions.

## Project status and honesty

Tides build 62 passed [the Android test and publication workflow](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/actions/runs/50670412401), including the 19 Rust unit tests, normal gameplay startup, reef expedition startup, and movement on API 33 and 35. Linux and Windows builds and all 19 unit tests passed. [The separate-install build](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/actions/runs/50670989689) passed coexistence and both emulator gates. Four sampled frames per scenario and emulator had zero change inside the opaque hotbar slot interiors; this does not establish that all flickering is fixed. Both APKs are approximately 32.35 MB.

The Frontier 0.7 and Classic 0.6 Android APKs both passed API 33 and API 35 emulator smoke tests. Frontier tests activated a pack, verified Survival and generator settings, launched gameplay and captured four stationary frames per emulator. The sampled hotbar region was unchanged in those frames. Linux and Windows checks and unit tests passed. The Android build and emulator smoke tests run in GitHub Actions. Emulator success is not a substitute for testing on physical phones. In particular, performance and compatibility on the Samsung Galaxy A16 5G still need real-device verification.

The current prototype includes an early survival loop and simple hostile creatures, but not a complete survival loop, full inventory/crafting, multiplayer, or a production-ready mod sandbox. These are development goals, not advertised existing features.

## License

Project code: MIT. Third-party dependencies retain their respective licenses.

