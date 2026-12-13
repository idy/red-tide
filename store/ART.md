# Red Tide store and title art

The train's headlamp links the [cover](cover.png) and [icon](icon.png). The icon shows the locomotive head-on. On the cover the train faces the pilot as its carriages lift off the track.

## Source and distribution

Created for Red Tide with OpenAI's built-in image generation tool. The game's original train prototype guided the palette and silhouette. The pilot follows the character brief for the in-game model, with exposed dark hair, an open helmet, a clear aqua visor, a round teal earpiece and red and ivory armor. The lettering is part of the illustration. The only image inputs were the Red Tide illustrations generated in the sequence below. No stock art, external fonts, game captures or third-party characters were used.

These are first-party assets for idy's public Red Tide listing and game packages on Gizlet. The [project license](../LICENSE) applies. Other redistribution requires permission from idy.

| Asset | Original generation | Store PNG | Review size |
| --- | --- | --- | --- |
| [Cover](cover.png) | [1672 × 941](source/cover-master.png) | 1920 × 1080 | 640 × 360 |
| [Icon](icon.png) | [1254 × 1254](source/icon-master.png) | 512 × 512 | 64 × 64 |

## Export

Run these commands from `store/` with ImageMagick 7. They use the original PNGs with their generation metadata. The cover is scaled up and center-cropped to exactly 16:9. Both store exports use opaque RGB and leave corner rounding to Gizlet. The [in-game title image](../assets/intro.png) preserves the final cover composition at 1280 × 720. The lossless PNG works on builds of raylib with JPEG disabled.

```sh
magick source/cover-master.png -filter Lanczos -resize '1920x1080^' -gravity Center -extent 1920x1080 -strip -define png:color-type=2 cover.png
magick source/icon-master.png -filter Lanczos -resize 512x512 -strip -define png:color-type=2 icon.png
magick cover.png -filter Lanczos -resize 1280x720 -strip -define png:color-type=2 ../assets/intro.png
```

## Generation prompts

All three steps used opaque backgrounds. New generations can vary. Use the masters above for exact exports.

### 1. Icon

> Use case: illustration-story
>
> Create one original square 1:1 full-bleed game icon for Red Tide. A spectacular graphic, near-symmetrical, front-on macro portrait of a scarlet mechanical centipede train's head lunging straight at us. Reads instantly at 64 pixels. This is a bold 1990s Japanese science fiction arcade cel illustration, heavy blue-black brush outlines, razor sharp drawn shapes, hard three-tone shadow cuts, hot vermilion and persimmon highlights, tiny flecks of worn offset printing. Make it feel like beautifully inked original anime art.
>
> Its face is a broad low shield of bright scarlet train armor with a pair of short outward swept pointed red fins rising at the two upper corners. A SINGLE HUGE circular glowing golden-orange locomotive headlight reactor is dead center like a cyclops, with an ivory-hot pupil and thick dark navy concentric machine rings. Outer diameter about 44% of canvas width. Narrow gold chevron lights in midnight slits flare up on either side of that one round lens. Beneath the brow, a dark ribbed locomotive grille and two big curved silvery ivory tusk-like mandibles hook downward and inward. Black and scarlet jointed front legs frame the silhouette at the outer edges. No humanoid body. Keep fins, jaws and lens clearly readable against saturated bright cyan-blue sky with a few tapered cream speed streaks bursting outwards.
>
> Center the face, strong silhouette, fill frame edge to edge, flat square corners, opaque background. Important detail inside central 84%. No writing, numbers, logos, badge, framing, padding, border, UI, watermark or mockup. No pre-existing characters or designs. No 3D rendering or soft airbrushed digital painting.

### 2. Cover composition

The icon master was the input to this step.

> Use case: compositing
>
> Expand and recompose this original square illustration as spectacular edge-to-edge 16:9 landscape arcade game box art for RED TIDE, 1920 × 1080. Image 1 is the head of the centipede train. Preserve its exact design, scarlet armor, two short pointed fins, gigantic round golden-orange lamp in a dark ring with four lugs, paired gold chevron lights, locomotive grille, and two hooked ivory jaws. Pull the camera way back to show its spectacular whole curling body, the pilot, and the world. Redraw it in dynamic three-quarter perspective. No square inset.
>
> Left half: this huge head lunges towards us and slightly right in powerful foreshortening, lamp centered near (32%,39%) of canvas. Behind the head a long train of clearly identifiable scarlet passenger carriages, each with rows of dark rectangular windows, unfolds into the monster's segmented centipede body with many paired sharp jointed legs. Show the carriages sweeping up into a dramatic broad curling arc across the sky behind the head and receding into the city along an elevated railway, as though a train has just torn itself off the rails. A leg slices diagonally past the left frame edge.
>
> Right third: a striking close portrait in the immediate foreground of our original adult ace pilot, shoulders turning at speed, head in expressive left-facing three-quarter profile, fierce and focused, brow furrowed, eyes visible. Short dark navy-black windswept hair exposed above the forehead, warm skin, open partial helmet with ivory shell around the ear, luminous teal circular headset, thin transparent aqua visor over eyes, scarlet and warm ivory armored flight suit with high navy collar. Hair and shoulders run off the right edge. Leave breathing room between faces.
>
> An enormous low pale butter-yellow sun and bands of apricot cloud cut through saturated cyan-blue sunset sky, backlighting the silhouettes. Far below, futuristic indigo city towers, power lines, tracks rushing past in perspective, a few orange speed sparks. Grand sense of height and momentum. Strong readable masses at small thumbnail size. Classic early 1990s Japanese science fiction arcade cel key visual: confident variable-width India ink contours, sculptural flat shadow blocks, sharp rim lights, exquisite hand-inked mechanical detail. Slightly worn screenprint grain and subtle ink flecks as in the reference.
>
> Text exactly "RED TIDE" only. In the lower left foreground spanning just over half the canvas width, one bold line of bespoke forward-slanted, squared-off ivory racing block letters, tight geometric cuts and a deep midnight-blue chunky extrusion with a thin vermilion speed slash. Let it punch through the dark railway perspective, completely legible with ample left and bottom margins, clear of both faces. Full bleed. No other writing, numbers, brands, existing characters, border, packaging, interface, watermark or screenshot.

### 3. Final cover framing

The composition from step 2 was the input to this step. The resulting illustration is the cover master.

> Use case: precise-object-edit
>
> Give this finished original RED TIDE box art a little more breathing room for a rounded-corner store card. Keep it exactly landscape 16:9. Zoom out around 6% and extend the artwork naturally to the edges. Keep the same precise illustration and placement, intense line quality and all colors intact. The top of the pointed red fin must have a little clear blue sky above it. The large racing wordmark "RED TIDE" must be fully legible with clear space between words and a safe margin from the left and bottom edges of at least 4% of the frame. Preserve its angular italic ivory lettering, dark navy extrusion and scarlet underline. Preserve the exact pilot, hair, face, teal headset and visor, red armor, train carriages, city and train monster design, glowing round golden lamp, ivory fangs, blue sky, yellow sun, dynamic perspective, crisp ink lines and worn 1990s cel print texture. No borders, no additional text, logos, symbols or watermarks.
