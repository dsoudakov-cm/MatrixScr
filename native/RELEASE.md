Experimental ports of the 3D digital rain screensaver. [Installation, controls and source](https://github.com/dsoudakov-cm/MatrixScr/tree/experimental#matrixscr-experimental).

| Download | Use |
| --- | --- |
| Matrix-macOS-saver-universal.zip | Native macOS screen saver with options. Unzip and open Matrix.saver. |
| Matrix-macOS-app-universal.zip | Standalone macOS preview. Press S for settings, F for fullscreen and Esc to quit. |
| Matrix-Linux-x86_64.tar.gz | X11 / XScreenSaver. Extract and run `./matrix-rain --fullscreen`. Esc quits. |
| SHA256SUMS | SHA-256 checksums for all three archives. |

The Mac builds target macOS 12+ on Apple Silicon and Intel. They are ad hoc signed and not notarized. macOS may block downloaded bundles. The Linux binary targets x86-64 with glibc 2.35+ and libX11. Native Wayland integration is outside this preview. These programs provide animation only. Use your desktop's own screen locking.

GitHub builds and checks these packages. Testing on physical Macs, multi-monitor setups and individual Linux desktops is still needed. Please [report issues](https://github.com/dsoudakov-cm/MatrixScr/issues) with your OS version and hardware.

The [stable Windows release](https://github.com/dsoudakov-cm/MatrixScr/releases/latest) remains available separately.
