#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/Android/sdk/platform-tools:$PATH"
adb -d get-state
adb -d shell getprop ro.product.cpu.abilist | grep -Eq 'arm64-v8a|armeabi-v7a|x86_64' || { echo 'ARM or x86_64 Android required'; exit 1; }
adb -d install --no-incremental -r build/MatrixScr.apk
adb -d shell am start -W -n dev.matrixscr/.Main
