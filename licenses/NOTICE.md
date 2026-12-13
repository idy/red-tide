# Component notices

The Red Tide game license is in `LICENSE`. Font notices travel with the artwork under `assets/fonts`. See `ASSETS.md` for asset provenance.

The project follows the public [Gizlet development guide](https://github.com/gizlet/skill) and the Runtime 1 build interface demonstrated by [Overeaten](https://github.com/gizlet/overeaten/tree/603e0e8ce458f6ea0c94e88cf462a44e881e647b). The accompanying Gizlet MIT notice covers those references.

Both packages include these components and their notices.

- [raylib 6.0](https://github.com/raysan5/raylib) by Ramon Santamaria and [raylib-sys 6.0.0](https://github.com/raylib-rs/raylib-rs) by the raylib-rs team use the zlib license. Gizlet OS provides its own shared raylib. The browser build links the copy supplied by raylib-sys.
- [gizlet-device-input](https://github.com/gizlet/device-input) provides input on all platforms. The web build links its Emscripten bridge and loads the JavaScript SDK from the player.
- The packages include MIT notices for the Rust standard library and linked Rust dependencies, including glam, gizlet-device-input and serde_json. The handheld build also uses libc.
- The browser package includes Emscripten, musl and LLVM notices. The device package includes the LLVM libunwind notice.

The build adds notices from the dependency versions resolved in `Cargo.lock` and from the installed toolchains to this directory. Playwright runs only during browser testing.
