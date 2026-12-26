# Graphics of the engine

Summary: see what the new engine draws today, what it will draw, and how its two looks, Original and Beautiful, are meant.

The new engine draws the places of the game from your own files. On top of that it can make the
picture more beautiful than the original was: sharper, with better light, with air that takes the
light, and with finer surfaces. You choose between two looks, and every single effect has a switch.

## State

Planned, and a small part is built. The engine cannot play a game yet, so there is nothing here that
you can switch on. What it draws today is shown by [a first picture](engine-first-picture.md), with
a world that code makes up.

[The progress page for the picture](https://jorisjonkers-dev.github.io/rauls-toolbox/progress/engine/rendering/)
has a bar for each group below and a line for each feature, and
[the one for the far land](https://jorisjonkers-dev.github.io/rauls-toolbox/progress/engine/distant_lod/)
too. They are counted anew with every change.

| Group | Today | Comes |
| --- | --- | --- |
| Sharpness | The ground stays sharp at a slant | The same for every texture, in steps from 1 to 16; smooth edges in several kinds; sharpening; a smaller inner picture that is scaled up, on every graphics card |
| Light | The sun by day and the moon at night, with shadows of land, things and people, under [the real sky](engine-sky.md) | The light of each room; every lamp with its colour, its reach and its flicker; shadows from lamps; shade in corners and where things touch; signs that light the street, also from far away; a dim light from the stars |
| Air | The air of the real sky | The fog and the clouds of the weather; god rays; light that is seen in dust; fog that lies in valleys; clouds that throw shadows |
| Surfaces | The colours of land, things and people | Bumps, gloss and glow as the files have them; then reflections, glass, wet roads, and finer skin, hair and eyes |
| Water | nothing | The surface with its waves and colours, the sky in it; later things in the reflection and a soft shore |
| Plants | nothing | Grass and trees, moving in the wind; later light through leaves |
| Effects | nothing | Fire, smoke, sparks and marks of shots; later smoke that takes the light of the place |
| The eye | nothing | The look of each place as the game has it; the eye that adapts; bloom; night skies and fog without bands; your own brightness, warmth, saturation and contrast; depth of field, blur of motion and grain, each with a switch |
| Far land | nothing | Land, buildings and trees to the horizon, from the files that Raul makes |
| Ray tracing | nothing | Later, and never needed for a good picture |

## How to use it

Nothing yet. When it is there, two settings choose the picture:

- **The look.** `Original` shows what the files of the game say and adds nothing. `Beautiful` shows
  the same place with the additions of the table above.
- **The quality**, from low to very high. It says how fine each thing is drawn, and so what it
  costs.

One key changes between the two looks while you play, so that you can compare them, and each effect shows
what it costs.

A change of a single effect stays when you change the look or the quality. The settings will be on
the page of settings of the engine ([engine-settings.md](engine-settings.md)).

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

- Nothing of this page can be tried with a game today.
- The upscalers of the makers of graphics cards are not planned for now. The one of the engine works
  on every card.
- A screen with HDR is not used yet.
- Ray tracing has no date.

## Where it lives

- Design: [graphics.md](../design/graphics.md), with the order of the work and its tickets;
  [original-places.md](../design/original-places.md) for what the files of the game say;
  `existing-mods.md` (Task #597) for mods.
- The list of wishes: [graphics-of-others-2026-12-26.md](../research/graphics-of-others-2026-12-26.md).
- The rows that the progress counts: `catalogue/nvengine/rendering/` and `catalogue/nvengine/distant_lod/`.
- Crates: [`nvengine-render-wgpu`](../../engine/crates/nvengine-render-wgpu/README.md) and
  [`nvengine-wgpu-seam`](../../engine/crates/nvengine-wgpu-seam/README.md).
