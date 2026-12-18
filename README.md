# MatrixScr

A Windows screensaver that lets you fly through falling green code. Near columns sweep past the camera while distant ones barely move. Switch to **Still** for a fixed view or **Barrel roll** to rotate through the rain.

![Green symbols at different depths in Matrix.scr](docs/rain.png)

## Where it started

This project grew out of a Rust port of the Windows **Mystify** screensaver. Mystify moves a camera through glowing ribbons. What would it look like to fly that camera between the columns of code from *The Matrix*?

The first clue came from [Carl Newton’s frame-by-frame study of the 1999 opening](https://carlnewton.github.io/digital-rain-analysis/). Watch a single character and it often stays put. The next cell lights up below it, creating the impression of falling text. MatrixScr uses that trick inside a looping 3D volume. Some symbols change in place, bright tips lead selected streams, and the tails fade away.

The renderer keeps Mystify’s Direct3D 9 perspective and additive blending. Each character is drawn on a pair of triangles. The 53 entries in [the glyph atlas](src/atlas.rs) are custom stroke drawings based on the study’s mirrored katakana, digits, punctuation, 日 and Z. The study leaves some ambiguity around 6 and 9. This version flips 6 vertically and 9 horizontally. All the shapes are built in, so you don’t need Japanese fonts.

## Run on Android

The [Android port](android/README.md) includes a fullscreen preview, a system screen saver and a live wallpaper. See the [Pixel 5 test results](android/tests/RESULTS.md) for performance measurements and limitations.

## Run on Windows

1. Download **Matrix.scr** from the [latest release](https://github.com/dsoudakov-cm/MatrixScr/releases/latest) or build it below. Keep it in a permanent folder.
2. Right-click **Matrix.scr** and choose **Install**. On Windows 11, you may need **Show more options** first.
3. In **Screen Saver Settings**, select **Matrix** and click **Settings**. Try the live preview, click **OK** to save, then **Apply** in Windows.

You can also right-click the file and choose **Configure**. For a quick fullscreen test, run `./Matrix.scr /s` in PowerShell. Move the mouse or press a key to exit.

The screensaver is an unsigned x64 Windows executable. The release includes a SHA-256 checksum. To check a download, compare the output of `Get-FileHash .\Matrix.scr -Algorithm SHA256` with `Matrix.scr.sha256`.

## Tune the rain

![Matrix Settings with the live preview and default controls](docs/settings.png)

| Try | What happens |
| --- | --- |
| **Red pill** | Fly at warp speed through crimson shockwaves. |
| **Blue pill** | Drift through ice-blue columns as the rain slows to a crawl. |
| **Slalom** + **Updraft** | Weave between columns that flow in opposite directions. |
| **Shuffle** | Randomize all seven visual controls and keep your monitor choice. |
| **Reset** | Restore the original green fly-through and span all monitors. |

Adjust density, glyph size, palette, speed, trail length, camera and effect independently. Uncheck **Span all monitors** to use only the primary display. **OK** saves your choices under `HKEY_CURRENT_USER\Software\Matrix Rain`. **Cancel** discards changes.

## Build from a clone

Start Docker Desktop in Linux container mode, or use Docker Engine with the Buildx plugin. The first build downloads Rust, MinGW-w64 and the locked Cargo dependencies. You only need Docker and your shell on the host.

From the repository root on **macOS or Linux**, run

```sh
./build.sh
```

On **Windows 11 or later**, run in PowerShell

```powershell
.\build.ps1
```

Both scripts run the tests inside Docker, cross-compile for Windows x64 and write **dist/Matrix.scr** and **dist/Matrix.scr.sha256**. The build works from a clean checkout without a local Rust installation. The screensaver runs on Windows.

## Releases

[Cargo.toml](Cargo.toml) holds the project version. Releases follow [Semantic Versioning](https://semver.org/) with tags such as `v0.1.0`. To release a new version, update the package version and lockfile, record the changes in [CHANGELOG.md](CHANGELOG.md), then tag the reviewed commit. The [release workflow](.github/workflows/release.yml) checks the tag against Cargo, runs the Docker build and publishes both files.
