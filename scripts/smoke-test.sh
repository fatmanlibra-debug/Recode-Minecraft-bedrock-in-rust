#!/usr/bin/env bash
# Installs the APK, launches it, and verifies the game remains the foreground activity.
set -euo pipefail
APK="$1"
PKG=com.example.rustvoxelsandbox

adb install -r "$APK" || { echo "INSTALL FAILED"; exit 1; }
adb logcat -c
adb shell monkey -p "$PKG" -c android.intent.category.LAUNCHER 1
# Dismiss Android's first-run immersive-mode tip so the captured frame shows the game.
sleep 2
adb shell input tap 510 190 || true
sleep 48

PID=$(adb shell pidof "$PKG" | tr -d '\r')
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
if ! echo "$ACTIVITY_STATE" | grep -q "$PKG"; then
  echo "SMOKE TEST FAILED: game activity is not in the foreground"
  exit 1
fi
if grep -Eqi 'RustPanic|error\[B[0-9]{4}\]|FATAL EXCEPTION|Fatal signal|SIGSEGV|SIGABRT' smoke-logcat.txt; then
  echo "SMOKE TEST FAILED: crash or Bevy panic detected in logcat"
  exit 1
fi
echo "SMOKE TEST PASSED: foreground game activity is alive, pid=$PID"
