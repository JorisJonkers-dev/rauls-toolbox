# What swings in the wind

Summary: which flags, signs, ropes and plants the wind moves, and a small text file with which a player or a mod says it for a model.

The engine looks at each model and decides whether the wind moves it: a flag waves, a sign on a hinge swings, a bush bends. Many
models say too little of themselves, and some look like something else. For those a player or a mod writes a file with marks. A mark
says how one model moves, or that it stays still.

## State

Partly built. The rule, the reader and the writer of such files, and the order of several files are there and have tests with
made-up models. **Nothing moves in the picture yet**, and the engine reads no such file yet. Both come with the package that draws
cloth, hanging things and ropes (#691), which also says into which folder of a mod the file goes.

The rule is a guess that was set right by counting: it was run over every model of New Vegas and Fallout 3, and
[the counts](../../specs/observations/wind-model-counts.md) changed it. It finds nearly all trees and bushes. Of cloth it finds
few models, because most files do not say that they have any, and it still takes a few papered walls for one. No page says which
models should swing, so nobody can say how often it is right.

## How to use it

Write a text file that ends in `.toml`, such as this one:

```toml
# What swings in the wind, for a made-up mod.
version = 1

# A cloth on a pole. Only the part with this name waves.
[[model]]
file = "clutter/made-up/banner.nif"
moves = "cloth"            # cloth, hanging, line, bush, tree or still
fastened = "left"          # top, left, right, bottom or corners
stiff = 0.3                # 0 is silk, 1 is a board
parts = ["Sheet"]

# A lamp that swings about the hook in the ceiling.
[[model]]
file = "clutter/made-up/lamp.nif"
moves = "hanging"
fastened = [0.0, 0.0, 128.0]

# A rope between two houses. It is always held at its two ends.
[[model]]
file = "clutter/made-up/rope.nif"
moves = "line"

# A curtain of iron, which the engine took for one of cloth.
[[model]]
file = "clutter/made-up/iron-curtain.nif"
moves = "still"
```

The file is [in the repository](../../crates/nvsim-scenery/src/moving/example.toml) too, and a test reads it.

`version = 1` stands first. Behind it each model has an entry:

| Key | Needed | Says |
| --- | --- | --- |
| `file` | yes | The model, by its path below the folder `meshes`. Write `/` between the folders. Large and small letters are the same |
| `moves` | yes | How it moves, by a word of the next table |
| `fastened` | no | Where it is held |
| `stiff` | no | How stiff it is, from 0 to 1. Without it 0.3 |
| `parts` | no | The names of the parts, or of the nodes above them, that move. A program that shows models, such as NifSkope, shows these names |

| `moves` | Is for | How it moves | `fastened` can be |
| --- | --- | --- | --- |
| `cloth` | Flags, banners, curtains, awnings, washing | A wave runs from the fastened edge to the free one | `top`, `left`, `right`, `bottom`, `corners` |
| `hanging` | Signs, lamps, chimes | It swings about the place from which it hangs | `top`, or a place |
| `line` | Ropes and cables | It sways in its middle | `ends`, and nothing else |
| `bush` | Leaves near the ground | It bends from its foot, and the leaves flutter | `bottom`, or `top` for what hangs down |
| `tree` | Trees | The trunk sways, the branches follow | `bottom`, or `top` |
| `still` | What the engine moves by mistake | The wind does not move it | |

- **Left and right** are the two ends of the longer side of the model, along X or Y. Left is where the numbers are smaller.
- **A place** is three numbers, X, Y and Z, in the space and the units of the model.
- What you leave out the engine takes from the model: a cloth is held where the rest of the model touches it, a sign hangs from
  its joints, and of a flag on a pole only the sheet waves.

## What happens

**Without a mark** the first of these signs counts:

1. The model has a movement of its own. That one plays, and the wind leaves it alone.
2. A grass or a tree record names it.
3. A thin solid part of it is of cloth, and a sheet of about that size hangs there. A chair, a carpet and a shirt on the ground
   stay still, and so do the walls beside a carpet.
4. A part hangs from a joint. A door turns about an upright line and stays still, and so do a drawer and a weather vane.
5. Its solid is in the layer of the trees, and it stands. A dead tree sways too, and a stump and a fallen tree do not.
6. Most of it is cut out of a texture, as leaves are, and a word for a plant (tree, bush, grass, leaf, fern and so on) is in the
   name of the model, of its folders or of a part. With wood in its solid it is a tree, and else a bush. A thing of iron or stone, one
   flat card, and what lies low or loose on the ground stay still.
7. A word such as flag, curtain, chime or rope is in the name of the model or of a part, and the shape fits.

**A mark counts more than all of them.** One for a model with a movement of its own takes the place of that movement. With `still`
the movement in the file plays on.

**Several files** are stacked in the order of the mods. When two name the same model, the one of the later mod counts as a whole:
nothing of the earlier one is mixed in. When the later mod is taken away, the earlier one counts again. The answer for a model
says which file it comes from and which files lost.

**When something is wrong**, the message has the number of the line and says what to write there:

- An entry without a model, or with a movement that does not exist, does not count. The rest of the file does.
- An unknown key or a wrong value costs only itself, and the rest of its entry counts.
- Two entries for one model in one file: the later one counts.
- A file that is no TOML or has another version is not read at all. Other files are not touched by that.
- When none of the names in `parts` is in the model, it stays still, and the reason says so. This happens when another mod brings
  another model with the same path.

A `\` begins a special sign in TOML, so `"clutter\banner.nif"` is an error. Write `/`.

## Limits and known faults

- Leaves of a model without a word for a plant in any name stay still. The reason says so, and a mark puts it right.
- A tent stays still, but for loose sheets at its windows and its door. So does washing on a line of wood.
- Cables and wires that hang in a bow or have a solid of metal stay still.
- One entry says one thing of one model. A model with a flag and a lamp can have only one of the two moved by a mark.
- A name in `parts` that the model does not have is not said when another one of them is there.
- Grass has its own records, so there is no word for it here.
- Tree files of the older kind (`.spt`) are not looked at. A mark for one is read, and nothing uses it yet.

## Where it lives

- The rule and the files with marks: [`nvsim-scenery`](../../crates/nvsim-scenery/README.md), in the folder `src/moving/`.
- What the model says of its solids and joints: [`nvdata-nif`](../../crates/nvdata-nif/README.md) and
  [its spec](../../specs/nif/solid-shapes.md).
- The counts over the files of a player: [the report on game files](game-data-lane.md).
