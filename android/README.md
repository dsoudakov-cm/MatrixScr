# MatrixScr for Android

Open MatrixScr, tap the rain and scroll through the controls. Tap a row to
cycle values. The first seven controls match the desktop renderer. Reset
restores its default visuals without changing power or screen saver preferences.
Reduced motion selects the still camera, slowest speed and classic effect.

## Choose where the rain appears

- **App** — The preview follows the normal Android screen timeout.
- **Screen saver** — Open Android screen saver settings from the bottom of the
  menu. Select MatrixScr, choose charging if available and let the phone time
  out while plugged in. Pressing Power usually skips the screen saver. Touch
  dismisses the system screen saver. Open the app to edit settings.
- **Live wallpaper** — Preview through Android's wallpaper picker. Applying it
  requires confirmation. It follows the app visuals when it becomes visible.
  Availability depends on the device and launcher.

Pin the current style to save a separate screen saver configuration. Unpin it
to resume following app visuals. Preview style and intensity shows the saved
visuals without entering the system screen saver. Tap to return.

## Power and comfort

- Choose 15, 30 (default) or 60 FPS. The display and device may impose a lower rate.
- Battery Saver or moderate thermal pressure limits rendering to 15 FPS and
  light density. Severe pressure limits it to 10 FPS and sparse density.
  Critical pressure ends the screen saver and limits other modes to 1 FPS.
  Android thermal status requires API 29 or later.
- Screen saver intensity scales glyph color in the GPU shader. The default
  is 25%, with optional automatic dimming to 5% from 22:00 through 06:59
  local time. This does not modify Android display settings or cap the
  brightness of overlapping glyphs. Full display brightness still matters
  on devices with a backlight.
- Optional stop timer of 15, 30, 60 or 120 minutes. Unlimited by default.
- Optional clock and battery indicator changes position every minute. A plus
  sign indicates charging. The clock is disabled initially.
- The settings and timer are local. No network permissions are requested.

## Build and install on Omarchy

From ~/Projects/MatrixScr/android run

    source ~/.cargo/env
    rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
    ./build.sh
    ./run.sh

The build runs the shared Rust tests and Java policy checks and creates
build/MatrixScr.apk. The run script installs over the existing app on one
authorized USB device. Requires Android 7 or later, OpenGL ES 2 and ARM64,
ARMv7 or x86-64. The debug key stays in ~/.android/matrixscr-debug.jks.
Use a dedicated release key for public distribution.

The scripts use Bash, zip, Rust stable, mise Temurin 17 and these packages
under ~/Android/sdk

- android-35 (SDK platform)
- android-15 (Build Tools 35.0.1)
- android-ndk-r27d
- platform-tools

Run ./sample.sh 10 during animation to measure process CPU over 10 seconds
and capture PSS, battery and thermal data. DEVICE=-e selects an emulator.
FPS and largest presentation gap come from the display compositor's recent
history, usually 127 frames. This is a short sample, not a dropped-frame
counter for the whole interval. Some Android builds restrict these metrics.

The Android Cargo manifest compiles src/main.rs as a shared library.
src/android.rs exposes the scene, atlas and options via JNI. Rain.java
renders the mesh with OpenGL ES. Policy.java contains testable power rules.
