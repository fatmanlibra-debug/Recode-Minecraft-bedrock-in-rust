# Hearthlands (unreleased, CI pending)

- 27 new original blocks on three new hotbar pages (10 pages, 93 block ids):
  - Hearth: Emberstone, Cinder Brick, Soot Block, Charcoal Block, Forge Lamp, Ash Bed, Slagglass, Kiln Clay, Ember Crystal.
  - Grove: Cedar Log, Cedar Planks, Thatch, Wattle Panel, Hedge, Blossom Hedge, Flagstone, Rush Mat, Peat.
  - Artisan: Indigo, Saffron, Verdant, Crimson and Ivory Tiles, Glazed Mosaic, Brass Block, Pewter Block, Hearth Beacon.
- 27 new built-in recipes (68 total); Forge Lamp, Ember Crystal and Hearth Beacon emit light.
- Saves stay compatible: the existing inventory arrays are unchanged and the new blocks use a fourth, defaulted array.
- Not yet compiled or tested in CI. Run the Android workflow on this branch before merging.

# Tides 0.8.0

- Versioned ocean terrain, five marine habitats, submerged structures and waterlogged vegetation.
- 27 additional block and item types, seven inventory pages, marine creatures, fishing, raft, dive mask, air bell and sponge.
- Stable opaque merged water geometry, underwater visibility and touch dive controls.
- Reef expedition launcher shortcut, Diver workshop pack and backward-compatible save fields.
- See [Tides guide](TIDES.md) for mechanics, recipes, compatibility and release gates.

# 0.7.0 — Frontier development update

- Redesigned native launcher with world settings, instant pack locker, and versions page.
- Three built-in packs; bounded behavior recipe and resource PNG imports.
- 36 placeable blocks, four hotbar pages, 21 recipes, nutrition, oxygen and fall damage.
- Deterministic continental oceans, nine biome types, new ore layers and tree variants.
- Old worlds keep the legacy generator and their existing inventory serialization.
- Separate icon textures, opaque water, safe graphics, bounded chunk uploads and fewer effects.
- Isolated Classic 0.6 edition is built and tested from the previous release tag.

# Changelog

## 0.6.0 — Launcher / Survival development update (CI pending)

- Native Android launcher, six separate world saves, seed/mode/graphics profiles and release history.
- Scoped Bedrock shapeless block-recipe imports and per-world enablement.
- Eighteen placeable blocks, two hotbar pages, material counts, crafting, early hostile nighttime creatures and respawn.
- Correct Android save directory, stable UI atlas, nonoverlapping controls, eased underwater transitions and capped chunk remeshing.
- Online Voxelwild release catalog, selected-version download confirmation, and Windows/Linux compile/test workflows.
- Emulator smoke test now exercises launcher entry; APK size gate added.


## Voxelwild 0.5.0 — Brand and release foundation

- Introduced the Voxelwild game identity and Android display name.
- Added an original Android launcher icon and a public-facing project website.
- Added a GitHub Pages deployment workflow.
- Updated Android package identity to `com.voxelwild.game`.
- Added versioned APK artifact naming and tag-triggered GitHub Releases publishing, gated on both emulator smoke tests.
- Documented current prototype features and a long-term development roadmap.
- Kept feature status explicit: planned systems are not presented as already implemented.

## 0.4.0

- Procedural voxel terrain, chunk meshing, touch controls, block interaction, persistence foundations, and Rhai startup scripts.

