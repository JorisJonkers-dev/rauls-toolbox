# Graphics of the engine

Summary: see what the new engine draws today, what it will draw, and how its two looks, Original and Enhanced, are meant.

The new engine draws the places of the game from your own files. On top of that it can make the
picture more beautiful than the original was: sharper, with better light, with air that takes the
light, and with finer surfaces. You choose between two looks, and every single effect has a switch.

## State

Partly built. The engine plays a game and draws both looks, from the first screen of the program on. An
original game cannot be played yet, so the made-up village of [the first walk](engine-first-walk.md) shows it.

The two looks, the four steps of quality, the key that compares them and the clock for each effect are
there. Every program that plays a game has them when it draws a picture, from its first screen on; a program
without a picture has none of it. The settings that the first screen opens are the same as those in the pause; the key
that compares the looks acts only while you play. In words, the enhanced look has more today: textures that stay
sharp where you see them at a slant, edges that are smoothed and a picture that is sharpened; sides that the light
only grazes as light as in the real world, soft and weak small shadows under a grey sky, the light of a lamp that
ends on walls, and fires and lamps that keep their colour; rays around a low sun and moon, beams of light in dust
and fog, weaker beams at windows and lamps, a glare that goes out with the last sliver of the sun, and rain and snow that fall; shine on things and
on the ground, and ground that rain wets; more grass, seen farther, with light through the leaves; water that
mirrors the land and the buildings, and from the medium step of quality on the people too; smoke that gets thinner where it touches a wall or the ground. For the eye it
has bloom, an eye that adapts, the tones of a film, and night skies and fog without bands. The larger effects are
still to come, and a picture of the two side by side comes with them.

