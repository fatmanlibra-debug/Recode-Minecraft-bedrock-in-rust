#!/usr/bin/env bash
# Installs the APK, launches it, and verifies the game remains the foreground activity.
set -euo pipefail
APK="$1"
PKG=com.voxelwild.rift021
ACTIVITY="$PKG/com.example.rustvoxelsandbox.LauncherActivity"
diagnose_failure() {
  adb shell dumpsys activity activities | grep -E 'mResumedActivity|topResumedActivity' || true
  adb logcat -d > smoke-logcat.txt || true
  grep -E 'AndroidRuntime|FATAL EXCEPTION|Fatal signal|com.voxelwild.rift021' smoke-logcat.txt | tail -100 || true
  adb exec-out screencap -p > smoke-screenshot.png || true
  if [ -f locker.xml ]; then cat locker.xml; fi
}
trap diagnose_failure ERR
launch_native() {
  adb shell am start -W -n "$ACTIVITY"
}

adb install -r "$APK" || { echo "INSTALL FAILED"; exit 1; }
adb logcat -c
# Test emulator only: suppress Android’s one-time fullscreen onboarding overlay.
# It otherwise intercepts gameplay input even though MainActivity is foreground.
adb shell settings put secure immersive_mode_confirmations confirmed
launch_native
# Fresh install: prove the native launcher and built-in behavior locker actually work.
tap_text() {
  local LABEL="$1"
  for attempt in {1..12}; do
    sleep 1
    adb shell uiautomator dump /sdcard/locker.xml >/dev/null || continue
    adb pull /sdcard/locker.xml locker.xml >/dev/null
    C=$(python3 - "$LABEL" <<'PY_UI'
import re, sys, xml.etree.ElementTree as ET
for n in ET.parse("locker.xml").iter("node"):
    if n.get("text","")==sys.argv[1] or n.get("content-desc","")==sys.argv[1]:
        a=list(map(int,re.findall(r"\d+",n.get("bounds",""))))
        if len(a)==4 and a[2]>a[0] and a[3]>a[1]:
            print((a[0]+a[2])//2,(a[1]+a[3])//2)
            break
PY_UI
)
    if [ -n "$C" ]; then adb shell input tap $C; return 0; fi
    if [[ "$LABEL" != "Home" && "$LABEL" != "Browse" && "$LABEL" != "Versions" && "$LABEL" != "Library" && "$LABEL" != "Settings" ]]; then
      read -r X Y1 Y2 < <(python3 - <<'PY_SCROLL'
import re,xml.etree.ElementTree as ET
for n in ET.parse("locker.xml").iter("node"):
    if n.get("class")=="android.widget.ScrollView" and n.get("scrollable")=="true":
        a=list(map(int,re.findall(r"\d+",n.get("bounds",""))))
        if len(a)==4 and a[3]-a[1]>80:
            print((a[0]+a[2])//2,a[1]+(a[3]-a[1])*85//100,a[1]+(a[3]-a[1])*20//100);break
else: print(160,380,160)
PY_SCROLL
)
      adb shell input swipe "$X" "$Y1" "$X" "$Y2" 350 || true
    fi
  done
  echo "Launcher control unavailable: $LABEL"; return 1
}
adb shell settings put system accelerometer_rotation 0
adb shell settings put system user_rotation 1
sleep 3
adb exec-out screencap -p > trailcraft-landscape.png
python3 - <<'PY_ROTATION'
from PIL import Image
w,h=Image.open("trailcraft-landscape.png").size
assert w>h,(w,h)
PY_ROTATION
tap_text Browse
tap_text Home
adb shell settings put system user_rotation 0
sleep 3
tap_text Library
tap_text "Select World 2"
tap_text "Select World 1"
adb exec-out screencap -p > worlds-screenshot.png
tap_text Browse
tap_text 'Install & activate'
# Built-in offline .mcpack archive is passed through the normal recipe parser.
tap_text Browse
tap_text 'Search packs'
adb shell input text Workshop
adb shell input keyevent 4
tap_text 'Install Workshop'
adb shell run-as "$PKG" cat shared_prefs/launcher_v1.xml | grep -q 'bc572e31-3ba1-4df2-b6ed-3ca1cb632aad'
adb exec-out screencap -p > locker-screenshot.png
tap_text Versions
adb exec-out screencap -p > versions-screenshot.png
tap_text Settings
adb exec-out screencap -p > trailcraft-settings.png
tap_text Home
adb exec-out screencap -p > launcher-screenshot.png
# Find native launch button by accessibility bounds, scrolling when needed.
play_found=0
for attempt in 1 2 3 4 5; do
  sleep 2
  adb shell uiautomator dump /sdcard/launcher.xml >/dev/null
  adb pull /sdcard/launcher.xml launcher.xml >/dev/null
  COORDS=$(python3 - <<'PY'
import re, xml.etree.ElementTree as ET
for n in ET.parse("launcher.xml").iter("node"):
    if n.get("text","") == "PLAY WORLD":
        a=list(map(int,re.findall(r"\d+",n.get("bounds",""))))
        if len(a)==4 and a[2]>a[0] and a[3]>a[1]:
            print((a[0]+a[2])//2,(a[1]+a[3])//2)
            break
PY
  )
  if [ -n "$COORDS" ]; then
    adb shell input tap $COORDS
    play_found=1
    break
  fi
  SIZE=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -1)
  W=$(echo "$SIZE" | cut -dx -f1); H=$(echo "$SIZE" | cut -dx -f2)
  adb shell input swipe $((W/2)) $((H*4/5)) $((W/2)) $((H/4)) 400
done
if [ "$play_found" != 1 ]; then echo "Launcher PLAY WORLD button not found"; exit 1; fi
sleep 15
adb shell run-as "$PKG" cat files/launch.txt > launch-profile.txt
grep -q "^survival=1$" launch-profile.txt
grep -q "^generator=8$" launch-profile.txt
grep -q "^recipe=4,2,27,2$" launch-profile.txt
grep -Eq '^recipe=(3,2,37,2,19,1|19,1,37,2,3,2)$' launch-profile.txt
# Dismiss Android's first-run immersive-mode tip using its actual UI bounds when available.
sleep 2
if adb shell uiautomator dump /sdcard/window.xml >/dev/null 2>&1; then
  adb pull /sdcard/window.xml window.xml >/dev/null 2>&1 || true
  BOUNDS=$(grep -oE 'text="Got it"[^>]*bounds="\[[0-9]+,[0-9]+\]\[[0-9]+,[0-9]+\]"' window.xml | grep -oE '\[[0-9]+,[0-9]+\]\[[0-9]+,[0-9]+\]' | head -1 || true)
  if [ -n "$BOUNDS" ]; then
    X1=$(echo "$BOUNDS" | sed -E 's/\[([0-9]+),.*/\1/')
    Y1=$(echo "$BOUNDS" | sed -E 's/\[[0-9]+,([0-9]+)\].*/\1/')
    X2=$(echo "$BOUNDS" | sed -E 's/.*\]\[([0-9]+),.*/\1/')
    Y2=$(echo "$BOUNDS" | sed -E 's/.*\,([0-9]+)\].*/\1/')
    adb shell input tap $(((X1+X2)/2)) $(((Y1+Y2)/2)) || true
  fi
fi
sleep 3

dump_shot() {
  # Prints a downscaled JPEG as base64 so the picture can be read from the CI log.
  local name="$1"
  adb exec-out screencap -p > "$name.png" || return 0
  if command -v convert >/dev/null 2>&1; then
    convert "$name.png" -resize 960x -quality 55 "$name.jpg" && cp "$name.jpg" "$name.out"
  else
    cp "$name.png" "$name.out"
  fi
  echo "===IMG $name BEGIN==="
  base64 -w 200 "$name.out"
  echo "===IMG $name END==="
}

dump_shot shot1_start
for screen in launcher worlds locker versions trailcraft-settings; do
  path="$screen-screenshot.png"; [[ "$screen" == "trailcraft-settings" ]] && path=trailcraft-settings.png
  echo "===IMG trailcraft-$screen BEGIN==="
  base64 -w 200 "$path"
  echo "===IMG trailcraft-$screen END==="
done

# wm size reports the natural portrait panel, even when the app is in landscape.
# Read the actual landscape frame size from the PNG IHDR and stay away from OS gesture edges.
read -r W H < <(python3 - <<'PY'
import struct
with open("shot1_start.png", "rb") as f:
    header = f.read(24)
assert header[:8] == b"\x89PNG\r\n\x1a\n", "Missing valid screenshot"
print(*struct.unpack(">II", header[16:24]))
PY
)
echo "Game screenshot dimensions: ${W}x${H}"
if [ "$W" -le "$H" ]; then
  echo "SMOKE TEST FAILED: game did not enter landscape"
  exit 1
fi
require_game_foreground() {
  local state
  state=$(adb shell dumpsys activity activities | grep -E 'mResumedActivity|topResumedActivity' | tail -1 || true)
  if ! echo "$state" | grep -q "$PKG.*MainActivity"; then
    echo "SMOKE TEST FAILED: game lost foreground at $1: $state"
    adb logcat -d > smoke-logcat.txt
    exit 1
  fi
}
require_game_foreground start
adb shell input swipe $((W/5)) $((H*65/100)) $((W/5)) $((H*45/100)) 1000
adb shell input swipe $((W*3/4)) $((H*45/100)) $((W*85/100)) $((H*45/100)) 1000
sleep 2
dump_shot shot2_moving
require_game_foreground movement
adb shell input tap $((W*65/100)) $((H*45/100))
sleep 2
dump_shot shot3_after_tap
require_game_foreground interaction
# Retain a short multi-frame sequence for inspection of intermittent visual defects.
sleep 2
for frame in $(seq -w 1 12); do
  adb exec-out screencap -p > "stationary-$frame.png"
  sleep 0.15
done

PID=$(adb shell pidof "$PKG:game" | tr -d '\r')
ACTIVITY_STATE=$(adb shell dumpsys activity activities | grep -E 'mResumedActivity|topResumedActivity' | tail -1 || true)
adb exec-out screencap -p > smoke-screenshot.png || true
adb logcat -d > smoke-logcat.txt

echo "===== foreground activity ====="
echo "$ACTIVITY_STATE"
echo "===== relevant log lines ====="
grep -E "AndroidRuntime|FATAL|panicked|RustStdoutStderr|bevy|wgpu|SIGSEGV|SIGABRT|Abort message|dlopen|UnsatisfiedLink|$PKG" smoke-logcat.txt | tail -120 || true
echo "===== end log ====="

if [ -z "$PID" ]; then
  echo "SMOKE TEST FAILED: app process is not running"
  exit 1
fi
if ! echo "$ACTIVITY_STATE" | grep -q "MainActivity"; then
  echo "SMOKE TEST FAILED: game activity is not in the foreground"
  exit 1
fi
if grep -Eqi 'RustPanic|error\[B[0-9]{4}\]|FATAL EXCEPTION|Fatal signal|SIGSEGV|SIGABRT' smoke-logcat.txt; then
  echo "SMOKE TEST FAILED: crash or Bevy panic detected in logcat"
  exit 1
fi
echo "SMOKE TEST PASSED: foreground game activity is alive, pid=$PID"
grep 'MEADOW_HUD isometric cubes, viewmodel and night shade' smoke-logcat.txt
python3 scripts/check-deepwater-frames.py stationary smoke-logcat.txt
grep -q 'EXPANSE_WORLD generator=8 height=224 sea=130' smoke-logcat.txt
# Exercise both dedicated action buttons through their real screen coordinates.
read -r MX MY PX PY < <(python3 - <<'PY_ACTION'
import re
from PIL import Image
w,h=Image.open("stationary-12.png").size
rows=re.findall(r'HARBOR_ACTION_RECT (\d+) (\d+) ([\d.]+) ([\d.]+) ([\d.]+) ([\d.]+)',open("smoke-logcat.txt").read())
print(*[round(float(v)) for v in [r for r in rows if (int(r[0]),int(r[1]))==(w,h)][-1][2:]])
PY_ACTION
)
adb shell input swipe "$MX" "$MY" "$MX" "$MY" 300
adb shell input swipe "$PX" "$PY" "$PX" "$PY" 300
sleep 1
adb logcat -d > trailcraft-actions-logcat.txt
grep -q 'HARBOR_MINE' trailcraft-actions-logcat.txt
grep -q 'HARBOR_BUILD' trailcraft-actions-logcat.txt
require_game_foreground dedicated-actions
# Exercise the new crafting interface through the actual survival game touch UI.
read -r BX BY RX RY < <(python3 - <<'PY_BOOK'
import re
from PIL import Image
w,h=Image.open("stationary-12.png").size
rows=re.findall(r'EXPANSE_BOOK_RECT (\d+) (\d+) ([\d.]+) ([\d.]+) ([\d.]+) ([\d.]+)',open("smoke-logcat.txt").read())
print(*[round(float(v)) for v in [r for r in rows if (int(r[0]),int(r[1]))==(w,h)][-1][2:]])
PY_BOOK
)
adb shell input swipe "$BX" "$BY" "$BX" "$BY" 300
sleep 2
adb exec-out screencap -p > expanse-recipe-book.png
adb shell input swipe "$RX" "$RY" "$RX" "$RY" 300
sleep 2
adb logcat -d > expanse-book-logcat.txt
grep -q 'EXPANSE_RECIPE ' expanse-book-logcat.txt
require_game_foreground recipe-book
echo "EXPANSE RECIPE BOOK PASS: touch selected recipe from actual catalogue"
# Architecture fixture is validated in Rust and actual native world rendering below.


# Independent new-world reef expedition: proves launcher selection reaches actual underwater gameplay.
# Clear only the isolated CI emulator installation, never a user's phone.
adb shell pm clear "$PKG"
adb logcat -c
launch_native
tap_text 'START REEF EXPEDITION'
sleep 18
adb shell run-as "$PKG" cat files/launch.txt > reef-profile.txt
grep -q '^generator=8$' reef-profile.txt
grep -q '^expedition=1$' reef-profile.txt
grep -q '^survival=1$' reef-profile.txt
require_game_foreground reef-start
for attempt in 1 2 3 4; do
  adb logcat -d > reef-logcat.txt
  grep -q 'TIDES_ENV submerged=true' reef-logcat.txt && break
  sleep 2
done
grep -q 'TIDES_ENV submerged=true' reef-logcat.txt
adb exec-out screencap -p > reef-start.png
for frame in $(seq -w 1 12); do
  adb exec-out screencap -p > "reef-stationary-$frame.png"
  sleep 0.15
done
python3 scripts/check-deepwater-frames.py reef-stationary reef-logcat.txt
# Dive and turn; mobile swim controls are visible while immersed.
adb shell input swipe $((W*79/100)) $((H*76/100)) $((W*79/100)) $((H*76/100)) 1000
adb shell input swipe $((W*67/100)) $((H*46/100)) $((W*78/100)) $((H*51/100)) 900
sleep 2
require_game_foreground reef-movement
adb exec-out screencap -p > reef-moving.png
adb logcat -d > reef-logcat.txt
if grep -Eqi 'RustPanic|error\[B[0-9]{4}\]|FATAL EXCEPTION|Fatal signal|SIGSEGV|SIGABRT' reef-logcat.txt; then
  echo "REEF SMOKE FAILED: crash or Bevy panic";exit 1
fi
echo "REEF SMOKE PASSED: actual submerged state and gameplay foreground"

# Deepwater expedition verifies the new menu routes to real deep ocean survival.
adb shell pm clear "$PKG"
adb logcat -c
launch_native
tap_text 'START DEEP DIVE'
sleep 20
adb shell run-as "$PKG" cat files/launch.txt > deep-profile.txt
grep -q '^generator=8$' deep-profile.txt
grep -q '^deep_dive=1$' deep-profile.txt
grep -q '^survival=1$' deep-profile.txt
require_game_foreground deep-start
adb logcat -d > deep-logcat.txt
grep -q 'DEEPWATER_EXPEDITION depth=64' deep-logcat.txt
grep -q 'TIDES_ENV submerged=true' deep-logcat.txt
adb exec-out screencap -p > deep-start.png
dump_shot rift_dive
echo "DEEPWATER EXPEDITION PASS: actual world start 64 blocks underwater"

# Controlled surface scene: a real saved voxel world with water around a stone platform.
# It exercises water geometry and its texture in a stationary, above-water camera.
surface_fixture() {
local TOD="$1"
local ARCH="${2:-0}"
adb shell am force-stop "$PKG"
adb shell pm clear "$PKG"
adb shell "run-as $PKG mkdir -p files"
python3 - "$TOD" "$ARCH" <<'PY_FIX' | adb shell "run-as $PKG sh -c 'cat > files/world.ron'"
import sys
edits=[]
for x in range(-14,19):
    for z in range(-20,15):
        edits.append(f"(({x},21,{z}),3)")
        edits.append(f"(({x},22,{z}),{3 if (x,z)==(2,2) else 10})")
        for y in range(23,32): edits.append(f"(({x},{y},{z}),0)")
if sys.argv[2]=='1':
    for i,id in enumerate(range(124,133)):
        x=i%3+1;z=-1-i//3
        edits.append(f"(({x},22,{z}),3)")
        edits.append(f"(({x},23,{z}),{id})")
world="(seed:20260,pos:(2.5,23.0,2.5),yaw:0.0,pitch:-0.35,slot:0,time:"+sys.argv[1]+",flying:false,edits:["+','.join(edits)+"],generator:3)"
print(world,end='')
PY_FIX
}
surface_fixture 0.2
adb logcat -c
launch_native
tap_text 'PLAY WORLD'
sleep 12
require_game_foreground water-surface
adb logcat -d > surface-logcat.txt
for frame in $(seq -w 1 12); do
  adb exec-out screencap -p > "surface-$frame.png"
  sleep 0.15
done
python3 scripts/check-deepwater-frames.py surface surface-logcat.txt
dump_shot surface_preview
echo "SURFACE SMOKE PASSED: stationary water surface and hotbar"


# In the creative surface fixture, hotbar slot 3 is stone. Select it
# through the actual touch UI and verify the right-hand illustration changes.
read -r TX TY < <(python3 - <<'PY_TAP'
import re
from PIL import Image
w,h=Image.open('surface-12.png').size
rows=re.findall(r'CLEARWATER_HUD_RECT (\d+) (\d+) ([\d.]+) ([\d.]+) ([\d.]+) ([\d.]+)',open('surface-logcat.txt').read())
_,_,x0,y0,x1,y1=[r for r in rows if (int(r[0]),int(r[1]))==(w,h)][-1]
x0,y0,x1,y1=map(float,(x0,y0,x1,y1))
slot=(x1-x0)/9.44
print(round(x0+2.61*slot),round((y0+y1)/2))
PY_TAP
)
# A zero-duration adb tap can start and finish between slow emulator frames.
# Hold inside the slot long enough to register, and verify actual engine input.
# Retry only if the input was missed; the existing image-difference gate is unchanged.
for attempt in 1 2 3; do
  adb shell input swipe "$TX" "$TY" "$TX" "$TY" 250
  sleep 2
  require_game_foreground held-item-change
  adb logcat -d > surface-logcat.txt
  if grep -q 'HOMESTEAD_SLOT 0 2' surface-logcat.txt; then break; fi
done
grep -q 'HOMESTEAD_SLOT 0 2' surface-logcat.txt
adb exec-out screencap -p > surface-held-selected.png

# Identical camera, terrain, and initial block selection at night.
surface_fixture 0.75
adb logcat -c
launch_native
tap_text 'PLAY WORLD'
sleep 12
require_game_foreground night-surface
adb logcat -d > night-logcat.txt
for frame in $(seq -w 1 12); do
  adb exec-out screencap -p > "night-$frame.png"
  sleep 0.15
done
python3 scripts/check-deepwater-frames.py night night-logcat.txt
python3 scripts/check-meadow-views.py
dump_shot night_preview
echo "NIGHT AND VIEWMODEL SMOKE PASSED"

# The creative fixture uses the actual field inventory and toolbar assignment.
read -r BX BY PX PY < <(python3 - <<'PY_TAP'
import re
from PIL import Image
w,h=Image.open("night-12.png").size
rows=re.findall(r'ESTUARY_BAG_RECT (\d+) (\d+) ([\d.]+) ([\d.]+) ([\d.]+) ([\d.]+)',open("night-logcat.txt").read())
print(*[round(float(v)) for v in [r for r in rows if (int(r[0]),int(r[1]))==(w,h)][-1][2:]])
PY_TAP
)
adb shell input swipe "$BX" "$BY" "$BX" "$BY" 300
sleep 2
adb exec-out screencap -p > catalog-screenshot.png
for attempt in 1 2 3; do
  adb shell input swipe "$PX" "$PY" "$PX" "$PY" 300
  sleep 2
  adb logcat -d > night-logcat.txt
  if grep -q 'ESTUARY_ASSIGN slot=0 item=2' night-logcat.txt; then break; fi
done
grep -q 'ESTUARY_ASSIGN slot=0 item=2' night-logcat.txt
require_game_foreground catalog-assignment
adb exec-out screencap -p > estuary-assigned.png
sleep 11
adb shell run-as "$PKG" cat files/world.ron > estuary-assignment.ron
grep -q 'hotbar_slots:Some((2,1,3,' estuary-assignment.ron
echo "ESTUARY INVENTORY PASS: actual field inventory item assigned to toolbar and persisted in world save"

# Real saved architecture scene, all nine new block IDs parsed and rendered.
surface_fixture 0.2 1
adb logcat -c
launch_native
tap_text 'PLAY WORLD'
sleep 15
require_game_foreground architecture
adb logcat -d > architecture-logcat.txt
grep -q 'TRAILCRAFT_ARCHITECTURE_LOADED blocks=9' architecture-logcat.txt
for frame in $(seq -w 1 12); do
  adb exec-out screencap -p > "architecture-$frame.png"
  sleep 0.15
done
python3 scripts/check-deepwater-frames.py architecture architecture-logcat.txt
dump_shot architecture_preview
echo "TRAILCRAFT ARCHITECTURE PASS: all nine new blocks loaded, native gameplay and frame stability"
