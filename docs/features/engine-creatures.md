# Creatures that look as their records say

Summary: a dog, an insect, a robot or a giant of a plugin has the body, the size and the movements of its kind, in the engine.

The record of a creature names a skeleton and the models that lie beside it. The engine reads them, puts them together and moves them by the
files of their own folder. Whatever comes from a template or from a levelled list is worked out as for [people](engine-people.md). It does so
for every plugin, so an original game and a made-up world go the same way.

## State

Built, and tried with the data files of both games, alone and joined by Tale of Two Wastelands.

- **What the files give** (`[observed]`, counted on 27 December 2026 with [the count of the real files](game-data-lane.md)): in New Vegas
  2,107 of 2,235 creatures have every model, bone and movement that their records name. 60 of the others have no skeleton, 67 name a model
  that no archive has, and one names no model. In Fallout 3 it is 864 of 894. There 26 have no skeleton, and 4 have no movement to stand, of
  which one names no model either. Every one of the 3,739 and 4,398 creatures that a plugin puts somewhere has a body. In Tale of Two
  Wastelands it is 2,770 of 2,844. There 69 have no skeleton, and 5 others lack a movement to stand or a model.
- **What was looked at**: one creature of each kind, 66 of Tale of Two Wastelands, 53 of New Vegas and 36 of Fallout 3, drawn by the example
  below, and some places in [the town walk](engine-town-walk.md). They have their bodies, sizes and textures and stand as their movements say.
  5 kinds of Fallout 3 that are still in the files of New Vegas have no texture there: 4 are magenta, and of one the helmet is. None of the
  5 stands anywhere in New Vegas, and Tale of Two Wastelands brings their textures.
- **What is a guess**: what the size in a record and the marks of a template do, and that the head of a creature stays as its movement has it.
  The claims tagged `[hypothesis]` in [the spec](../../specs/actors/looks-of-a-creature.md) are the list, and one request for an observation
  waits for somebody who runs the game.

## How to use it

There is nothing to switch on. A creature that is near in a world that the engine plays is shown like this. To begin a world, see
[a first walk](engine-first-walk.md).

To see one creature of each kind of your own game beside each other, without a world around them:

```sh
cd engine
mise exec -- cargo run -p nvengine-app --example people_of_a_game -- <folder of the game> <folder for pictures> creatures
```

Instead of `creatures` the example takes FormIDs, of people and of creatures. `--mods <folder>` puts the folder of a mod over the game, such as
the one that Tale of Two Wastelands was installed to. Pictures of a game are for you alone and never go into this
repository.

## What happens

- **The body** is every model that the record lists. A part without bones hangs from the bone that its file names, such as the gun of a robot.
- **The size** in the record makes the whole creature larger or smaller.
- **A creature stands** by the movement beside its skeleton, turned as its plugin has it. People turn to whoever comes near, and creatures do
  not: a gun on a wall would turn away from it.
- **It walks and runs** when the simulation moves it, by the files of its folder. One that has only a run walks by that, and one that has neither
  keeps standing.
- **A template** gives the body, the size, or both, as the marks of the record say. A list of creatures gives one of its entries, and always the
  same one for the same creature.
- **A creature without a skeleton** is a plain figure of two parts, as somebody without a race is.
- **A model that a record names and that has no file** is left out when others of the creature are there, and the run log names it. When none is
  there, a magenta cube stands in its place.

## Limits and known faults

- No creature does anything yet: none walks around, fights or is afraid.
- The files for turning, for being hurt and for attacks are not used.
- Nothing that a creature carries is seen.
- A creature that has not walked yet stands at the height that its plugin gives, and that is now and then a hand above the ground.
  It comes down with its first step.
- Smoke and sprays of a creature are not seen: 9 models of New Vegas and 3 of Fallout 3 have some.
- Hot air, such as that under the jets of a robot, shows nothing. Nothing moves the view behind it yet.
- Fur, skin and eyes are lit like a wall. The light that goes through them is #613.

## Where it lives

- What the records say: [`nvsim-actors`](../../crates/nvsim-actors/), `src/forms/looks/creature.rs`.
- From there to the files: [`nvengine-actors`](../../engine/crates/nvengine-actors/), `src/looks/`.
- The picture: [`nvengine-render-wgpu`](../../engine/crates/nvengine-render-wgpu/), `src/figures.rs`, as for people.
- Rows of the catalogue: `animation.bodies.creatures` and `actors_ai.character.creatures`.
