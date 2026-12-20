# Voxelwild — Development Roadmap

**North star:** an original, cross-platform voxel sandbox with the creative freedom, systemic depth, and sense of discovery associated with the modern block-sandbox genre. We will build toward that breadth in a technically sound order, rather than adding disconnected features or claiming parity before it exists.

This roadmap is intentionally outcome-based. A milestone is complete only when its acceptance checks pass on supported platforms. Dates are not promised until build and device-testing capacity is known.

## Development principles

- **Playable first:** every major system should improve an actual playable loop.
- **Mobile is a first-class platform:** touch controls, memory, heat, battery, and frame pacing are design constraints, not afterthoughts.
- **Stable worlds:** saves must survive updates, world edits must not disappear, and new world formats need migrations and backups.
- **Consistent content data:** blocks, items, tools, recipes, entities, and loot should be data-driven.
- **Creator freedom:** expose documented, permission-scoped modding interfaces; do not run untrusted scripts with unrestricted filesystem or network access.
- **Original identity:** all code, art, sounds, names, and world content are original or appropriately licensed.

## Milestone sequence

### 0 — Reliable foundation
- [ ] Fix Android package identity, launch and smoke-test consistency.
- [ ] Publish reproducible Android builds and Windows/Linux build checks.
- [ ] Establish crash logs, build metadata, and automated regression tests.
- [ ] Measure frame time, memory, chunk generation time, and APK size.
- [ ] Verify install, launch, background/resume, and save behavior on a physical Android phone.

**Exit check:** clean builds and repeatable launch/save smoke tests; no release is published if a required check fails.

### 1 — World and rendering
- [ ] Deterministic world seeds and versioned generation.
- [ ] Expand terrain: mountains, beaches, rivers, lakes, caves, and varied coastlines.
- [ ] Improve chunk meshing, face culling, ambient occlusion, lighting, and material consistency.
- [ ] Add view-distance controls, occlusion/frustum culling, mesh budgets, and memory limits.
- [ ] Add weather and a smooth day/night cycle with low-flicker visual effects.

**Exit check:** same seed produces the same terrain; chunk boundaries remain watertight; stable frame pacing under a defined mobile test scene.

### 2 — Building and world tools
- [ ] Reliable block targeting and placement validation.
- [ ] Full hotbar and inventory interactions.
- [ ] Tool classes, durability, mining speed, and correct drops.
- [ ] Creative mode with flight, item access, and world editing.
- [ ] Undo-safe world edits, autosave, manual saves, backups, and recovery.

**Exit check:** players can build, mine, save, quit, relaunch, and find their edits intact.

### 3 — Survival loop
- [ ] Health, damage, healing, food, and hunger.
- [ ] Item stacks, equipment slots, armor, and tool progression.
- [ ] Crafting recipes and a usable crafting interface.
- [ ] Furnaces, fuel, smelting, storage, and interactive blocks.
- [ ] Respawn, difficulty settings, and configurable world rules.

**Exit check:** a complete early-game loop works without debug commands.

### 4 — Biomes, resources, and discovery
- [ ] Distinct biome climates, vegetation, and terrain palettes.
- [ ] Ore distribution, underground resources, and cave variations.
- [ ] Trees, crops, farming, and renewable resources.
- [ ] Rivers, oceans, underwater exploration, and environmental hazards.
- [ ] Structures, ruins, treasure, and points of interest.

**Exit check:** exploration reliably reveals useful resources and varied locations, not just cosmetic terrain swaps.

### 5 — Creatures and world simulation
- [ ] Passive wildlife with readable behaviors.
- [ ] Hostile creatures, navigation, combat, and drops.
- [ ] Spawn rules by biome, light, time, and difficulty.
- [ ] Animal interaction and breeding where appropriate.
- [ ] Soundscape, particles, weather, and accessible visual settings.

**Exit check:** entities behave consistently, respect performance budgets, and do not overwhelm mobile devices.

### 6 — Multiplayer foundations
- [ ] Define authoritative simulation and network protocol.
- [ ] Server/client separation and version negotiation.
- [ ] Private hosted worlds before public discovery.
- [ ] Player synchronization, block edits, inventory, and entity replication.
- [ ] Reconnect, permissions, moderation, and anti-griefing controls.

**Exit check:** small private sessions remain consistent under latency and reconnect tests. Multiplayer is deliberately later because it depends on stable world, entity, and inventory systems.

### 7 — Creator and modding ecosystem
- [ ] Versioned block, item, recipe, biome, entity, and loot definitions.
- [ ] Documented mod manifest and dependency/version checks.
- [ ] Sandboxed scripting with explicit capabilities and resource limits.
- [ ] Custom textures, models, sounds, and UI assets.
- [ ] Mod profiles, conflict reporting, and safe world backups.

**Exit check:** a third-party sample mod can add a block, recipe, and simple entity using documented APIs without modifying engine source.

### 8 — Content depth and polish
- [ ] More structures, progression goals, equipment, and decorative blocks.
- [ ] Accessibility, remappable controls, subtitles, and UI scaling.
- [ ] Graphics presets and performance profiles for low-, mid-, and high-end devices.
- [ ] Localization, onboarding, tutorials, and settings.
- [ ] Windows/Linux parity, packaging, crash reporting, and release notes.

**Exit check:** a polished, stable sandbox experience with a meaningful range of activities across supported platforms.

## Release discipline

Each update should contain a small, testable group of improvements. We will not label a planned feature as shipped. Android releases must include a version, changelog, APK, checksum, and successful emulator launch checks; physical-device checks will be reported separately. If a check fails, the release is held while the failure is fixed.

## Current status

Voxelwild remains an early prototype. Existing foundations include Rust/Bevy rendering, procedural terrain, chunk-based world construction, basic block interaction, mobile controls, and early persistence/modding work. The roadmap above describes intended work, not features already delivered.
