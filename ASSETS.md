# Asset credits

The cast, environments and effects are original to Red Tide. See LICENSE for the game terms.

The 3D cast, flying courier, power badges and armor are constructed in src/models.rs, src/arcade.rs and src/bulkhead.rs. The environments are built in src/world.rs and the stage-specific meshes, creatures, moving obstacles and extraction ship are constructed in src/scene/. See [artwork sources](store/ART.md) for the AI-assisted cover, icon and title illustration, and [music and sound](MUSIC.md) for the eleven original loops, twenty-two effects and stage fanfare. The game's offline synthesizer uses no samples. Store screenshots come from the desktop renderer's controller previews.

The release packages include dependency notices under licenses/. The web shell credits Gizlet's player template, and browser builds link Emscripten. raylib provides graphics and audio, glam provides vector math and gizlet/device-input reads the user's configured controls.

Gizlet Sans Bold is a subset of the [Gizlet Runtime font](https://github.com/gizlet/rustcraft/tree/7631b29df5639ed30fbceb65a2e4ead0fcdf49c5/assets/fonts) for the game's English and Simplified Chinese strings. The Atkinson and Noto components are distributed under the SIL Open Font License. Phosphor Icons uses MIT. See assets/fonts for the full notices.
