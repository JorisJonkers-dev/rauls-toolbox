# Settings and keys of the engine

Summary: change what the new engine lets you choose, and which key does what; it keeps your choices in `engine-settings.toml`.

The new engine has its own settings. They are not the options of the original game
([game-settings.md](game-settings.md)) and not the settings of Raul (`raul config`). Every setting has a name, a default
and a sentence that says what it does. Which key or button does an action is a setting too.

## State

Partly built. The engine knows its settings, the keyboard, the mouse and controllers, and it reads and writes the file.
Missing: a program that plays a game with it, a page to change the settings, and nearly all actions, because each comes
with the part of the game that needs it. So there is nothing here yet that you can use.

## How to use it

The file is text, so you can write it with any editor while the engine does not run. It holds only what you chose:

```toml
schema_version = 1
"input.bind.menu.confirm" = "key:Space pad:South"
"loop.most-ticks-per-frame" = 3
```

The first line with a name lets the space bar and the lower button of a controller confirm in a menu. The next one lets a
slow computer catch up on at most three steps of the game between two pictures.

A setting for keys is a list with spaces between them. Each begins with the device: `key:` for the keyboard, `mouse:`, or
`pad:` for a controller. A key has the name of its place on the keyboard, so `key:KeyQ` is the same place whatever is
printed on it. An empty text means that no key does the action.

The settings that are there now:

