# Tides: Depths — 0.8.1 preview

The target is a substantial independent ocean expansion: exploration, underwater survival, living habitats, treasure progression, combat, water building, and world preservation. Tides 0.8 remains the public release until the preview meets its release gates. Inspired by the breadth of the 2018 aquatic sandbox updates, all designs, names, textures and implementation here are original to Voxelwild.

## Preview implementation

- New opt-in generator 3 adds sealed salvage caches to wrecks and tidal ruins and naturally occurring upwelling vents and sinkwells. Generators 0, 1 and 2 retain their previous terrain rules.
- Break a sealed cache to reclaim copper, gold, a pearl and a tide crystal. The cache cannot be crafted or placed; it is consumed once and its replacement is saved with other world edits. A full inventory leaves the cache intact.
- Acquire a sounding compass, select it and press USE to find an unopened cache within a 240-block search radius. The compass reports an eight-way horizontal bearing and relative depth; it does not load distant chunks.
- Upwelling vents push players and fish upward; sinkwells draw them toward the seabed. A current extends up to eight contiguous water cells. Solid or dry barriers interrupt it. The upwelling replenishes air.
- Dive fins increase normal and sprint swim speeds by 25%. Vertical swimming remains bounded.
- Select a tethered reef spear and press USE to strike a visible marine creature at up to 9 blocks; the attack is rate-limited, does not pass through rock, and uses a short-range gameplay hit rather than a simulated projectile.
- Select a water jar in Survival and press USE while targeting a nearby Silverfin. It exchanges one empty jar for a fish jar; select the latter and use it while aiming at clear water to release the fish and recover the jar. Living fish jars are persisted in the world inventory. Released fish follow the existing distance-based creature lifetime.
- Silverfin and Sunscale now align with nearby fish of the same species, follow their school and maintain separation.
- 8 additional recipes, 9 selectable types, 1 generated-only cache type, and an eighth hotbar page. All rendering uses the existing opaque water and independent HUD icons. No change claims that translucent water or fully dynamic fluids are finished.

### New recipes
| Ingredients | Result |
| --- | --- |
| 3 reef stone + 1 tide crystal | Upwelling vent |
| 3 basalt + 1 iron anchor | Sinkwell |
| 2 iron ore + 1 braided rope | Tethered reef spear |
| 2 clay + 1 pearl | Water jar |
| 1 iron anchor + 1 tide crystal | Sounding compass |
| 2 woven reed + 2 sea salt | Dive fins |
| 3 reef masonry + 1 copper ore | 4 pressure bricks |
| 2 spiral shells | Polished shell |

The separate Android app ID is `com.voxelwild.depthspreview`. It cannot update Frontier, Tides, or the Tides isolated package. The preview also uses a distinct desktop save directory. Restoring a backup into this preview is a copy; do not restore preview worlds into old engines. The new save inventory keeps all old fields and adds a separate defaulted ten-item field.

## Remaining scope for a full aquatic expansion
1. Water simulation: bounded, scheduled fluid updates, general waterlogging for shaped building blocks, fluid source and inventory interactions, stable translucent surfaces, depth sorting and a photosensitivity-oriented regression suite.
2. Ocean ecology: shoreline nesting creatures with a complete lifecycle, a non-hostile guiding animal with treasure-seeking behavior, varied fish habitat selection, original hostile abyss creatures, animated models, creature persistence, aquatic ambient sound with mute controls.
3. Exploration: larger navigable wrecks and submerged ruins, individually seeded loot tables, buried caches, maps with waypoints, a multi-stage deep-sea exploration objective, and glacier/ice fields. No copied structures or assets.
4. Equipment and effects: a projectile weapon with a reclaimable projectile, tool durability, effects from aquatic equipment and reef structures, advanced oxygen mechanics, an inventory UI, fishing timing and loot variety, and surface watercraft physics.
5. Worldbuilding and mods: more building shapes, renewable aquatic plants, survival tool progression, bounded creator data definitions for recipes and loot, validation and compatibility reporting in the pack locker.
6. Stability: preserve every prior generator and inventory schema; verify install coexistence, restore paths, long play sessions, Android device memory, frame pacing and flicker. No full Bedrock compatibility claim.

## Release gates
- Unit tests for legacy migration, generated-only salvage, cache regeneration after looting, current direction and range, line-of-sight, inventory transaction limits, and texture dimensions.
- Rust type check for Android and desktop; Android 13 and 15 smoke tests including a real reef expedition. The preview workflow creates an artifact but never publishes a public release.
- Real Galaxy A16 5G / user-reported Android 17 testing, including water and hotbar stability. Stop testing immediately if severe flashing returns.
- Verify actual APK size (<2 GB), signing certificate, saved-world isolation and sustained performance before publishing the next stable version.
