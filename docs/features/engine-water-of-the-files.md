# The water of your game files in the engine

Summary: lakes, rivers and ponds are where your game files put them, at their height and with their own colours, waves and mirror.

The plugins of a game say for each piece of land whether it has water, how high that stands and of which kind it is. The engine reads
this and shows it, for the original games and for the land and the water of mods. How water looks and what it costs is on the page
[water in the engine](engine-water.md).

## State

Partly built. Every program that plays a game with the engine has it: it is in `nvengine_app::play`. An original game cannot be played
with it yet, so it was tried with programs that only draw. Level water is there, near by and far away. Pools, falling water and
streams on a slope that an author placed as a model are not.

## How to use it

There is nothing to switch on. The two [settings](engine-water.md#how-to-use-it) for water, "Water reflections" and "Water quality",
hold for this water too. What you see in the water is the sky, and with the style [Enhanced](graphics.md) the land, the houses and
the people as well.

To count the water of your own games, run the [real-file lane](game-data-lane.md). The table "The start of the game" of its report
says how many cells have water, of how many kinds, and which numbers of those kinds the engine does not use.

## What happens

- **A lake ends at its shore.** All water of a world is there as far as you can see, and not only around you.
- **Water below dry land is left out.** Nearly every piece of land in both games is marked as having water, also in the desert. Only
  where it stands higher than the ground is there something to see, and only that costs time.
- **A room has water only when its record says how high it stands.**
- **The kind of water decides the look**: its colours, how clear it is, how much it mirrors and with which colour that is mixed, how
  long and how fast its waves are, and the fog when you are in it. A mod that changes them needs no change.
- **A damaged number does no harm.** The usual one takes its place.
- **Nothing is worked out while you stand still.** When you go to the next piece of land, the new ones around you are looked at.

## Limits and known faults

- A pond that was placed as a model is missing. In New Vegas those are 102, some of them known springs, and 259 in Fallout 3.
- The far land is not drawn yet. So a lake goes on behind the last land that you see, and between two of its arms the sky is seen
  where land should be. Far water is there only when it goes on from water near you, at the same height. A pond in the hills would
  hang in the air. It comes when you go nearer.
- No script can raise or lower the water, and nobody swims in it.
- What some numbers of a kind of water mean is a guess from their names and their sizes: the height, the length and the speed of the
  waves, and how much is mirrored between straight down and along the water. [The specification](../../specs/records/water.md) names
  each guess and what would show that it is wrong.

## Where it lives

- Where water is: [`nvsim-world`](../../crates/nvsim-world/), in `src/water/`.
- How a kind looks: [`nvsim-scenery`](../../crates/nvsim-scenery/), in `src/water/`.
- On its way into the picture: [`nvengine-places`](../../engine/crates/nvengine-places/README.md#the-water).
- What the files say: [water.md](../../specs/records/water.md), and what was counted in both games:
  [water-of-the-files.md](../../specs/observations/water-of-the-files.md).
- Design: [original-places.md](../design/original-places.md).
