# MatrixScr experimental

Fly through a 3D field of falling code on macOS or Linux. Both ports use the original Rust simulation, 53 glyphs, cameras and effects. A shared software renderer draws to Core Graphics, Wayland or X11, targeting 30 fps. Performance depends on display size and selected density.

[Experimental downloads](https://github.com/dsoudakov-cm/MatrixScr/releases/tag/v0.2.0-experimental.2) · [Stable Windows version](https://github.com/dsoudakov-cm/MatrixScr/tree/main) · [Report an issue](https://github.com/dsoudakov-cm/MatrixScr/issues)

![Matrix Rain running in an X11 display](docs/linux.png)

## macOS

Choose either universal ZIP for Apple Silicon or Intel, targeting macOS 12 or newer.

- **Matrix-macOS-app-universal.zip** contains a standalone preview. Open Matrix.app, then use **1**, **2** or **3** for classic, red or blue. Press **S** for settings, **F** for fullscreen or **Esc** to quit.
- **Matrix-macOS-saver-universal.zip** contains the native plug-in. Unzip and open Matrix.saver to install it for your account, then select Matrix in the screen saver settings. Use the options sheet to adjust density, size, palette, speed, length, camera and effects. The macOS host manages display selection.

The bundles have ad hoc signatures and no Apple notarization. A downloaded build may be blocked by macOS. See [Apple's guidance](https://support.apple.com/en-us/102445) or build from the reviewed source on your Mac. To verify an archive before opening it, compare `shasum -a 256 Matrix-macOS-saver-universal.zip` with its entry in SHA256SUMS.

## Linux

### Native Wayland

Download **Matrix-Linux-Wayland-x86_64.tar.gz** and its **.sha256** file from the experimental release. This build needs x86-64 Linux, glibc 2.35+, GTK 3 with Wayland support and libwayland-client. From your downloads folder run

```sh
sha256sum -c Matrix-Linux-Wayland-x86_64.tar.gz.sha256
tar -xzf Matrix-Linux-Wayland-x86_64.tar.gz matrix-rain-wayland
install -Dm755 matrix-rain-wayland "$HOME/.local/bin/matrix-rain-wayland"
"$HOME/.local/bin/matrix-rain-wayland" --idle 300
```

Leave this command running or add it to your desktop’s startup apps using the absolute path. After five minutes of inactivity, the saver requests fullscreen on each display. Activity dismisses it and starts another idle cycle. Stop the watcher with Ctrl+C in the terminal. Try `--idle 5 --blue --camera 3` for a quick test.

- **Built-in timer** requires the compositor’s [ext-idle-notify](https://wayland.app/protocols/ext-idle-notify-v1) protocol. Tested on headless Sway with two outputs. Compositor policies may affect focus and fullscreen placement.
- **External timer** can launch `matrix-rain-wayland --saver` once per idle event. This mode exits on input. Without the protocol it only sees events delivered to its windows. Configure your idle manager to stop the process on resume if necessary.
- **Preview** with `--fullscreen` or omit the mode for a window. The keyboard controls and appearance options below work on Wayland too.

Keep your desktop lock enabled. The saver provides no authentication and cannot draw over a locked session.

### X11

The release targets x86-64 Linux with glibc 2.35 or newer, libX11 and an X11 display with 24-bit RGB color. From your downloads folder run

```sh
sha256sum --ignore-missing -c SHA256SUMS
mkdir -p matrix-rain-preview
tar -xzf Matrix-Linux-x86_64.tar.gz -C matrix-rain-preview
cd matrix-rain-preview
./matrix-rain --fullscreen
```

Omit `--fullscreen` for a resizable window. Use **1**, **2**, **3** for classic, red and blue, **Space** for camera, **C** for color, **E** for effect and **Esc** to quit. Try `./matrix-rain --blue --camera 3`. Options are zero-based in the order listed in [options.rs](src/options.rs). Run `./matrix-rain --help` for ranges.

### XScreenSaver

Install the binary at a stable path, for example `install -Dm755 matrix-rain "$HOME/.local/bin/matrix-rain"`. Add a line like this inside the existing `programs:` list in `~/.xscreensaver`, replacing the example path with your own absolute path. Preserve the list's continuation syntax.

```text
        "Matrix Rain" /home/you/.local/bin/matrix-rain -root \n\
```

Restart XScreenSaver and select Matrix Rain. The program uses the [window ID supplied by XScreenSaver](https://manpages.debian.org/unstable/xscreensaver/xscreensaver.1.en.html), or accepts `-window-id XID` from an embedding host. Standalone mode can run under XWayland when available. Leave session locking to your desktop.

## Build the experimental versions

Clone the branch with `git clone --branch experimental https://github.com/dsoudakov-cm/MatrixScr.git` and enter the repository. Install stable Rust and run `cargo test --release --locked` to check the engine.

- **Linux Wayland** requires `build-essential pkg-config libgtk-3-dev libwayland-dev libwayland-bin` on Ubuntu. Run `./build-wayland.sh` for `dist/matrix-rain-wayland`. The [protocol XML](native/linux/ext-idle-notify-v1.xml) comes from wayland-protocols and includes its license.
- **Linux X11** requires a C compiler and X11 development headers. On Ubuntu install `build-essential libx11-dev`, then run `./build-linux.sh` to produce `dist/matrix-rain`. To test embedding, install xvfb and xauth, then run `cc native/linux/host-test.c -lX11 -o /tmp/host-test && xvfb-run -a /tmp/host-test`.
- **macOS** requires Xcode command line tools. Run `rustup target add aarch64-apple-darwin x86_64-apple-darwin`, then `./build-macos.sh`. Both universal bundles and ZIP files appear in `dist/`.

The [experimental workflow](.github/workflows/release.yml) builds both platforms and verifies the Linux host and macOS plug-in. Tags matching the Cargo version, such as `v0.2.0-experimental.2`, publish a GitHub prerelease with checksums. The Windows release workflow stays on main.

## Where it started

This project grew out of a Rust port of the Windows **Mystify** screensaver. Mystify moves a camera through glowing ribbons. What would it look like to fly that camera between the columns of code from *The Matrix*?

The first clue came from [Carl Newton’s frame-by-frame study of the 1999 opening](https://carlnewton.github.io/digital-rain-analysis/). Watch a single character and it often stays put. The next cell lights up below it, creating the impression of falling text. MatrixScr uses that trick inside a looping 3D volume. Some symbols change in place, bright tips lead selected streams, and the tails fade away.

The Windows renderer keeps Mystify’s Direct3D 9 perspective and additive blending. Each character is drawn on a pair of triangles. The 53 entries in [the glyph atlas](src/atlas.rs) are custom stroke drawings based on the study’s mirrored katakana, digits, punctuation, 日 and Z. The study leaves some ambiguity around 6 and 9. This version flips 6 vertically and 9 horizontally. All the shapes are built in, so you don’t need Japanese fonts.
