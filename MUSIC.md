# Red Tide soundtrack

Red Tide has 11 original music loops and 13 original effects. The score, oscillators, noise, drums and effects are generated from the source in `tools/music*.py`. No recordings, instrument libraries or external samples are required. The game ships the rendered Ogg Vorbis files in `assets/audio` and needs no Python runtime.

## Cue sheet

| ID | Scene | Track | BPM | Time | Arrangement |
| --- | --- | --- | ---: | ---: | --- |
| 0 | Title and map | Boarding Light | 136 | 0:56 | The opening leap and falling answer introduce the main theme. |
| 1 | Runaway Train | Third Rail | 164 | 1:10 | Pairs of metal strikes mark the rail joints against a galloping bass. |
| 2 | Sunken City | Neon Below | 132 | 1:27 | Descending bell ripples leave room for the syncopated lead. |
| 3 | Sky Elevator | Service Rings | 152 | 1:16 | The arpeggio climbs in overlapping groups of four over a steady kick. |
| 4 | Dust Mine | Red Sand | 148 | 1:18 | Three uneven accents and a flattened second lead the melody into the turn. |
| 5 | Gravity Lab | Other Side Up | 158 | 1:13 | The keyboard figure reverses direction at the middle of each beat pair. |
| 6 | The Foundry | Drop Forge | 140 | 1:22 | Half-time snare, double kicks and short muted chords set the press rhythm. |
| 7 | Cloud Fleet | High Wake | 168 | 1:09 | The chorus opens the track, with fast kicks under long upper-register notes. |
| 8 | Planet Mind | Second Pulse | 150 | 1:17 | Paired heartbeats give way to a darker answer to the title theme. |
| 9 | All bosses | Redline | 178 | 1:05 | A chromatic riff alternates with a high harmonized refrain. |
| 10 | Victory | Clear Horizon | 144 | 0:27 | The lead lands in F major and repeats in harmony. |

File stems in order are `title`, `train`, `city`, `elevator`, `mine`, `lab`, `foundry`, `fleet`, `mind`, `boss` and `victory`. Effect stems match the lowercase names of the `Cue` variants.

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

- [music_score.py](tools/music_score.py) contains the two eight-bar melodies, chord sequences, kick patterns, guitar rhythm and form of each piece. Each bar has 16 steps. A scale symbol starts a note, `-` sustains it and `.` rests. The minor scale runs from `1` to `7` and continues through `8`, `9`, then `A` to `F`. The borrowed pitches `Y`, `Z` and `X` are the flat second, tritone and raised seventh.
- [music.py](tools/music.py) arranges each eight-bar section. `A` is the theme, `a` its shorter variation, `B` the answer, `h` the harmonized answer, `R` the guitar break and `C` the half-time bridge. Delays and note tails wrap into the first bar. A short taper at the splice keeps the downbeat on the grid.
- [music_synth.py](tools/music_synth.py) builds the lead, bass, power chords, bells, pads and drums. [music_fx.py](tools/music_fx.py) layers sweeps, tuned voices and filtered noise into each effect.

## Playback

Create one `Audio` after opening the window. Call `update(track, paused, enabled)` every frame and `play(cue)` on events. Drop the owner before `CloseWindow`. Streams and sounds are declared before the device guard in [src/audio.rs](src/audio.rs) so Rust drops them first.

The assets use 32 kHz mono for handheld speakers and a small web preload. Music totals 12 minutes 40 seconds and the complete audio set occupies about 6.1 MiB. One stream runs during normal play. During a short crossfade a second stream runs until the previous track reaches silence. The short effects are decoded once, with up to three voices for overlapping events. At 48 kHz stereo their decoded sample buffers use about 3.7 MiB.

Pausing holds the music position, clears current effects and allows menu selection and confirmation. Disabling sound suppresses all cues. Warnings, damage and result stingers briefly lower the music. Rapid events reduce the level of subsequent effects, with priority for the warning and result cues. A missing device leaves play silent. A missing asset silences only that track or effect.
