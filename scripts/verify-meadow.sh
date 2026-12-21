#!/usr/bin/env bash
# CI only. The two QA APKs were signed by the same key on one build runner.
set -euo pipefail
BASE="$1"; NEXT="$2"; FRONTIER="$3"; TIDES="$4"; MIGRATION="$5"; CLEARWATER="$6"; HORIZON="$7"
QA=com.voxelwild.meadow011
HORIZON_ID=com.voxelwild.horizon010
CLEARWATER_ID=com.voxelwild.clearwater09
MIGRATION_ID=com.voxelwild.mobile.qa
OLD=com.voxelwild.game
TIDES_ID=com.voxelwild.tides08
save_fixture='(seed:12,pos:(1.0,25.0,2.0),yaw:0.0,pitch:0.0,slot:0,time:0.2,flying:false,edits:[((2,20,-1),20)],page:3,inventory:(0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0),inventory_extra:(1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18),generator:1)'
adb install "$FRONTIER"
adb install "$TIDES"
adb install "$MIGRATION"
adb install "$CLEARWATER"
adb install "$HORIZON"
adb install "$BASE"
for pkg in "$OLD" "$TIDES_ID" "$MIGRATION_ID" "$CLEARWATER_ID" "$HORIZON_ID" "$QA"; do
  adb shell "run-as $pkg mkdir -p files"
  printf '%s' "preserve-$pkg" | adb shell "run-as $pkg sh -c 'cat > files/compatibility-sentinel.txt'"
done
printf '%s' "$save_fixture" | adb shell "run-as $QA sh -c 'cat > files/world_5.ron'"
adb install -r "$NEXT"
adb shell dumpsys package "$QA" | grep 'versionCode=15' >/dev/null
for pkg in "$OLD" "$TIDES_ID" "$MIGRATION_ID" "$CLEARWATER_ID" "$HORIZON_ID" "$QA"; do
  actual=$(adb shell "run-as $pkg cat files/compatibility-sentinel.txt" | tr -d '\r')
  test "$actual" = "preserve-$pkg"
done
actual=$(adb shell "run-as $QA cat files/world_5.ron" | tr -d '\r')
test "$actual" = "$save_fixture"
echo 'UPGRADE PASS: versionCode 14 → 15 and old Frontier/Tides/0.8.2/Clearwater/Horizon data intact; legacy save unchanged.'
./scripts/smoke-meadow.sh "$NEXT"
