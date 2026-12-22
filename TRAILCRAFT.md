# Trailcraft 0.19.0

Original Voxelwild construction and survival update. New materials and shapes
use the original art atlas and have separate selectable IDs; fluid IDs 116–123
remain reserved. Terrain generation remains Deepwater (7) by default and saves
from generators 0–7 retain their terrain.

- Nine new craftable architecture items: oak, stone and reef half-slabs; a
  timber post; slate column; copper screen; frosted pane; ochre ceramic; pearl lamp.
- Matching lower slabs combine into a full material block on their top face.
  Partial blocks have bounds-based collision and ray selection. The frosted pane
  is opaque; clear transparent panes and waterlogging are not implemented.
- Filter the bag by All, Building, Ocean and Gear. Recipe cards show the input
  materials and output; use Owned only to filter by available ingredients.
- Tools now wear through use and show a durability bar. Worn active tools
  cannot be stored; spare tools can. Older saves initialize durability to full.
- Desktop: K opens the recipe book; I opens the bag. Mobile: CRAFTS and BAG.
- Existing ocean and other terrain generations are preserved.

This release is a separate Android package to prevent prior debug signing
conflicts. Export a backup before switching versions. Older binaries cannot
read world edits containing the new block IDs.
