# Building Red Tide locally

The same Rust executable runs on the desktop, the handheld and the web. The local commands build packages for the hosted project `gizlet.io/idy/red-tide`. They need no Store credentials and never upload anything.

## Desktop

Use a Rust toolchain with Cargo, CMake, a native C compiler, libclang for bindgen and Python 3.11 or newer. The commands use the committed Cargo lockfile. On macOS, install the Command Line Tools and run `brew install cmake pkg-config python@3.12`. On Ubuntu 24.04, install the development packages below.

```sh
sudo apt-get install build-essential cmake pkg-config libclang-dev libgl1-mesa-dev \
  libx11-dev libxcursor-dev libxi-dev libxinerama-dev libxrandr-dev python3
```

The reference build uses Rust 1.100.0, CMake 4.5.1, Python 3.12, Zig 0.17.1 and Emscripten 7.0.1. Set `PYTHON` to the interpreter path if the default Python is too old.

```sh
rustup toolchain install 1.100.0
export RUSTUP_TOOLCHAIN=1.100.0
rustup target add aarch64-unknown-linux-gnu wasm32-unknown-emscripten
./scripts/dev.sh test
./scripts/dev.sh build --release
./scripts/dev.sh run --release
```

For an unattended desktop replay with the handheld rendering path, use `RED_TIDE_LITE=1 RED_TIDE_SIZE=640x480 RED_TIDE_REPLAY=1 ./scripts/dev.sh run --release`. This still needs a working graphics context.

## Gizlet OS Runtime 1

Install [Zig 0.17.1](https://ziglang.org/download/) on the build host. Obtain the ARM64 raylib 6.0 library from [Gizlet OS](https://github.com/gizlet/os/tree/3f37329e22f0c1052c000d79c960bd243a46e3b2). The following commands match the Runtime 1 build in the [Gizlet hosted build template](https://github.com/gizlet/skill/blob/main/skills/gizlet-dev/assets/hosted-ci.yml). Run the Bazel step in a Linux build environment with Bazelisk, SquashFS tools, uidmap and user namespaces.

```sh
git clone https://github.com/gizlet/os.git ../red-tide-os
git -C ../red-tide-os checkout --detach 3f37329e22f0c1052c000d79c960bd243a46e3b2
(cd ../red-tide-os && bazel build --config=r36s //runtime:raylib)
export GIZLET_RAYLIB_LIB="$(cd ../red-tide-os/bazel-bin/runtime && pwd -P)"
./scripts/dev.sh package
```

To cross-compile on macOS, copy the resolved `libraylib.so` file from that build and point `GIZLET_RAYLIB_LIB` at the containing directory. Dereference any symlink during the copy. Check for the ARM64 ELF architecture and SONAME `libraylib.so.600`. A desktop raylib or the 6.2 ABI will fail the build check.

The Zig wrapper targets glibc 2.36. It resolves Rust's unwinder through libunwind and leaves raylib's transitive graphics dependencies to Runtime 1. The `gizlet-os` feature enables evdev and links to the shared runtime. The package contains `bin/red-tide` and the complete asset tree. Start it through the Launcher so the graphics libraries, working directory and profile directories are set up.

## Browser

Install [emsdk](https://github.com/emscripten-core/emsdk) and activate it in the shell that runs the build. Node 20 or newer is needed for the local player checks.

```sh
git clone https://github.com/emscripten-core/emsdk.git ../red-tide-emsdk
../red-tide-emsdk/emsdk install 7.0.1
../red-tide-emsdk/emsdk activate 7.0.1
source ../red-tide-emsdk/emsdk_env.sh
./scripts/dev.sh web
./scripts/dev.sh test-web --serve
```

The server prints loopback URLs for the standalone handheld and the sandboxed player. It supplies `/sdk/input/1.js` from the locked device-input checkout. A plain file server without that route cannot run the player. Stop the preview with Ctrl+C.

```sh
npm ci --prefix web
web/node_modules/.bin/playwright install chromium
./scripts/dev.sh package wasm32-unknown-emscripten
./scripts/dev.sh test-web
```

On Linux CI use `playwright install --with-deps chromium` through the same local executable. Set `RED_TIDE_SCREENSHOTS` to a directory to keep captures from both runs. The test checks the 560×700 case with its 1024×576 framebuffer at 2× density, a 640×480 opaque-origin sandbox, resizing to 1024×768 and 960×540, remapped input, language persistence, starting a run and pausing.

The browser build uses WebGL 2. `scripts/web.cmake` selects raylib's GLES 3 renderer so vertex arrays are available. `build.rs` links the project's bridge and the SDK's Emscripten library. `web/player.js` publishes framebuffer dimensions, waits for the guest's saves, then starts the Emscripten module with the asset preloader. The game reads the guest's activity and saves under `red-tide`. The host retains focus in the sandbox. All package files load relative to the game's URL.

## Both packages

With both SDKs configured, run one command.

```sh
./scripts/dev.sh package aarch64-unknown-linux-gnu wasm32-unknown-emscripten
```

| Target | Tier | Entry |
| --- | --- | --- |
| `aarch64-unknown-linux-gnu` | lite | `bin/red-tide` |
| `wasm32-unknown-emscripten` | full | `index.html` |

The output directory defaults to `dist/`. Override it with `DIST_DIR`, and set `CARGO_TARGET_DIR` separately to relocate Cargo output. The web target also refreshes `dist/web/` for preview. Use the same overrides when running the browser tests.

Archives use `io.gizlet.idy.red-tide-<version>-<target>-<tier>.gzl`. The packer reads the version from `gizlet.toml`, writes a schema 3 manifest and hashes every payload file into `CHECKSUMS` with SHA-256. ZIP entries use sorted paths, fixed timestamps and explicit Unix permissions. The archive is replaced only after it closes successfully. To check an extracted package, run `shasum -a 256 -c CHECKSUMS` in its root.

Keep the complete non-hidden `assets/` tree available, including the title image, OGG audio, fallback font and notices. Web builds preload these files at the same paths through `game.data`. The packages include `LICENSE`, `ASSETS.md`, the project notices in `licenses/` and third-party notices collected from the build inputs. See [Component notices](licenses/NOTICE.md).
