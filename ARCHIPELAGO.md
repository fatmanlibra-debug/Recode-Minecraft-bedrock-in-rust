# Voxelwild 0.12.0 — Archipelago

Original mobile voxel survival preview. This is an independent game, not an official Minecraft product or implementation of its proprietary content.

## World and survival
- New generator ID 4: additional island chains, dry coastal terrain and shallow blue lagoons. Coastal shelters contain salvageable materials, benches and kilns; marine ruins and compass coordinates use the same generator as their world.
- IDs 0–75 and terrain generators 0–3 are retained. IDs 76–93 are new, giving 90 selectable blocks/items over ten pages (94 total IDs including air, water, bedrock and generated-only treasure). New material textures are original 16px tiles.
- New mining progression: hold on rock and logs to collect materials, craft a handle and stone pick, smelt iron and copper near a field kiln, then craft improved tools near a crafting bench. Higher-tier ores require a suitable pick. No durability or timed furnace queue in this preview.
- Workbench and kiln are ordinary placeable blocks whose proximity gates relevant recipes. New recipes use the existing bounded one/two-kind inventory crafting system.
- New sea glass is an opaque decorative block, not transparent glass. New metal, shell, reed, moss, coral and slate decorative materials; kelp cakes restore food.
- Improved swim movement along camera pitch; Shellback and Needlefish spawn in the new terrain edition, bounded by the existing creature cap. Night crawlers have multi-part silhouettes and the cutlass improves melee damage. Marine life and mobs are transient, not stored individually.
- The in-world BLOCKS button now opens a direct ten-page catalog. Touch a page to select it, or touch outside to close. This is a page picker rather than a full drag-and-drop inventory.

## Launcher
- Forest-and-coast color identity, selected-world summary, quick world creation with randomized or manual seeds, five distinct terrain generations.
- Search and filter the pack catalog, one-touch install and activation for the nine bundled original packs, single active palette with custom texture overrides. Imported block textures and constrained one/two-kind recipes are supported; shaped recipes convert to ingredient counts rather than grids. No script or arbitrary entity execution.
- Installed edition shortcuts, release archive, world export and non-overwriting restore. Pack data is not included in world backups; import packs separately in the destination app.
- Existing worlds retain their generation. New-version worlds are not guaranteed readable by earlier editions after using new block IDs; keep the original backup.

## Android
- Isolated preview package com.voxelwild.archipelago012, versionCode 17. Previous debug certificates are unavailable; Meadow and older builds remain side by side. For permanent in-place upgrades use the owner-managed signing procedure in SIGNING.md.
- Release publication is gated on core tests, native ARM64/x86_64 builds, package and signature checks, same-certificate upgrade, coexistence with real Meadow/Horizon APKs and available older editions, Android API 33/35 smoke, stationary water and hotbar sequences, viewmodel and day/night checks, and catalog navigation.
- No full equivalence to any commercial game version is claimed. Water stays opaque and stationary for stability. Actual Android 17/Galaxy A16 frame rate and photosensitivity-related flicker remain unverified on physical hardware.
