#!/usr/bin/env bash
# Installs the APK, launches it, and verifies the game remains the foreground activity.
set -euo pipefail
APK="$1"
PKG=com.voxelwild.game

adb install -r "$APK" || { echo "INSTALL FAILED"; exit 1; }
adb logcat -c
adb shell monkey -p "$PKG" -c android.intent.category.LAUNCHER 1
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
sleep 5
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
SIZE=$(adb shell wm size | grep -oE '[0-9]+x[0-9]+' | tail -1)
W=${SIZE%x*}; H=${SIZE#*x}
# The game is landscape; touch coordinates follow the physical (portrait) panel on some images,
# so swipe along both axes to make sure movement and look input are exercised.
adb shell input swipe $((W/5)) $((H/2)) $((W/5)) $((H/3)) 3000 &
adb shell input swipe $((W*3/4)) $((H/2)) $((W*3/4+300)) $((H/2)) 1500 &
sleep 4
dump_shot shot2_moving
adb shell input tap $((W*3/4)) $((H/2))
sleep 2
dump_shot shot3_after_tap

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
