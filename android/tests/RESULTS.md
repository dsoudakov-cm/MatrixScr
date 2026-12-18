# MatrixScr Android test results

## Pixel 5, Android 14, connected over USB

Four Rust tests and the Java power policy assertions passed. The original
0.1.1 app rendered at 59.9 FPS in a short foreground sample. After limiting
rendering to 30 FPS we measured 30.1 FPS in the app. Corresponding process CPU
measurements were 15.3% and 14.9% of one core. These short samples do not
establish an energy saving.

Three automatic screen saver activation and touch dismissal cycles passed.
Version 0.2.1 then ran as a system screen saver for 30 minutes while charging.
The CSV contains 31 samples. Each CPU measurement spans 10 seconds. FPS comes
from the most recent 126–127 compositor frames per sample. Memory is Android
proportional set size, which accounts for shared pages proportionally.

- Mean sampled 30.03 FPS and 16.35% CPU relative to a single core.
- An additional 59.32-second trace recorded 1,781 presentations at 30.005 FPS.
  Eleven intervals exceeded 42 ms, with a maximum of 50.49 ms. This does not
  give an exact count of dropped frames during the full run.
- Peak PSS 76.6 MiB, ending at 75.2 MiB. No sustained upward trend after warmup.
- Battery 51% to 56%, temperature 25.3 to 28.2 °C, peak 28.3 °C.
  Android thermal status was zero in every sample. No app crashes observed.
- USB charging prevents inferring unplugged battery life. No overnight burn-in
  test or direct GPU power measurement was performed.

Window brightness did not take effect in the system screen saver. Version
0.2.2 now scales shader intensity and the optional clock. A separate short
Pixel 5 test of 0.2.2 confirmed automatic activation, dimmed full-screen
rendering at 1080 × 2340 and 29.95 FPS, and touch dismissal. The earlier
screen saver selection, enabled state, charging trigger and timeout were restored.

## Android 10 x86-64 emulator, version 0.2.2

- Verified app controls in portrait and landscape, enlarged text, live wallpaper
  picker preview, night dimming and moving clock with battery percentage.
- The 15-minute stop timer ended the dream after 15 minutes and 2 seconds.
  A subsequent 5-second sample measured 0% app CPU while asleep.
- Battery Saver measured 14.9 FPS. Simulated severe thermal status measured
  9.9 FPS. Simulated critical status stopped the screen saver.
- No crash entries for the app. ARMv7 is packaged but has no device test.
