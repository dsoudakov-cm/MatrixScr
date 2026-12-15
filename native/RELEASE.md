Experimental ports of the 3D digital rain screensaver. [Installation, controls and source](https://github.com/dsoudakov-cm/MatrixScr/tree/experimental#matrixscr-experimental).

| Download | Use |
| --- | --- |
| Matrix-macOS-saver-universal.zip | Native macOS screen saver with options. Unzip and open Matrix.saver. |
| Matrix-macOS-app-universal.zip | Standalone macOS preview. Press S for settings, F for fullscreen and Esc to quit. |
| Matrix-Linux-x86_64.tar.gz | X11 / XScreenSaver. Extract and run `./matrix-rain --fullscreen`. Esc quits. |
| Matrix-Linux-Wayland-x86_64.tar.gz | Native Wayland with GTK 3. Run `./matrix-rain-wayland --idle 300` for a five-minute timer on compositors with ext-idle-notify. Use `--saver` with an external idle manager or `--fullscreen` to preview. |
| SHA256SUMS | SHA-256 checksums for all archives. |

The Mac builds target macOS 12+ on Apple Silicon and Intel. They are ad hoc signed and not notarized. macOS may block downloaded bundles. Both Linux builds target x86-64 with glibc 2.35+. The X11 build requires libX11. These programs provide animation only. Use your desktop's own screen locking.

GitHub builds and checks these packages. Testing on physical Macs, multi-monitor setups and individual Linux desktops is still needed. Please [report issues](https://github.com/dsoudakov-cm/MatrixScr/issues) with your OS version and hardware.

The [stable Windows release](https://github.com/dsoudakov-cm/MatrixScr/releases/latest) remains available separately.
