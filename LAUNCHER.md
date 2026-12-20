# Voxelwild 0.6.0 launcher and compatibility guide

## Android launcher

Choose one of six local worlds, rename it, enter a 32-bit unsigned seed, choose Creative or Survival, and select fixed Comfort/Low or Adaptive graphics. Existing saves and new game sessions lock seed and mode. World 1 uses world.ron; other worlds use separate files. The version manager retrieves the actual public GitHub release catalog and offers manual downloads of published Android APK versions under the size limit; it does not automatically install or launch official Bedrock builds, or install multiple builds side by side.

Export a world (up to 16 MB) as a ZIP backup containing its profile and RON save, and restore it only into an unused slot. Imported pack metadata is not included; re-import and enable packs as needed. The Rust engine validates RON on game launch.

## Behavior packs

Import an unencrypted ZIP-format .mcpack or .zip with a root Bedrock format-2 manifest.json and data module. Imports are bounded, data-only and never extracted or executed. The launcher stores supported recipe metadata and enables it per world. Supported subset: minecraft:recipe_shapeless, crafting_table tag, one kind of known block (total 1–64), one known block result (1–64), no metadata variants. Grass block, dirt, stone, cobblestone, sand, oak log/leaves/planks, brick block, snow, coal/iron ore, gravel, clay, sandstone, deepslate (mapped to slate), copper ore and moss block are recognized. Unknown recipes, custom blocks, entities, scripts, functions, resource packs and nested .mcaddon bundles are not supported. Packs with no supported recipes cannot be enabled. Imported recipes are validated again in Rust. Select an ingredient and press CRAFT or C to craft the first affordable recipe. Creative does not spend materials.

## Gameplay

Q / BLOCKS switches between two nine-slot pages. Creative has unlimited blocks and flying. Survival has per-block material counts, mining, placement that spends inventory, crafting, 20 health, capped nighttime creatures, melee combat and respawn. Creature graphics and navigation are basic. No full crafting grid, hunger, progression, multiplayer or universal pack compatibility yet.

## Rendering and quality

A single-mip UI atlas, non-overlapping hotbar and movement controls, smoother water transitions, capped remeshing and stale-result rejection target the reported flickering and frame pacing. Comfort and Low use fixed distances. Some newly generated terrain materials change; edited blocks keep their original IDs. Physical Galaxy A16 testing remains required.

Android CI verifies the launcher, native game foreground, logs and 2,000,000,000-byte APK limit. Publishing requires both emulator tests. A source commit is not a verified APK. Debug builds may use different signatures; Android may reject an update. Do not uninstall a saved world without a backup.
