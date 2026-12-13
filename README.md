# Red Tide · 赤潮突击队

An original first-person arcade campaign for Gizlet OS and the Gizlet browser player. A train unfolds into a mechanical centipede under your feet. Eight stages take you from a jungle gorge to a living planet. Move freely, jump between platforms, dodge energy pulses and carry your combo through each wave.

[Play online](https://gizlet.io/play/gizlet.io/idy/red-tide) · [Install on Gizlet OS](https://gizlet.io/idy/red-tide)

![Red Tide](store/cover.png)

## What's new in 1.2

Stages now have their own objectives. In Stages, press Y to watch a route or X to go straight to a boss demo. Either demo can be viewed before unlocking a stage. B returns to the map without changing your save.

| Mission | What to look for |
| --- | --- |
| Runaway Train | Sprint across four failing viaducts. Swim under the warning barrier with B and ride the freight lift back up if you miss a jump. |
| Sunken City | Drain the pump chambers by destroying glowing relays while dodging moving barriers. |
| Orbital Lift | Change lanes as debris falls. Climb between elevator shafts. |
| Frost Quarry | Dodge the oncoming ploughs or destroy their front cores. |
| Gravity Lab | Move between the two polarity lifts to bring the switches into reach. |
| Foundry | Time your runs past alternating jets. A clears low flames and B ducks under high ones. |
| Cloud Fleet | Ride the wind between ships and get clear of the cargo presses and patrol sweeps. |
| Planet Mind | Break the living nests. Destroy both feelers before they regenerate to open the eye, then escape by shuttle. |

## Arcade rules

- Destroy the flying supply pod and collect its bouncing badge. S fans out five shots, M fires rapidly and L pierces aligned targets. The emblem, gauntlet and shots share a color.
- Look for the robot runners' glowing chests. Duck under a pulse or dodge it. Break the gold locks to open armored gates.
- Each run starts with three lives. A spare life brings you back to the current encounter with a short shield. Running out gives you a checkpoint retry. The original save format and controls are preserved.
- On the title screen, press Up, Up, Down, Down, Left, Right, Left, Right, B, A. The same sequence toggles the 30-life bonus off. The setting lasts until you quit.

## Development

Install a current stable Rust toolchain, CMake, Clang, pkg-config and raylib's OpenGL and window system prerequisites. On macOS install the Command Line Tools and Homebrew packages `cmake pkg-config python zig squashfs`. On Linux install the X11 and OpenGL headers as well.

- `./scripts/dev.sh test` runs the Rust tests.
- `./scripts/dev.sh run --release` starts the desktop build.
- `./scripts/dev.sh build --release` builds the desktop executable.
- `./scripts/dev.sh web` prepares the browser player.
- `./scripts/dev.sh package aarch64-unknown-linux-gnu wasm32-unknown-emscripten` builds both Gizlet Store packages.

The release targets are Runtime 1 on the R36S and R36MAX2 and the WebGL 2 player. Use Rust targets `aarch64-unknown-linux-gnu` and `wasm32-unknown-emscripten`, Python 3.11+, Zig, SquashFS tools and Emscripten. Set `GIZLET_RAYLIB_LIB` to the directory containing Runtime 1's ARM64 libraylib.so.

## Play

Use the left stick to move, right stick to look around and R1 to fire. Y turns toward the closest target in your view, or the next landing ring when the path is clear. Take a running jump near a deck edge. Red lanes call for a sidestep. Back away from a crosswise strip. Jump low pulses as the warning turns yellow and duck under high ones.

| Gizlet control | Default keyboard | Action |
| --- | --- | --- |
| D-pad | Arrow keys or WASD | Move or choose |
| A | Space, Enter or K | Jump, confirm or retry |
| B | J or Backspace | Crouch, dive in the river or go back |
| X | I | Toggle auto-run or watch a boss demo in Stages |
| Y | U | Face a target or landing, or watch the selected route in Stages |
| L1 and R2 | Q and C | Turn left and right |
| R1 | E | Hold for continuous fire |
| L2 | Z | Duck |
| Right stick up and down | R and F | Look up and down |
| Start | P | Pause or resume |
| Select | O | Change menu language |

The active player profile stores the latest checkpoint, stage records, language, sound and impact settings. Stage selection starts a fresh run from the chosen stage. Demos do not modify campaign progress.

## Source and verification

- `src/game.rs` and `src/game/` implement the 60 Hz simulation, eight routes, boss patterns and controller replay. `src/client.rs` handles input and game state. `src/profile.rs` handles saves.
- `src/world.rs`, `src/models.rs`, `src/arcade.rs`, `src/bulkhead.rs` and `src/mesh.rs` generate the geometry. The modules in `src/scene/` render mission-specific obstacles and the escape sequence. `src/scene.rs` assembles runner poses at load time and draws the scene. `src/ui.rs` draws the full-resolution interface. Regenerate the bundled font subset with `python tools/typeface.py /path/to/GizletSans-Bold.ttf` after installing FontTools and updating translated text. It also writes the glyph list that the runtime uses to load its font atlas.
- `src/audio.rs` mixes the score and effects. [MUSIC.md](MUSIC.md) explains how to regenerate the audio.
- [PACKAGING.md](PACKAGING.md) covers build prerequisites, both targets and browser tests. The hosted listing is [gizlet.io/idy/red-tide](https://gizlet.io/idy/red-tide).
- For desktop frame captures set `RED_TIDE_CAPTURE` to an output directory and run the release build. Use `RED_TIDE_SIZE=640x480` or `1024x768`, `RED_TIDE_LITE=1` for the handheld render budget and `GIZLET_LANG=zh-CN` for Chinese.
- Set `RED_TIDE_BENCH=240` for frame statistics after warm-up. Desktop timing is a regression check. Handheld timing requires a device. Set `RED_TIDE_REPLAY=1` for an automated campaign or `RED_TIDE_FILM` to a directory for a desktop FFmpeg recording with a separate time-stamped event list.

See [LICENSE](LICENSE) for terms and [ASSETS.md](ASSETS.md) for credits.
