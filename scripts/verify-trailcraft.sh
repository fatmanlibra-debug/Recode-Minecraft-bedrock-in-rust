#!/usr/bin/env bash
# CI only. The two QA APKs were signed by the same key on one build runner.
set -euo pipefail
BASE="$1"; NEXT="$2"; FRONTIER="$3"; TIDES="$4"; MIGRATION="$5"; CLEARWATER="$6"; HORIZON="$7"
QA=com.voxelwild.trailcraft019
ESTUARY_ID=com.voxelwild.estuary015
ESTUARY="${12}"
EXPANSE_ID=com.voxelwild.expanse014
EXPANSE="${11}"
HOMESTEAD_ID=com.voxelwild.homestead013
HOMESTEAD="${10}"
ARCHIPELAGO_ID=com.voxelwild.archipelago012
ARCHIPELAGO="$9"
MEADOW_ID=com.voxelwild.meadow011
MEADOW="$8"
HORIZON_ID=com.voxelwild.horizon010
CLEARWATER_ID=com.voxelwild.clearwater09
MIGRATION_ID=com.voxelwild.mobile.qa
OLD=com.voxelwild.game
TIDES_ID=com.voxelwild.tides08
save_fixture='(seed:12,pos:(1.0,25.0,2.0),yaw:0.0,pitch:0.0,slot:0,time:0.2,flying:false,edits:[((2,20,-1),20)],page:3,inventory:(0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0),inventory_extra:(1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18),generator:1)'
# The immediate previous public release is mandatory. Earlier releases may
# have been removed from the archive; log precisely which ones are available.
installed=()
install_optional() {
  local apk="$1" pkg="$2"
  if [ -s "$apk" ]; then
    adb install "$apk"
    adb shell pm path "$pkg" | grep -q '^package:'
    installed+=("$pkg")
  else
    echo "COEXISTENCE NOT TESTED: $pkg fixture not available"
  fi
}
install_optional "$FRONTIER" "$OLD"
install_optional "$TIDES" "$TIDES_ID"
install_optional "$MIGRATION" "$MIGRATION_ID"
install_optional "$CLEARWATER" "$CLEARWATER_ID"
test -s "$HORIZON"
adb install "$HORIZON"
adb shell pm path "$HORIZON_ID" | grep -q '^package:'
installed+=("$HORIZON_ID")
test -s "$MEADOW"
adb install "$MEADOW"
adb shell pm path "$MEADOW_ID" | grep -q '^package:'
installed+=("$MEADOW_ID")
test -s "$ARCHIPELAGO"
adb install "$ARCHIPELAGO"
adb shell pm path "$ARCHIPELAGO_ID" | grep -q '^package:'
installed+=("$ARCHIPELAGO_ID")
test -s "$HOMESTEAD"
adb install "$HOMESTEAD"
adb shell pm path "$HOMESTEAD_ID" | grep -q '^package:'
installed+=("$HOMESTEAD_ID")
test -s "$EXPANSE"
adb install "$EXPANSE"
adb shell pm path "$EXPANSE_ID" | grep -q '^package:'
installed+=("$EXPANSE_ID")
test -s "$ESTUARY"
adb install "$ESTUARY"
adb shell pm path "$ESTUARY_ID" | grep -q '^package:'
installed+=("$ESTUARY_ID")
ATELIER="${13}"
ATELIER_ID=com.voxelwild.atelier016
test -s "$ATELIER"
adb install "$ATELIER"
adb shell pm path "$ATELIER_ID" | grep -q '^package:'
installed+=("$ATELIER_ID")
HARBOR="${14}"
HARBOR_ID=com.voxelwild.harbor017
test -s "$HARBOR"
adb install "$HARBOR"
adb shell pm path "$HARBOR_ID" | grep -q '^package:'
installed+=("$HARBOR_ID")
DEEPWATER="${15}"
DEEPWATER_ID=com.voxelwild.deepwater018
test -s "$DEEPWATER"
adb install "$DEEPWATER"
adb shell pm path "$DEEPWATER_ID" | grep -q '^package:'
installed+=("$DEEPWATER_ID")
adb install "$BASE"
installed+=("$QA")
for pkg in "${installed[@]}"; do
  adb shell "run-as $pkg mkdir -p files"
  printf '%s' "preserve-$pkg" | adb shell "run-as $pkg sh -c 'cat > files/compatibility-sentinel.txt'"
done
for pkg in "$QA" "$HORIZON_ID" "$MEADOW_ID" "$ARCHIPELAGO_ID" "$HOMESTEAD_ID" "$EXPANSE_ID" "$ESTUARY_ID" "$ATELIER_ID" "$HARBOR_ID" "$DEEPWATER_ID"; do
  printf '%s' "$save_fixture" | adb shell "run-as $pkg sh -c 'cat > files/world_5.ron'"
done
adb install -r "$NEXT"
adb shell dumpsys package "$QA" | grep 'versionCode=31' >/dev/null
for pkg in "${installed[@]}"; do
  actual=$(adb shell "run-as $pkg cat files/compatibility-sentinel.txt" | tr -d '\r')
  test "$actual" = "preserve-$pkg"
  echo "COEXISTENCE PASS: $pkg"
done
for pkg in "$QA" "$HORIZON_ID" "$MEADOW_ID" "$ARCHIPELAGO_ID" "$HOMESTEAD_ID" "$EXPANSE_ID" "$ESTUARY_ID" "$ATELIER_ID" "$HARBOR_ID" "$DEEPWATER_ID"; do
  actual=$(adb shell "run-as $pkg cat files/world_5.ron" | tr -d '\r')
  test "$actual" = "$save_fixture"
done
echo 'UPGRADE PASS: versionCode 30 → 31; installed earlier apps and actual Horizon/Meadow/Archipelago/Homestead/new QA saves intact.'
bash scripts/smoke-trailcraft.sh "$NEXT"
