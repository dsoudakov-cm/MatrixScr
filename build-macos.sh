#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml)
mkdir -p target/native dist
export MACOSX_DEPLOYMENT_TARGET=12.0
for arch in arm64 x86_64; do
    triple="${arch/arm64/aarch64}-apple-darwin"
    rustc --edition=2021 --target "$triple" --crate-type staticlib -A dead_code -C panic=abort -O src/main.rs -o "target/native/$arch.a"
    for kind in saver app; do
        flags=(-bundle)
        if [[ $kind == app ]]; then flags=(-DPREVIEW_APP); fi
        xcrun clang -arch "$arch" -O2 -fobjc-arc -fblocks "${flags[@]}" native/macos/Matrix.m \
            "target/native/$arch.a" -framework Cocoa -framework ScreenSaver -framework CoreGraphics \
            -framework Security -framework CoreFoundation -o "target/native/$kind-$arch"
    done
done
for kind in saver app; do
    folder="dist/Matrix.$kind"
    mkdir -p "$folder/Contents/MacOS"
    bin="$folder/Contents/MacOS/Matrix"
    lipo -create "target/native/$kind-arm64" "target/native/$kind-x86_64" -output "$bin"
    lipo -verify_arch arm64 x86_64 "$bin"
    type=BNDL
    principal=MatrixRainView
    if [[ $kind == app ]]; then type=APPL; principal=NSApplication; fi
    cat > "$folder/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Matrix</string>
<key>CFBundleName</key><string>Matrix</string>
<key>CFBundleIdentifier</key><string>com.github.dsoudakov-cm.MatrixScr.$kind</string>
<key>CFBundlePackageType</key><string>$type</string>
<key>CFBundleVersion</key><string>${version##*.}</string>
<key>CFBundleShortVersionString</key><string>${version%%-*}</string>
<key>NSPrincipalClass</key><string>$principal</string>
<key>LSMinimumSystemVersion</key><string>12.0</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
    plutil -lint "$folder/Contents/Info.plist"
    codesign --force --sign - "$folder"
    codesign --verify --strict --all-architectures "$folder"
    ditto -c -k --keepParent "$folder" "dist/Matrix-macOS-$kind-universal.zip"
done