| Setting | Values | Default | A new value counts |
| --- | --- | --- | --- |
| `loop.ticks-per-second`: how often the game works out what happens in a second | 20 to 240 | 60 | after you save and load; it is saved with the game and not in this file |
| `loop.most-ticks-per-frame`: how many of those steps it may catch up on between two pictures | 1 to 60 | 5 | at once |
| `window.v-sync`, "V-Sync" on the page Display: whether every picture waits for the screen, so that none is cut in two and there are no more of them than the screen can show. When it is off there is no limit: the engine makes as many pictures as the machine can, and the screen shows the newest one | on or off | on | at once |
| `world.cells-around`: how many cells of the ground, and the things on it, are shown on each side of the camera | 1 to 16 | 4 | at once |
| `graphics.light-distance`: how many metres away lamps still light what is around them. A lamp gets darker on the last part of the way and never goes out at once. With 0 every lamp gives light | 0 to 500 | 0 | at once |
| `graphics.lamp-shadows`: whether the light of a lamp ends on walls, floors and large things, so that it no longer shines into the next room. People, things that can be pushed or carried, glass, water and fences do not stop it, and neither does what is smaller than two metres and holds the lamp. The shadow of something thin, such as a shelf, is wide and weak, and along all of it equally dark. Light goes a little way into a wall or a ceiling, because windows and beams often lie deeper than its solid shape. A lamp whose light gets to hardly any floor on its own side of a wall goes on shining through it: `[hypothesis]`, it was put there for the other side. That light goes through everything in the original game is a `[hypothesis]` too | on or off | off, and on in the style Enhanced | at once |
| `graphics.specular`: whether things and people shine where their textures have gloss: light makes spots on what is polished or wet | on or off | off, and on in the style Enhanced | at once |
| `graphics.terrain-specular`: whether the ground shines where its textures have gloss. In the original game it is dull | on or off | off, and on in the style Enhanced | at once |
| `graphics.natural-shading`: whether in the light of a weather or of a room of the game a side that the sun or a lamp only grazes is as light as in the real world. Without it such a side is darker | on or off | off, and on in the style Enhanced | at once |
| `graphics.soft-light-under-clouds`, "Soft light under clouds": whether under a grey sky up to half of the sunlight is taken and most of that comes from the whole sky, so that small shadows are soft and weak. The ground is a little darker, and what is under a roof gets no lighter. In a fine weather with clouds it does little. Without it things throw the same hard shadow under a grey sky as under a blue one | on or off | off, and on in the style Enhanced | at once |
| `graphics.rain-and-snow`, "Rain and snow": whether [drops and flakes fall](engine-sky.md#rain-snow-and-lightning) in a weather with rain or snow, and the wind drives them. Under a roof it is dry | on or off | off, and on in the style Enhanced | at once |
| `graphics.wet-surfaces`, "Wet ground": whether [rain makes the ground and things darker, and they shine](engine-sky.md#rain-snow-and-lightning), with water in the hollows. They get wet and dry slowly, and under a roof they stay dry | on or off | off, and on in the style Enhanced | at once |
| `graphics.colour-filter`, "Colour filter": how strong the tint is that the game gives to a place, such as the orange of the Mojave and the green of the Capital Wasteland. 100 is as in the game. With 0 there is no tint, and the other colours of the place stay | 0 to 100 | 100 | at once |
| `graphics.lights-keep-colour`, "Fire and lamps keep their colour": whether what shines by itself keeps its own colour where the game takes the colours out of a place, such as a fire at night in the Capital Wasteland, and before a bright sky, and whether its light on the ground does. Everything else looks as before | on or off | off, and on in the style Enhanced | at once |
| `graphics.god-rays`, "God rays": how strong the rays are around a low sun or moon behind a hill, a roof or a tree, and the beams of light at windows and lamps. 0 switches both off. In the style Original the beams at windows and lamps stay as the game has them, whatever this says. The rays around the sun need `sky.real` | 0 to 100 | 0, and 60 in the style Enhanced | at once |
| `graphics.soft-particles`, "Soft particles": whether smoke, mist and dust get thinner where they touch a wall or the ground. In the original game they end there in a hard line | on or off | off, and on in the style Enhanced | at once |
| `far.land`: how many cells away the finest land of the far view is seen. Each coarser one is seen twice as far | 1 to 32 | 8 | at once |
| `far.things`, `far.trees`: how many cells away far things and far trees are seen. Things that are marked for it are seen three times as far | 0 to 128 | 20 for things, 24 for trees | at once |
| `far.memory`: the most memory of the graphics card for the far view, in megabytes | 32 to 4096 | 350 | at once |
| `sky.real`: whether the sky is [the real one](engine-sky.md) or [that of the original game](engine-sky.md#the-sky-of-the-original-game) | on or off | on | at once |
| `sky.place`: from where the real sky is seen. `game` is where the game is set | `game`, `las-vegas`, `washington` | `game` | at once |
| `sky.sun-size`, `sky.moon-size`: how many times their real size the sun and the moon are drawn | 1 to 10 | 5 | at once |
| `sky.stars`, `sky.milky-way`: how strong the stars and the Milky Way are, in percent | 0 to 400, 0 to 300 | 200, 100 | at once |
| `input.bind.menu.preview`, `input.bind.menu.apply`: the keys that show [the preview of a graphics option](graphics-previews.md) on the whole screen, and that keep the options that you try | keys and buttons | F and E; on a controller the upper button and Select | at once |
| `input.bind.menu.confirm`, `back`, `up`, `down`, `left`, `right`, `next`, `previous` | keys and buttons | Enter, Escape, the arrows, Page Down and Page Up; on a controller the lower and the right button, the directions and the left stick, and the shoulder buttons | at once |

## What happens

- **One key, one action.** A key can do one thing while you play and another in a menu, but never two at a time. While the
  engine runs, a key that another action has now is refused, also when it has it by default, and you hear which one that is.
  Take the key from that one first.
- **In the file, your choice comes before a default**, also before that of a mod. The action whose default is taken goes
  without a key until you give it one, and the run log says so. When you wrote the same key for two actions, the first in
  the order of their names gets it.
- **A key that you hold when a menu opens or closes does nothing** until you let it go and press it again. So the key that
  opened the menu does not press anything in it.
- **The file is written after each change**, whole or not at all. Comments that you wrote into it are not kept. A name that
  the engine does not know stays in the file, because it can be of a mod that is not there now. So does a value that does
  not fit; the default counts then, and the run log says why.
- **A damaged file** stops nothing. The engine starts with the defaults, and keeps the damaged file as
  `engine-settings.toml.damaged` when you change something.
- **A file of a newer engine** is not read and not replaced. What you change then holds until the engine ends.

## Limits and known faults

- The far view is read from the files of the game and is not drawn yet, so the settings that begin with `far.` change nothing
  that you see.
- The wheel of the mouse, typed text, and settings for how fast a stick or the mouse moves something are not there yet.
- A direction that you hold makes one step in a menu, and does not repeat it.
- Two controllers count as one.
- A stick that is held when a menu closes has to roll back to the middle once before it counts.

## Where it lives

- Crates: [`nvengine-settings`](../../engine/crates/nvengine-settings/README.md),
  [`nvengine-input`](../../engine/crates/nvengine-input/README.md) and
  [`nvengine-loop`](../../engine/crates/nvengine-loop/README.md) for the two settings of the clock.
- Design: [engine-side.md](../design/engine-side.md#settings).
- Tests: in those crates, and [`nvengine-systest`](../../engine/crates/nvengine-systest/tests/input.rs) for the whole way.
