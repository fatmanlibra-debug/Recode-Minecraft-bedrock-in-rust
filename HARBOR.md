# Voxelwild Harbor — 0.17.0
An original Rust voxel survival game for Android, not a Minecraft client or replacement for a Minecraft license.

## Launcher
Home now has a persistent, responsive sidebar, compact selected-world card, recent instances and illustrated resource/behavior pack shelves. Browse supports search, type filters, per-world activation and local imports. Library contains six independent profiles, settings and backups. Versions opens installed archived editions or their release pages. Settings collects storage and game help. The interface uses original artwork and an independent color scheme.

## Game
- Harbor terrain generation 6 adds deterministic timber lodges with crafting stations and stone lookout wayposts. Old terrain IDs 0–5 remain available; existing saves preserve their recorded generator and edits.
- Additional material recipes support more wood variants, stonework, equipment and markers.
- Night enemy spawning avoids nearby luminous blocks. This is a bounded local check, not a complete light propagation model.
- Dedicated MINE and BUILD touch actions use the selected block/tool and the crosshair. The earlier gestures still work. The inventory and recipe modal cancel held controls.
- Hotbar slots, held items and catalog cells use precomputed, immutable image handles. No new icon textures are generated when supplies change.
- Water tops merge only when depth tint is constant. Shallow shoreline gradients and side colors use shared corner calculations. Swimming and surface detection use the same triangulated slope geometry as rendering.

## Release checks
Core Rust tests, Android APK signature and size checks, API 33/35 launcher/game regression tests, portrait and landscape launcher navigation, actual Harbor action controls, survival crafting, underwater expedition and stationary frame analysis. The release workflow publishes only after these checks pass.

This preview is deliberately a separate Android package, so it can coexist with earlier builds without signing conflicts. Export a world from an older version and restore into an unused slot in Harbor. Do not uninstall the previous APK before exporting. Same-package upgrade checks apply to the two Harbor test APKs produced in one run, not all future debug-signing keys. Owner-managed permanent signing is needed for reliably installing every future version over the previous version.

The game is not a complete implementation of modern Minecraft features, Java Edition content, official game worlds, or third-party mod compatibility. The emulator tests do not certify absence of flicker or performance on an individual physical phone.
