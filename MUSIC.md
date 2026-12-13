# Red Tide soundtrack

Red Tide has 11 original music loops, 22 effects and a stage fanfare. The score, oscillators, noise, drums and effects are generated from the source in `tools/music*.py`. No recordings, instrument libraries or external samples are required. The game ships the rendered Ogg Vorbis files in `assets/audio` and needs no Python runtime.

## Cue sheet

| ID | Scene | Track | BPM | Time | Arrangement |
| --- | --- | --- | ---: | ---: | --- |
| 0 | Title and map | Boarding Light | 136 | 0:56 | A clipped pulse lead plays the hero riff twice over different answering chords. |
| 1 | Runaway Train | Third Rail | 164 | 1:10 | The riff returns a whole step higher over galloping bass, rail strikes and descending toms. |
| 2 | Sunken City | Neon Below | 132 | 1:27 | Descending bell ripples leave room for the syncopated lead. |
| 3 | Orbital Lift | Service Rings | 152 | 1:16 | The arpeggio climbs in overlapping groups of four over a steady kick. |
| 4 | Frost Quarry | Red Sand | 148 | 1:18 | Three ice strikes follow the uneven guitar accents as wind whistles above the rails. |
| 5 | Gravity Lab | Other Side Up | 158 | 1:13 | The keyboard figure reverses direction at the middle of each beat pair. |
| 6 | Foundry | Drop Forge | 140 | 1:22 | Half-time snare, double kicks and short muted chords set the press rhythm. |
| 7 | Cloud Fleet | High Wake | 168 | 1:09 | The chorus opens the track, with fast kicks under long upper-register notes. |
| 8 | Planet Mind | Second Pulse | 150 | 1:17 | A breath and two short croaks answer paired heartbeats before the high refrain in D minor. |
| 9 | All bosses | Redline | 178 | 1:05 | A chromatic riff alternates with a high harmonized refrain. |
| 10 | Victory | Clear Horizon | 144 | 0:27 | The lead lands in F major and repeats in harmony. |

File stems in order are `title`, `train`, `city`, `elevator`, `mine`, `lab`, `foundry`, `fleet`, `mind`, `boss` and `victory`. Effect stems match the lowercase names of the `Cue` variants.

## Version 1.2

The mine and planet arrangements keep their melodies, keys, tempos and loop lengths. The added parts are rendered into `mine.ogg` and `mind.ogg`. Run `python -B tools/music.py mine mind fx` to rebuild both loops and the effects.

| Cue | Sound | Length | Gain | Minimum interval | Pitch rotation | Music duck |
| --- | --- | ---: | ---: | ---: | --- | ---: |
| `Crash` | The panel cracks twice, bends with a metallic clang and falls into a low rolling thud. | 552 ms | 0.48 | 90 ms | 1.0, 0.885, 1.09 | None |
| `Splash` | A hollow impact sends up a spray followed by a scatter of rising bubbles. | 494 ms | 0.48 | 220 ms | 1.0, 0.92 | None |
| `Pulse` | Two clipped beeps drop a fourth and a bright octave reply confirms the objective. | 546 ms | 0.46 | 240 ms | 1.0 | 360 ms |
| `Rescue` | A turbine builds and falls away between two navigation calls. A harmonized chip lead answers the second call. | 3.2 s | 0.55 | 3.2 s | 1.0 | 1.85 s |

For a recording, keep the `Win` cue on `Clear`. On the final stage only, start `Rescue` on the same frame as `TRACK:victory`, about 41 frames after `Clear` at 60 fps. Keep that downbeat fixed. The second navigation call lands on the B♭ chord one bar into *Clear Horizon*. Leave at least 192 frames after the cut for the full sound. The victory music returns to gain 0.61 during the final 250 ms of the duck. Stop the fly-over if the player leaves the victory track early.

## Version 1.1

The new opening of `title.ogg` falls from D5 to A4 and F4, then jumps back to D5 just before the third beat. The pulse width steps from one eighth to one quarter to three eighths as each note rings out. On `train.ogg` the guitar accents that same early leap in E minor. Short tom triplets answer the lead between the rail strikes. Both tracks retain their original tempos, bass sound and loop lengths.

