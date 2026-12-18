#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
source "$HOME/.cargo/env"
export JAVA_HOME="$(mise where java@temurin-17)"
sdk="$HOME/Android/sdk"
ndk="$sdk/android-ndk-r27d/toolchains/llvm/prebuilt/linux-x86_64/bin"
export PATH="$JAVA_HOME/bin:$sdk/android-15:$sdk/platform-tools:$ndk:$PATH"
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=aarch64-linux-android24-clang
export CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS="-C link-arg=-Wl,-z,max-page-size=16384"
export CARGO_TARGET_X86_64_LINUX_ANDROID_LINKER=x86_64-linux-android24-clang
export CARGO_TARGET_X86_64_LINUX_ANDROID_RUSTFLAGS="$CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS"
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_LINKER=armv7a-linux-androideabi24-clang
export CARGO_TARGET_ARMV7_LINUX_ANDROIDEABI_RUSTFLAGS="$CARGO_TARGET_AARCH64_LINUX_ANDROID_RUSTFLAGS"
jar="$sdk/android-35/android.jar"
cargo test --locked --manifest-path ../Cargo.toml
mkdir -p build/{classes,lib/arm64-v8a}
mkdir -p build/tests
javac --release 8 -d build/tests Policy.java PolicyTest.java
java -ea -cp build/tests dev.matrixscr.PolicyTest
javac -encoding UTF-8 --release 8 -cp "$jar" -d build/classes Main.java Rain.java Saver.java Policy.java Wall.java
d8 --lib "$jar" --min-api 24 --output build build/classes/dev/matrixscr/*.class
aapt2 compile --dir res -o build/resources.zip
aapt2 link build/resources.zip -I "$jar" --manifest AndroidManifest.xml -o build/base.apk
for pair in aarch64-linux-android:arm64-v8a armv7-linux-androideabi:armeabi-v7a x86_64-linux-android:x86_64; do
    target=${pair%:*}
    abi=${pair#*:}
    mkdir -p "build/lib/$abi"
    cargo build --locked --release --target "$target"
    llvm-strip -o "build/lib/$abi/libmatrixscr.so" "target/$target/release/libmatrixscr.so"
done
(cd build && zip -q base.apk classes.dex lib/{arm64-v8a,armeabi-v7a,x86_64}/libmatrixscr.so)
zipalign -f -P 16 4 build/base.apk build/aligned.apk
key="$HOME/.android/matrixscr-debug.jks"
mkdir -p "$HOME/.android"
if [[ ! -e "$key" ]]; then
  (umask 077; keytool -genkeypair -keystore "$key" -storepass android -keypass android -alias matrixscr -keyalg RSA -validity 3650 -dname CN=MatrixScrDebug)
fi
apksigner sign --ks "$key" --ks-pass pass:android --out build/MatrixScr.apk build/aligned.apk
apksigner verify --verbose build/MatrixScr.apk
aapt dump badging build/MatrixScr.apk | grep -E 'package:|launchable-activity|native-code|sdkVersion'