[The progress page for the picture](https://jorisjonkers-dev.github.io/rauls-toolbox/progress/engine/rendering/)
has a bar for each group below and a line for each feature, and
[the one for the far land](https://jorisjonkers-dev.github.io/rauls-toolbox/progress/engine/distant_lod/)
too. They are counted anew with every change.

| Group | Today | Comes |
| --- | --- | --- |
| Sharpness | With the enhanced look textures stay sharp at a slant, in several steps; smooth edges in several kinds; sharpening. A smaller inner picture that is scaled up works in every look, when you choose it and the graphics card can do it, and keeps the menus sharp | The picture drawn larger than the screen and scaled down |
| Light | The sun by day and the moon at night, with shadows of land, buildings, rocks and people, under [the real sky](engine-sky.md) and by day in the light of the weather; the light and the fog of each room; every lamp with its colour, its reach and its flicker. With the enhanced look round things are shaded as in the real world, small shadows are soft under a grey sky, the light of a lamp ends on walls, and fires and lamps keep their colour; the corners of a place are darker, and so is the ground where a thing stands on it, among grass and trees too | Shadows from more lamps than those that the files mark; a finer shade right where two things touch; signs that light the street, also from far away; a dim light from the stars |
| Air | The air of the real sky, fog that thickens with the distance, and clouds that move as the weather says. With the enhanced look rays stand around a low sun and moon, beams of light are seen in dust and fog, the beams at windows and lamps are weaker, the glare goes out with the last sliver of the sun, and rain and snow fall | Fog that lies in valleys; clouds that throw shadows |
| Surfaces | The colours of land, things and people with their bumps, their shine and their glow; glass, beams of light and painted shadows as the files have them; windows that are bright by day and dark at night; textures that a model file moves, as on flowing liquids; the picture of its surroundings on a polished part whose file names one; signs and glows that turn to the eye. With the enhanced look things and the ground shine where their textures have gloss, and rain makes the ground dark and shiny | Textures that change in rows of pictures; reflections of what really is around on polished floors and metal; stains and signs on walls; each face different from the next; heat that bends what is behind it |
| Water | The level water of a place, near by and far away, [from the files of the game](engine-water-of-the-files.md), with its waves and its colours from light at the shore to dark in the deep; it is clear at the shore; under water the view is short and has the colour of the water; from the medium step of quality on, water bends what lies in it, unless the size of the inner picture is set below 100 percent. The sky is mirrored in it, with the enhanced look also the land and the buildings, and from the medium step on the people too | The last step of a shore without a hard line; pools that an author placed as objects; rings where bodies move and rain falls |
| Plants | [Grass grows where the files of the game say it](engine-plants.md) and gets thinner with the distance; trees are flat pictures that stand in; gusts of wind run through grass and trees. With the enhanced look more grass is seen and farther, and from the medium step of quality on the light of the sun comes through grass and leaves | Trees from their own files, and blades and leaves with a shape |
| Effects | Fire, smoke, steam, sparks and dust where a model of the files has them, with the light and the fog of the place, and small effects at the places that a model marks. The made-up village has no such effects yet. With the enhanced look smoke and mist get thinner where they touch a wall or the ground | Marks of shots and what a hit throws up; smoke that takes the light and the shadow of the place |
| The eye | The colours of each place as the game has them: the warm Mojave, the grey green Capital Wasteland, each room with its own, and with the weather and the hour as they change; the eye that adapts; bloom; night skies and fog without bands; your own brightness, warmth, saturation and contrast; blur of motion, film grain, chromatic aberration, vignette and lens flares, each with a switch that starts off | What a drug, a blow or a scene does to the picture for a time; depth of field, with a switch |
| Far land | [Land, buildings and trees to the horizon](engine-far-land.md), from the files of the game or those that Raul makes | Lit windows at night, and shadows of far hills |
| Ray tracing | nothing | Later, and never needed for a good picture |

## How to use it

Every program that plays a game has the two looks when it draws a picture, and a program without a
picture has none of it. You choose on the page of settings, which the first screen and the pause open; the key acts
only while you play. Two settings choose the picture:

| Setting | Values | Default | A new value counts |
| --- | --- | --- | --- |
| `graphics.style`: what is drawn. `original` is what the files of the game say, and nothing more. `enhanced` is the same place with the additions of the table above | `original`, `enhanced` | `original` | at once |
| `graphics.preset`: how fine it is drawn, and so what it costs | `low`, `medium`, `high`, `ultra` | `high` | at once |
| `input.bind.graphics.toggle-style`: the key that shows the other look | keys and buttons | F8 | at once |

They are on the page of settings of the engine ([engine-settings.md](engine-settings.md)).
[A preview of what each option does](graphics-previews.md) is built, but no program that plays a game shows it yet.

- **Compare the two looks with one key while you play.** It changes no setting, so the next start shows
  the look that you chose.
- **A change of a single effect stays** when you change the look or the quality. An effect that you switch
  on by hand is there with the original look too.
- **The quality** changes more than one thing today: how many cells of the land are shown on each side of
  you (`world.cells-around`): 2, 3, 4 or 6; how far grass is seen and how much of it grows; how fine water is
  drawn and how much fire and smoke there is; and with the enhanced look how sharp textures are at a slant,
  which kind of smooth edges is used, how fine the beams of light in dust and fog are, what the water mirrors,
  whether the light comes through leaves, and the shade in corners (`graphics.ambient-occlusion`: `off` with `low`, `low` with
  `medium` and `high`, `highest` with `ultra`). With `high` the cells of the land are as far as without this setting.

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

- **The original look is always there.** No addition replaces a part of it, and you can roll back to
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

- An original game cannot be played with it yet: the made-up village of the engine's own example is
  what shows this page, and an original game needs its files.
- The upscalers of the makers of graphics cards are not planned for now. The one of the engine is
  there for every card that can do it; on another one the picture keeps its full size.
- A screen with HDR is not used yet.
- The shade in corners takes only from the light around, never from that of a lamp, and glass gets none. A thing that
  stands far before a wall darkens the wall around its outline too. There is no such shade while edges are smoothed by samples or
  while the world is drawn smaller than the window.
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
