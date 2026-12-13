# Red Tide · 赤潮突击队

An original first-person arcade campaign for Gizlet OS and the Gizlet browser player. A train unfolds into a mechanical centipede under your feet. Eight stages take you from its roof to a living planet. Move freely, jump between platforms, dodge energy pulses, collect spread shots and carry your combo through each wave.

## Development

Install a current stable Rust toolchain, CMake, Clang, pkg-config and raylib's OpenGL and window system prerequisites. On macOS install the Command Line Tools and Homebrew packages `cmake pkg-config python zig squashfs`. On Linux install the X11 and OpenGL headers as well.

- `./scripts/dev.sh test` runs the Rust tests.
- `./scripts/dev.sh run --release` starts the desktop build.
- `./scripts/dev.sh build --release` builds the desktop executable.
- `./scripts/dev.sh web` prepares the browser player.
- `./scripts/dev.sh package aarch64-unknown-linux-gnu wasm32-unknown-emscripten` builds both Gizlet Store packages.

The release targets are Runtime 1 on the R36S and R36MAX2 and the WebGL 2 player. Use Rust targets `aarch64-unknown-linux-gnu` and `wasm32-unknown-emscripten`, Python 3.11+, Zig, SquashFS tools and Emscripten. Set `GIZLET_RAYLIB_LIB` to the directory containing Runtime 1's ARM64 libraylib.so.

Use the left stick to move, right stick to look around, R1 to fire, A to jump and B to duck. Start pauses play. Menus use the D-pad, A to confirm and B to go back.

See LICENSE for terms and ASSETS.md for credits.
