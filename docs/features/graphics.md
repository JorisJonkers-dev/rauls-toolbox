# Graphics of the engine

Summary: see what the new engine draws today, what it will draw, and how its two looks, Original and Enhanced, are meant.

The new engine draws the places of the game from your own files. On top of that it can make the
picture more beautiful than the original was: sharper, with better light, with air that takes the
light, and with finer surfaces. You choose between two looks, and every single effect has a switch.

## State

Planned, and a small part is built. The engine cannot play a game yet, so there is nothing here that
you can switch on. What it draws today is shown by [a first picture](engine-first-picture.md), with
a world that code makes up.

The two looks, the four steps of quality, the key that compares them and the clock for each effect are
there, and every program of the engine that plays a game has them, from its first screen on. The
settings that the first screen opens are the same as those in the pause; the key that compares the looks
acts only while you play. Today the two looks differ in the eye and the air alone: the enhanced look has
bloom, an eye that adapts, the tones of a film, night skies without bands and weaker beams of the sun. The
larger effects are still to come, and a picture of the two side by side comes with them.

[The progress page for the picture](https://jorisjonkers-dev.github.io/rauls-toolbox/progress/engine/rendering/)
has a bar for each group below and a line for each feature, and
[the one for the far land](https://jorisjonkers-dev.github.io/rauls-toolbox/progress/engine/distant_lod/)
too. They are counted anew with every change.

| Group | Today | Comes |
| --- | --- | --- |
| Sharpness | The ground stays sharp at a slant | The same for every texture, in steps from 1 to 16; smooth edges in several kinds; sharpening; a smaller inner picture that is scaled up, on every graphics card |
| Light | The sun by day and the moon at night, with shadows of land, things and people, under [the real sky](engine-sky.md) and by day in the light of the weather; with the enhanced look round things are shaded as in the real world, and the light of a lamp ends on walls; the light and the fog of each room; every lamp with its colour, its reach and its flicker | Shadows of people from more lamps than those that the files mark; shade in corners and where things touch; signs that light the street, also from far away; a dim light from the stars |
| Air | The air of the real sky | The fog and the clouds of the weather; god rays; light that is seen in dust; fog that lies in valleys; clouds that throw shadows |
| Surfaces | The colours of land, things and people with their bumps, their shine and their glow; glass, beams of light and painted shadows as the files have them; windows that are bright by day and dark at night | Reflections, moving textures, stains and signs on walls, wet roads, and finer skin, hair and eyes |
| Water | nothing | The surface with its waves and colours, the sky in it; later things in the reflection and a soft shore |
| Plants | nothing | Grass and trees, moving in the wind; later light through leaves |
| Effects | nothing | Fire, smoke, sparks and marks of shots; later smoke that takes the light of the place |
| The eye | The colours of each place as the game has them: the warm Mojave, the grey green Capital Wasteland, each room with its own, and with the weather and the hour as they change; the eye that adapts; bloom; night skies and fog without bands; your own brightness, warmth, saturation and contrast | What a drug, a blow or a scene does to the picture for a time; depth of field, blur of motion and grain, each with a switch |
| Far land | [Land, buildings and trees to the horizon](engine-far-land.md), from the files of the game or those that Raul makes | Lit windows at night, and shadows of far hills |
| Ray tracing | nothing | Later, and never needed for a good picture |

## How to use it

Every program of the engine that draws a picture has the two looks, and a program without a picture has
none of it. You choose on the page of settings, which the first screen and the pause open; the key acts
only while you play. Two settings choose the picture:

| Setting | Values | Default | A new value counts |
| --- | --- | --- | --- |
| `graphics.style`: what is drawn. `original` is what the files of the game say, and nothing more. `enhanced` is the same place with the additions of the table above | `original`, `enhanced` | `original` | at once |
| `graphics.preset`: how fine it is drawn, and so what it costs | `low`, `medium`, `high`, `ultra` | `high` | at once |
| `input.bind.graphics.toggle-style`: the key that shows the other look | keys and buttons | F8 | at once |

They are on the page of settings of the engine ([engine-settings.md](engine-settings.md)), and beside each option of the picture
is [a preview of what it does](graphics-previews.md).

- **Compare the two looks with one key while you play.** It changes no setting, so the next start shows
  the look that you chose.
- **A change of a single effect stays** when you change the look or the quality. An effect that you switch
  on by hand is there with the original look too.
- **The quality** changes one thing today: how many cells of the land are shown on each side of you
  (`world.cells-around`): 2, 3, 4 or 6. With `high` that is as far as without this setting.

With the source code and a graphics card you can draw both looks of a made-up village into two files. No
game is needed:

```sh
cd engine
mise exec -- cargo run -p nvengine-wgpu-screen --example two_looks -- <folder>
```

`at=17:30`, `side=250` and `up=5` after the folder choose the time of the day and where you look, and a
setting with its value, such as `graphics.preset=low`, changes that one.

### What an effect costs

Every effect that is on can have the time that your graphics card takes for it in one picture, such as
`0.42 ms`. The card measures it by itself, and the number is the average of the last 120 pictures in which
the effect was drawn. It stands beside the switch on the page of settings. Taking a time costs one itself,
so the card writes one down only when a program asks for it before it starts: a bench or a tool that
reads the times, such as the program that draws the two looks of the village into files. While you
play, every effect says `not measured`, because no program of a player asks for the times. What was measured before a change of the
quality does not count after it, because the same pass may be drawn another way then.

It says `not measured` when there is no number: no program has asked for the times, your driver has no
clock for it, as on every Mac, the effect is drawn together with something else, it was switched on a
moment ago, or there is nothing of it to draw now, such as rays of the sun at night. Then it is not known
what it costs. It is never shown as nothing, and never guessed.

### When the pictures come slowly

Look for `Resizable BAR` in the settings of your computer that come before the system starts (the BIOS). Some call it `Smart Access
Memory`, and it needs `Above 4G Decoding`. Without it the processor sees only 256 MiB of the memory of the graphics card, and the
engine shares them with your desktop, a browser and every other program. When they are full, pictures come much slower: on one
computer the same place had 50 in a second instead of 317. The engine takes some of them itself and cannot say what others take. Until
you change the setting, closing a browser or another game helps too.

On Linux the engine looks for this when it starts, and writes one line into [the log](run-logs.md) when the memory is small. So it
is in the logs of a [bug report](bug-report.md) too.

## What happens

- **The original look is always there.** No addition replaces a part of it, and you can go back to
  it in one step.
- **The picture changes nothing in the game.** What a rule, a script or a save knows is the same
  with every look. With several players each has their own.
- **A graphics card that lacks something** gets the picture without that effect. The setting says
  that it is not available.
- **Your graphics mods are used as they are**: textures, models, weathers and the light of rooms.
  A mod that changes the program of the original game, such as a shader pack, cannot work here; the
  engine has effects of its own in its place, and Raul will say so for each mod.
- **Blur of motion, depth of field and grain can be off** in every look.

## Limits and known faults

- Nothing of this page can be tried with a game today: the made-up village of the engine's own example is
  what shows it, and a game needs its files.
- The upscalers of the makers of graphics cards are not planned for now. The one of the engine works
  on every card.
- A screen with HDR is not used yet.
- Only on Linux, and only with some drivers, the engine knows how much of the graphics card the processor sees.
- Ray tracing has no date.

## Where it lives

- Design: [graphics.md](../design/graphics.md), with the order of the work and its tickets;
  [original-places.md](../design/original-places.md) for what the files of the game say;
  `existing-mods.md` (Task #597) for mods.
- The list of wishes: [graphics-of-others-2026-12-26.md](../research/graphics-of-others-2026-12-26.md).
- The rows that the progress counts: `catalogue/nvengine/rendering/` and `catalogue/nvengine/distant_lod/`.
- Crates: [`nvengine-looks`](../../engine/crates/nvengine-looks/README.md) for the looks, the steps and the
  times, [`nvengine-wgpu-screen`](../../engine/crates/nvengine-wgpu-screen/README.md) for the effects of the
  screen, [`nvengine-render-wgpu`](../../engine/crates/nvengine-render-wgpu/README.md) and
  [`nvengine-wgpu-seam`](../../engine/crates/nvengine-wgpu-seam/README.md).
