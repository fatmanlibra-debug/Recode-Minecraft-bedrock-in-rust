#!/usr/bin/env bash
# Installs the APK on a running emulator, launches it, and reports whether it survives.
set -u
APK="$1"
PKG=com.example.rustvoxelsandbox
adb install -r "$APK" || { echo "INSTALL FAILED"; exit 1; }
adb logcat -c
adb shell monkey -p "$PKG" -c android.intent.category.LAUNCHER 1
sleep 50
PID=$(adb shell pidof "$PKG" | tr -d '\r')
adb exec-out screencap -p > smoke-screenshot.png || true
adb logcat -d > smoke-logcat.txt
echo "===== relevant log lines ====="
grep -E "AndroidRuntime|FATAL|panicked|RustStdoutStderr|bevy|wgpu|SIGSEGV|SIGABRT|Abort message|dlopen|UnsatisfiedLink|$PKG" smoke-logcat.txt | tail -120
echo "===== end log ====="
if [ -z "$PID" ]; then echo "SMOKE TEST: APP NOT RUNNING (crashed or exited)"; exit 1; fi
echo "SMOKE TEST: app still running, pid=$PID"
