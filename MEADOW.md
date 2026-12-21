# Voxelwild 0.11.0 — Meadow

## Visual scope
- Original first-person view-model: an illustrated gloved arm with the currently
  available block or item, rendered into one of 73 immutable 64x64 images. The
  empty-hand image is used in survival when the selected inventory stack is empty.
  It uses the existing 2D overlay camera, with no extra 3D camera or animated shader.
- Grass tufts and occasional copper/yellow or rose-colored wildflowers are built
  into terrain meshes as small opaque shapes. Selection is deterministic in world
  coordinates. They are non-colliding, purely decorative, and removed when the
  voxel beneath is mined or the space is covered. No new block IDs or terrain
  generator revision is introduced.
- Nearby world lighting darkens at night using a bounded (0–34%) UI layer below
  the hotbar and touch controls. This is approximated ambient dimming rather than
  dynamic local lighting; the world remains readable and the HUD is not dimmed.
- High-contrast crosshair; corrected ASCII text separators; right-hand area kept
  separate from the inventory strip. Existing static, opaque water and pipeline
  stability safeguards are retained.
- Cached per-block natural shading calculations reduce redundant meshing work.

## Compatibility and release
This preview uses com.voxelwild.meadow011 because prior debug signing identities
are unavailable. It installs separately from Horizon and the other editions.
Export worlds in the old launcher, then restore into an empty slot in Meadow.
Keep older installations and see SIGNING.md for the permanent signing workflow.
Existing save structure, world generation, recipes and resource packs are unchanged.

CI must pass core tests, ARM64/x86_64 Android compilation, signature/package/size
checks, same-certificate QA upgrade, Horizon and available older app coexistence, and Android 13/15 gameplay
on land, below water, above water and at night. The controlled scene additionally
tests the actual touch-driven held-item change and day/night luminance. Only then
does the preview publish. Physical-device flicker and FPS remain unknown; no
photosensitivity safety guarantee is made.

Older archive fixtures are optional only if both authenticated and public downloads are unavailable; the immediate Horizon build is mandatory and has a publishing-artifact fallback. Logs identify exactly which earlier editions were installed and verified.
