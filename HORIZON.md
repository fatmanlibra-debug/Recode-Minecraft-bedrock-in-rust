# Voxelwild 0.10.0 — Horizon

This is a visual-focused preview for Voxelwild's own mobile voxel survival game.
All art and layout are original. The goal is the readable, tactile feel of mobile
voxel sandboxes, rather than duplicating another game's artwork or interface.

## Visual changes
- Irregular, seeded mineral and foliage patches replace regular checkerboard clusters.
- Natural block top textures rotate deterministically by world position, independently
  of chunk generation order. Directional side textures and constructed blocks retain
  their orientation. Imported top textures for natural blocks use the same rotations.
- Directional baked fill gives warmer tops, slightly cooler sides and gentle natural variation.
- More restrained camera FOV, brighter daytime sky, longer clear sightlines on land,
  and low-cost, multilobed clouds in the stable graphics preset.
- Stationary opaque water retains its own mipmapped repeat texture and merged geometry.
  Shared corner depth tint makes deeper water darker; this is an approximation, not
  transparency/refraction or animated waves.
- 72 miniature inventory icons are drawn into eight immutable strips. Solid blocks have
  three visible faces; items keep their individual illustrations. The HUD has smaller
  controls, persistent survival meters, compact labels, and gold selection outline.
- The existing 2D HUD camera, Android CPU mesh preparation, FIFO presentation and
  synchronous Android pipelines stay intact. No day/night terrain-material uploads.

## Compatibility
Block IDs, recipes, terrain generators and save structure are unchanged. The launcher
can import prior exported worlds, and Clearwater is listed in Versions. The new
preview uses com.voxelwild.horizon010; earlier temporary signing identities are not
available. It installs alongside Clearwater instead of replacing its private world data.
See SIGNING.md for a permanent owner-managed signing identity. Never uninstall an
existing edition just to install the preview.

## Verification
The release workflow runs core tests, builds ARM64/x86_64 APKs, checks signing,
version codes and the 2 GB ceiling, and performs Android 13/15 emulator tests. Both
install a same-certificate QA upgrade pair, preserve earlier packages and save fixtures,
run land, submerged and water-surface scenes, and sample 12 frames per scene. The
release gate requires both emulators to pass. Physical phone performance and flashing
still need device testing. Static nearby night lighting and opaque water remain intentional
tradeoffs for stability.
