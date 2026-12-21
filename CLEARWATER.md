# Voxelwild 0.9.0 Clearwater

## Visual overhaul
* Android uses synchronous render pipeline compilation, explicit FIFO presentation and CPU mesh instance preparation instead of GPU-driven instance preparation. Desktop keeps GPU instance preparation.
* The HUD runs on its own overlay camera. Eight immutable, precomposited hotbar page textures replace nine individually bound slot textures; only the selected outline, counts and page switch can change.
* Water writes depth in an opaque pass using a stationary, repeating ripple texture with a five-level mip chain. Surface UVs are aligned at chunk boundaries. Solid and water materials no longer mutate during day/night or immersion. Sky and fog still transition; terrain close to the player retains baked shading, rather than changing material brightness at night in this release.
* All 77 original 16x16 texture IDs are redrawn, using material-specific rock clusters, wood grain, leaves, ore veins, bricks, coral, shell, and item motifs. Near magnification remains pixel-sharp; minification is filtered and padded to reduce distant shimmer. Imported resource packs continue to override supported tiles.
* Original interface: persistent navigation, prominent launch dock, selected profile, dedicated six-slot Worlds manager, explicit save settings, pack locker, and installed-version cards. The hero image is existing Voxelwild reef imagery, not a claim of new gameplay footage.

## Install and preserve worlds
This preview has a separate package, `com.voxelwild.clearwater09`, because previously published Android previews were signed using temporary CI keys. Do not delete 0.8.2. In that older launcher select each saved world, export its backup, and restore into an unused slot under Worlds / Transfer & backup in Clearwater. Import packs separately.
The private signing key required for true in-place updates has not been provisioned; refer to SIGNING.md before establishing a permanent channel.

## Release checks
The release workflow builds both ARM64 and x86_64 Android libraries, verifies the APK signatures and size below 2 GB, tests core world/texture invariants, installs older Frontier, Tides and Migration Preview apps alongside Clearwater, and verifies app data survives a same-certificate 10→11 QA upgrade. It then tests the launcher navigation, pack activation, land and reef gameplay, and a controlled stationary above-water save. Each visual sequence is sampled for hotbar and broad scene changes on Android 13 and 15 emulators.
These sampled frames are regression checks, not a certification against every possible flash or an assurance of physical-device behavior. If flashing persists on a physical phone, stop using the game and provide a recording or device log only if safe to do so.
