# Voxelwild 0.8.0 — Tides

Tides is an independent expansion of the original Rust voxel sandbox. It introduces a third world generator, keeping Classic (0) and Frontier (1) terrain algorithms available. New Tides worlds use generator 2.

## Start exploring

- Select an unused world slot, then **PLAY WORLD** with Tides terrain to begin near a coast.
- Alternatively choose **START REEF EXPEDITION**. The game seeks a reef or kelp habitat and starts below the surface with a dive mask and three cured fish; a dry coastal respawn remains available.
- On Android: use the floating joystick and look drag. JUMP swims upward; DOWN dives; SPRINT swims faster. Looking up or down also steers swimming when moving forward. On desktop these are Space, Left Shift, Ctrl, and the movement/look controls.
- BLOCKS cycles seven pages. MAKE crafts the selected recipe, RECIPE rotates its available outputs, EAT restores food, and USE activates a selected raft or fishing rod. Desktop: Q, C, R, H, G.
- Creative mode offers unlimited placeable blocks and instant access to the raft and fishing rod. In Survival, craft equipment and gather the ingredients first.

## Five marine habitats

Sunlit reef, kelp forest, sand shelf, cold sea and deep trench supplement the existing land environments. Seeded terrain includes water-filled underwater caverns, marine plants, submerged ruins and wrecks. Structures are generated in world coordinates so they remain consistent across chunk boundaries.

## Wildlife

Silverfin and Sunscale fish move in small schools; ribbon rays glide; reef stalkers defend deep water against diving Survival players. Aim and hold break to catch a creature, which supplies fish. A fishing rod offers another food source: select the rod, aim at a visible liquid surface from above water, press USE, and wait for a catch.

## Crafting progression (select the first ingredient)

| Equipment | Ingredients |
|---|---|
| Woven reed | 3 kelp or 3 sea grass |
| Braided rope | 4 kelp |
| Raft | 3 woven reed + 2 driftwood |
| Fishing rod | 2 driftwood + 1 braided rope |
| Dive mask | 2 copper ore + 1 woven reed |
| Air bell | 3 reef stone + 2 copper ore |
| Sea salt | 1 saltstone |
| Cured fish | 1 fish + 1 sea salt |
| Dry sponge | 1 soaked sponge + 1 coal |
| Reef masonry | 4 reef stone |
| Shell mosaic | 4 shells + 1 reef stone |
| Sea lamp | 2 reef stone + 1 tide crystal |

The dive mask automatically extends underwater breathing time while in your inventory. An air bell gives air within approximately 2.5 blocks when submerged. The raft is reusable: select it, press USE near open water, steer along the waterline, and jump or use the raft again to pack it. A dry sponge placed in water converts to a soaked sponge and clears a bounded radius-two pocket of pure water; it does not destroy waterlogged plants. Craft it with coal to reuse it.

## Rendering and save compatibility

Water remains opaque, depth-writing and non-animated for predictable mobile rendering. Flat water tops are merged into rectangles. Marine plants use small opaque geometry and remain passable. Underwater fog transitions smoothly; the sky bodies are hidden while submerged. The HUD still uses independent single-mip textures; the expanded atlas is 1088×64 rather than a wide strip.

The original 39 block IDs, two old generator types, and saved inventory arrays are preserved; 27 new block/item types occupy IDs 39–65. Inventory-only gear cannot be placed in the world. A defaulted third inventory array lets Frontier saves load; Tides worlds cannot be faithfully opened with old game executables. Use the launcher's export function before installing a new APK or switching editions.

The Android build is configured to publish only after Rust unit tests and both API 33 and API 35 emulator smoke tests. Each emulator must launch a normal Tides world and a fresh underwater reef expedition. Physical Android hardware and Android 17 need separate testing. No claims of universal flicker elimination or measured frame-rate gains are made.

## Boundaries

Tides has original art and creatures, not assets or executable versions from another game. Water refills locally when adjacent blocks are harvested; there is no global fluid simulation or flowing-water physics. Fishing is timed rather than a rod-and-line physics simulation. The raft is a single-player surface travel mode. Full Bedrock addon APIs, online multiplayer, dynamic lighting and transparent water are outside this release.

## Verified release

Both the [standard APK (build 62)](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases/tag/voxelwild-build-62) and the [independent APK](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases/tag/voxelwild-tides-isolated-0.8) are published. For a phone with Frontier installed, choose the separate APK: the certificate fingerprints of the standard and Frontier APKs differ. Both coexistence tests preserved a Frontier data sentinel and both installations. Linux and Windows each passed all 19 tests; the standard Android workflow gated publication on the same core tests and both emulator tests. Physical Android 17 and device-specific rendering remain unverified.
