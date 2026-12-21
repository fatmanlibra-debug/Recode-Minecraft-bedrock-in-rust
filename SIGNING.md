# Android signing and world migration

Android accepts an in-place update only when the APK retains the application's package
and signing identity and does not decrease its versionCode. Earlier public Voxelwild
builds used runner-local debug keys. Those private signing keys cannot be reconstructed
from the published certificates or APKs.

## Install the migration preview

Keep the old installation. Download the migration APK from its GitHub prerelease.
It uses `com.voxelwild.mobile.qa` and intentionally installs alongside the original game,
Tides, Classic and Depths Preview packages. In the old launcher, select a world and
export its backup if available. In the new launcher select an unused world slot and
choose Transfer & backup / Restore into empty world. Keep the original until you have
opened and inspected the recovered world. Older editions without an export feature
may not expose their private save files; don't uninstall them. The app does not bypass
Android's private-data protections.

The public migration preview is temporarily signed for testing, not a stable update
channel. Its same-certificate QA install pair proves the update mechanics, not compatibility
with arbitrary past signatures.

## Establish one permanent signing identity

Run `scripts/setup-signing.sh` on a trusted computer with Java 17, OpenSSL and authenticated
GitHub CLI installed. The script creates a private PKCS12 key (only if no previous
configuration exists), stores it outside the repository with restricted permissions,
and uploads GitHub Actions secrets without putting key material in commits or logs.
Make an encrypted offline backup of the generated directory before releasing.
Never share its contents in chat or commit them.

If you still possess a legacy private signing key, use that exact key instead of
generating a replacement and verify its SHA-256 certificate digest against the original
APK using Android build-tools' apksigner. Existing keys may need to be converted
to PKCS12 without changing the underlying certificate. An identical package name alone
cannot bypass the signature check.

The signed-build workflow (`android-signed-release.yml`) fails if signing secrets
are missing or if the certificate, package, version code or size checks fail. After
the workflow has been integrated into the default branch, dispatch it from Actions.
For the initial permanent Mobile package use code 10. Future versions must use a strictly
higher code and supply the prior published APK URL. For a legacy package use its
actual previous APK as the baseline and an incremented code. A new Mobile key cannot
update a previously differently signed package. This workflow produces a verified
signed APK artifact for device testing; do not publish it as stable before checking
installation, world preservation and gameplay on a real phone. Test on Android 17
separately; emulator smoke testing is not a guarantee on all phones.

Stable builds use the same package in the Android manifest and native Rust save path.
Never rotate or delete the release key just to fix an install error.