| File | Use | Sound |
| --- | --- | --- |
| `stage_start.ogg` | New stage entrance | A two-beat call on pulse lead and drums ends on D♯. The first E of the train loop completes the phrase. |
| `hit.ogg` | Revised hit confirmation | A quick metallic snap and a higher return tick separate the hit from the initial shot. |
| `drop.ogg` | New capsule arrival | A descending three-note figure points out a fresh drop. |
| `pickup.ogg` | Revised upgrade | An ascending E major arpeggio jumps two octaves and echoes the last two notes. |
| `revive.ogg` | New extra life or return to play | A rising run, a short rest and a harmonized reply. |
| `rapid.ogg` | New Rapid shot | A tight double click leaves space for repeated hits. |
| `laser.ogg` | New Laser shot | Two sliding tones separate in pitch as they fall. |
| `spread.ogg` | New Spread shot | A low thump opens into a pair of staggered sweeps. |

The other 20 files are unchanged. To render just the affected loops and the effect bank, run `python -B tools/music.py title train fx` in the environment below.

## Render and verify

Use a clean Python 3.12 environment. The reference render uses the SoundFile wheel with libsndfile 1.2.2. From the project root, install the offline tool dependencies and render the full set.

```sh
python -m pip install numpy==2.2.6 scipy==1.15.3 soundfile==0.13.1
python -B tools/music.py
```

Pass one or more file stems to render individual tracks. Use `fx` to rebuild the effect bank. To compare a full second render, set `RENDER_DIR` to an empty scratch directory and run

```sh
python -B tools/music.py --out "$RENDER_DIR"
diff -qr assets/audio "$RENDER_DIR"
```

The generator fixes all noise seeds and derives each Ogg stream serial number from its file stem. It recalculates page checksums and decodes each file to verify the frame count, sample rate and peak. Music also has a level check and a boundary discontinuity check. Matching numerical and codec builds give repeatable files. Different native library builds can change the encoded bytes.

## Editing the score

- [music_score.py](tools/music_score.py) contains the two eight-bar melodies, chord sequences, kick patterns, guitar rhythm and form of each piece. `HERO` is the opening bar shared by the title and train. Each bar has 16 steps. A scale symbol starts a note, `-` sustains it and `.` rests. The minor scale runs from `1` to `7` and continues through `8`, `9`, then `A` to `F`. The borrowed pitches `Y`, `Z` and `X` are the flat second, tritone and raised seventh.
- [music.py](tools/music.py) arranges each eight-bar section. `A` is the theme, `a` its shorter variation, `B` the answer, `h` the harmonized answer, `R` the guitar break and `C` the half-time bridge. Delays and note tails wrap into the first bar. A short taper at the splice keeps the downbeat on the grid.
- [music_synth.py](tools/music_synth.py) builds the lead, bass, power chords, bells, pads and drums. [music_fx.py](tools/music_fx.py) layers sweeps, tuned voices and filtered noise into each effect.

## Playback

Create one `Audio` after opening the window. Call `update(track, paused, enabled)` every frame and `play(cue)` on events. Drop the owner before `CloseWindow`. Streams and sounds are declared before the device guard in [src/audio.rs](src/audio.rs) so Rust drops them first.

Call `stage_start()` once before the first `update` for a level. It replaces the menu confirmation with the fanfare and loads the loop while the previous music fades. The first update after the fanfare finishes starts the loop at its target level. Normal track changes crossfade without the fanfare. A pause, mute or track change cancels the call in progress.

For an offline mix, play the fanfare at gain 0.56. At the original pitch it lasts 23,415 frames at 32 kHz, about 44 frames of 60 fps video. Start the train at gain 0.50 immediately after it. For other openings, `STAGE_TRANSPOSE` gives the pitch shift in semitones for track IDs 1 through 9. Playback speed is `2 ** (semitones / 12)`, so divide the duration by that factor. The effect gains, spacing, pitch rotations and music ducking times are in [src/audio.rs](src/audio.rs).

The assets use 32 kHz mono for handheld speakers and a small web preload. Music totals 12 minutes 40 seconds and the complete audio set occupies about 6.2 MiB. One stream runs during normal play. During a short crossfade a second stream runs until the previous track reaches silence. Each effect has one decoded sample buffer shared by up to three raylib voices. At 48 kHz stereo the buffers, including the fanfare, use about 5.3 MiB.

Pausing holds the music position, clears current effects and allows menu selection and confirmation. Disabling sound suppresses all cues. Pickups, revivals, warnings, damage, objectives and result stingers briefly lower the music. Rapid events reduce the level of subsequent effects, with priority for cues that lower the music. A missing device leaves play silent. A missing asset silences only that track or effect.
