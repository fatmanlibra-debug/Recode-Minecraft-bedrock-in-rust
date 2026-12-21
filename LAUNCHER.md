# Voxelwild 0.8 — launcher and content compatibility

## Play
Choose one of six worlds, name it, choose the seed, Creative or Survival, and Classic (0.6 terrain) Frontier (0.7 continental terrain), or Tides (0.8 aquatic terrain). New worlds default to Tides Survival. Start Reef Expedition is available on unused slots, and begins underwater with a dive mask and cured fish. Existing worlds lock their mode, seed and generator to preserve saves. Safe graphics is the default: separate opaque icon textures, no fullscreen translucent water overlay, no held-block draw or selection gizmos, no clouds or blended stars, fixed three-chunk view. Low and Adaptive are alternatives.

## Locker
The built-in Trailcraft and Diver workshop behavior packs add recipes. Amber woodland and Coastal stone provide original texture palettes. Tap **Install & activate** to enable any built-in pack for that world; no network download is needed. Tap **Deactivate** to remove the override at next launch. Imported packs can be deleted from all worlds. Multiple packs are applied in locker order; the last resource override for a tile wins.

Use **Import behavior or resource pack** to select a local unencrypted .mcpack or .zip with a root Bedrock format-2 manifest. Supported data: shapeless crafting-table recipes with one or two recognized block types, bounded counts and a known block result. Supported textures: recognized PNG names under textures/blocks/ (16–512 square; converted to canonical opaque 16×16 pixels); water uses a flat average color for stability. Does not execute scripts, custom entities, functions, custom block definitions, nested .mcaddons, arbitrary atlas mappings or unsupported APIs. The import rejects unsafe archive paths and expanded archives over the bounded limit. Imported packs with no supported content are rejected.

## Versions
Versions lists real public Voxelwild releases. Android requires user confirmation for APK installation and may reject standard-app downgrades or different signatures. The Classic 0.6.0 edition is built from the pinned 0.6 tag, with a separate application ID and save directory. The separate edition has passed both emulator gates and is published. Select **Open or install Classic edition**. After one Android installation, it launches from the Versions page. It does not overwrite the current edition or share save files. Do not put a newer save into the Classic app. Export important worlds before changing editions.

## Controls
Survival: collect resources, switch the seven hotbar pages with BLOCKS or Q; select an input block; RECIPE/R cycles recipes; MAKE/C crafts. EAT/H consumes available food. JUMP/Space ascends in water, DOWN/Shift dives, SPRINT/Ctrl swims faster, and USE/G activates the selected raft or fishing rod. Health, food, air and biome appear on the HUD. Creative ignores inventory spending and allows flight. Use the Safe graphics profile first on low-end phones.

## Test status
[Frontier release](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases/tag/voxelwild-build-61) · [Classic release](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases/tag/voxelwild-legacy-0.6) · [Sample import packs](packs/README.md)
The Android workflow only publishes after Android 13 and 15 smoke tests. Tests activate Trailcraft in the native locker, confirm its recipe and the Frontier Survival profile in the game's launch settings, launch the game, and retain screenshots. Both API 33 and 35 tests passed. The sampled hotbar area stayed unchanged across four stationary frames per emulator; moving scenes, water under real-device GPU conditions and physical Galaxy A16 flicker/FPS remain separately unverified.

## Tides installation
The standard APK and Frontier have different signing certificates. The [Tides independent APK](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/releases/download/voxelwild-tides-isolated-0.8/voxelwild-tides-0.8-isolated.apk) has package ID `com.voxelwild.tides08`. Both emulator tests installed Frontier and the independent app side by side and confirmed Frontier test data was undisturbed. Export each important Frontier world, then restore it into an unused slot in the independent app. An existing world keeps its original generator. To discover new Tides terrain, create a new world.

[Tides gameplay guide](TIDES.md) · [API 33 and 35 Tides build results](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/actions/runs/50670412401) · [Independent app tests](https://github.com/fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust/actions/runs/50670989689)
