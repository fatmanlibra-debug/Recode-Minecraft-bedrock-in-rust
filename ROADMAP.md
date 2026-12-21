# Voxelwild — Development Roadmap

**Goal:** an original voxel sandbox with deep building, exploration, survival and creator tools, targeting Android first and Windows/Linux desktop builds next.

This roadmap is a planning estimate dated December 2026. Dates are targets, not promises. A milestone only counts as complete when the relevant build, launch, gameplay and save checks pass. If work slips, stability takes priority over a calendar date.

## Current baseline — Tides 0.8.0

Released for Android in standard and independently installable editions; Linux and Windows compiled and passed 19 core tests each. Features include:
- Three versioned terrain generators and five new ocean habitats.
- 63 selectable block/item types, seven hotbar pages and 41 built-in recipes.
- Waterlogged plants, procedural wrecks and ruins, four marine creature species.
- Diving, breathing equipment, fishing, rafting, sponge drainage, hunger and health.
- Six local world slots, pack locker, generation selection and export/restore.
- Safe graphics, stable opaque water and merged liquid faces, independent HUD icons.

Remaining: stable private APK signing for seamless upgrades, physical Android 17/Galaxy A16 QA, complete tool/durability and inventory systems, global fluid simulation, broader mod support, native desktop installers and multiplayer.

## Target timeline

### January–February 2027 — Foundation and Android stability
- Fix hotbar, water and remaining rendering instability.
- Improve frame pacing, chunk streaming and memory behavior.
- Validate Android install, launch, background/resume and save/load on physical devices.
- Add reproducible Linux and Windows CI compile checks.
- Add build metadata and regression tests.

**Exit criteria:** repeatable Android launch/save tests; desktop compile checks on both operating systems; known issues documented.

### March–April 2027 — Linux development build
- Produce a native Linux package.
- Test keyboard/mouse input, window resizing, graphics startup and save/load.
- Document runtime dependencies and supported graphics backends.
- Continue inventory, item stack and block interaction foundations.

**Exit criteria:** Linux package launches on a documented test environment and passes basic gameplay/save checks. Only then publish an early Linux test build.

### May–June 2027 — Core gameplay
- Inventory and item stacks.
- Basic crafting recipes and tools.
- Health, damage, healing and respawn foundations.
- Improve world creation, save/load UI and backups.
- Expand terrain and resource distribution.

**Exit criteria:** a player can gather, craft basic items, build, save, quit and resume without losing progress.

### July–August 2027 — Windows development build
- Add Windows CI and native packaging.
- Test graphics startup, keyboard/mouse input, window behavior and save/load.
- Align Windows and Linux gameplay features.
- Implement day/night gameplay foundations and first creature prototype.

**Exit criteria:** Windows package passes launch, controls and save tests on a documented environment. Publish an early test build only after those checks pass.

### September–October 2027 — Survival and living world
- Expand passive and hostile creature behavior.
- Add spawn rules, drops and basic combat.
- Improve caves, resources, lighting, water and environmental details.
- Profile performance on low- and mid-range hardware.

**Exit criteria:** survival and creature systems work together without exceeding defined performance budgets.

### November–December 2027 — Cross-platform alpha and creator tools
- Target a coordinated Android, Linux and Windows alpha if all platform gates pass.
- Start launcher/world selection and version management.
- Implement Bedrock pack import foundations: .mcpack archive inspection, manifest.json validation, UUID/version/dependency checks and a compatibility report.
- Add only explicitly supported pack features to the adapter; unsupported Bedrock APIs must be reported, not silently ignored.

**Exit criteria:** all three platforms install and launch; worlds survive save migration tests; launcher can select a build/world; supported sample packs import with a clear compatibility report.

## Platform plan

| Platform | Current state | Planned delivery |
|---|---|---|
| Android | Prototype pipeline exists; physical-device validation still required | Continue first; stability and performance work in Jan–Feb 2027 |
| Linux | Not yet published | Early development build target: Mar–Apr 2027 |
| Windows | Not yet published | Early development build target: Jul–Aug 2027 |

Desktop targets are native builds, not the Android APK repackaged for a PC. A successful compile alone is not a release: each platform needs launch, controls, save/load and package-install tests.

## Engineering rules

- Preserve existing worlds through versioned save formats and migrations.
- Keep procedural generation deterministic for a given seed and worldgen version.
- Keep expensive chunk generation/meshing off the main frame path and cap queued work.
- Measure frame time, memory, thermals and battery use before increasing mobile visual quality.
- Keep block/item/entity definitions data-driven.
- Treat third-party scripts and packs as untrusted input; validate manifests, constrain capabilities and report unsupported APIs.
- Never advertise a planned feature as shipped.
- Hold a release when required checks fail.

## Release checklist

Every public build should include a version, platform, changelog, package, checksum and known-issues list. Android emulator results and physical-device results must be reported separately. Linux and Windows releases need their own native smoke tests and installation instructions.
