# Voxelwild 0.14 — Expanse
Expanse is an original voxel sandbox expansion, not a reproduction of a proprietary game.

## Engine and world
- New generator 5 stores 192 vertical blocks per chunk (three times the previous 64). Sea level is 58 instead of 22. Generators 0–4 still use their historical heights, sea level, terrain algorithms and chunk allocation.
- Continental elevation, smooth river channels, highland relief, deep ocean basins, tall woodland and steppe climates are deterministic from the seed. Winding three-dimensional cave fields and partially flooded underground regions provide more exploration. The existing aquatic ecosystems, wrecks, observatories, currents, and shoreline structures adapt to the new sea level.
- Lamps and Beacon Stones cast baked, occluded local light on adjacent faces. The light solver operates on a worker-side immutable chunk snapshot. The halo covers the full propagation radius, so adjacent chunk seams agree. Mesh generation stops above the highest occupied cell rather than scanning all 192 levels.
- Eight ambient land creatures at most: reedrunners and mossbacks, with dry-ground navigation, line-of-sight hunting, escape behavior and game/hide drops. Creatures are ambient and respawn procedurally; they are not individually stored in save files.
- The Expedition catalog page contains nine new items/blocks. Seven recipes include cooking game, making field wraps, preserving berries, and manufacturing building materials. USE a Field Wrap when wounded. EAT consumes available food. CRAFTS opens a paginated ingredient-aware recipe book; select a recipe, then MAKE. Station requirements still apply.
- Existing farming, armor, crate storage, camp respawn, crafting, fishing, diving, and water-surface rendering are retained.

## Compatibility
New worlds default to Expanse. Existing terrain editions remain selectable. Generator 5 saves cannot be opened by older engines; export backups before moving worlds between editions. The independently signed Android preview uses package com.voxelwild.expanse014 and does not remove installed Homestead or previous editions. The 2 GB project-imposed APK cap remains removed.

## Release criteria
Core Rust tests, native Android compilation, signature checks, same-key upgrade testing, previous edition coexistence, new world launch and reef gameplay, recipe book interaction and stationary water/hotbar frame regression checks on Android 13 and 15 must pass before publication. These tests cannot verify every physical phone, especially a device that has previously shown flashing.

This is an engine expansion, not feature parity with an established commercial sandbox. Full fluid propagation, persistent individual land creatures, multiplayer, redstone-style automation, sophisticated villages, full platform support and comprehensive physical-device qualification remain separate future systems.
