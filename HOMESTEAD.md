# Voxelwild 0.13 — Homestead

Voxelwild is an original voxel exploration game, with its own terrain, art, items and interfaces. This release expands the Archipelago edition rather than changing its terrain generator or replacing earlier installed editions.

## Homesteading
- Craft a cultivator; aim at open grass or dirt and press USE to prepare soil. Aim at prepared soil with sungrain seeds selected and press USE to plant.
- Grow crops outdoors within four blocks horizontally of water. Growth advances during daylight in nearby loaded chunks. Harvest ripe crops for grain and seeds; grain becomes flatbread.
- Craft and place a supply crate. Aim at it with a selected inventory item and press USE to deposit up to ten; MAKE withdraws up to ten of that selected item. A crate holds nine distinct types, up to 99 of each. Empty a crate before mining it.
- Place a camp mat in a safe, open location and press USE to register a respawn point.
- Equip crafted reed or iron protective vests using USE; they reduce creature melee damage while owned.
- Open the catalog and select Homestead for nine new placeable blocks or items/tools. Crop growth stages are world-managed rather than selectable.
- Existing save format is extended with defaulted fields for armor, crops, crate contents and camp markers. Preserve backups before transferring worlds between editions.

## Downloads and safety
The previous project-imposed 2 GB APK size cap is removed; CI reports actual package sizes instead. Android, distribution and device storage constraints still apply. Bounded archive inflation, parsing and world limits remain for memory and malicious-pack protection. This does not establish a target to inflate app size. Preview editions install independently because old signing keys are not available; do not uninstall an earlier edition to install this build.

## Release qualification
The release workflow requires Rust core tests, signed APK verification, Android API 33 and 35 same-key upgrade and previous-edition coexistence, actual reef gameplay, stationary hotbar/water frame sampling, and direct catalog navigation. These checks cannot guarantee flicker-free output on all devices. The Galaxy A16 5G remains a required physical-device validation target.
