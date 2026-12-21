#!/usr/bin/env bash
# Run locally on a trusted owner-controlled machine. Never run this in public CI.
set -euo pipefail
umask 077
repo=fatmanlibra-debug/Recode-Minecraft-bedrock-in-rust
dir="$HOME/.voxelwild-signing"
for tool in gh keytool openssl base64 sha256sum; do command -v "$tool" >/dev/null; done
gh auth status
existing=$(gh secret list --repo "$repo" --json name --jq '.[].name')
if printf '%s\n' "$existing" | grep -E '^VOXELWILD_(KEYSTORE_B64|KEYSTORE_PASSWORD|KEY_ALIAS|CERT_SHA256)$'; then
  echo "Signing configuration already exists. Stop; never replace an established key." >&2
  exit 1
fi
if [[ ! -e "$dir" ]]; then
  mkdir -m 700 "$dir"
  openssl rand -hex 32 > "$dir/password"
  export VW_SIGN_PASS="$(cat "$dir/password")"
  keytool -genkeypair -keyalg RSA -keysize 3072 -validity 10000 -alias voxelwild \
    -storetype PKCS12 -keystore "$dir/voxelwild.p12" -storepass:env VW_SIGN_PASS \
    -dname 'CN=Voxelwild Mobile, O=Voxelwild' >/dev/null
  unset VW_SIGN_PASS
fi
[[ -f "$dir/voxelwild.p12" && -f "$dir/password" ]] || { echo "Incomplete local key directory; stop."; exit 1; }
export VW_SIGN_PASS="$(cat "$dir/password")"
keytool -exportcert -keystore "$dir/voxelwild.p12" -storepass:env VW_SIGN_PASS -alias voxelwild > "$dir/certificate.der"
unset VW_SIGN_PASS
sha256sum "$dir/certificate.der" | awk '{print $1}' > "$dir/cert-sha256"
base64 -w0 "$dir/voxelwild.p12" | gh secret set VOXELWILD_KEYSTORE_B64 --repo "$repo"
gh secret set VOXELWILD_KEYSTORE_PASSWORD --repo "$repo" < "$dir/password"
printf %s voxelwild | gh secret set VOXELWILD_KEY_ALIAS --repo "$repo"
gh secret set VOXELWILD_CERT_SHA256 --repo "$repo" < "$dir/cert-sha256"
echo "Signing configured. Back up $dir securely offline before your first stable release."
