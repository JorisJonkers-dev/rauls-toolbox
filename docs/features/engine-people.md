# People who look as their records say

Summary: a person of a plugin has the face, the hair, the eyes, the clothes and the height of the records, in the engine.

A person of a game is not one file. The record of the person names a race, a hair, a colour, eyes, a face of 130 numbers and what they
carry, and each of these names files. The engine now reads all of it and puts the person together. It does so for every plugin, so an
original game and a made-up world go the same way.

## State

Built, and tried with the data files of both games.

- **What the files give** (`[observed]`, counted on 27 December 2026 with [the count of the real files](game-data-lane.md)): in New Vegas 4,213
  of 4,220 people have every model, texture and movement that their records name. The other 7 wear clothes of two add-ons that ask for a
  bone the skeleton does not have. In Fallout 3 it is all 2,719.
- **What was looked at**: eight people of each game, drawn side by side by the example below.
- **What is a guess**: how the colour of a face is laid on the skin, which of two garments is worn, which of the files for movements belong
  to whom, and what the corners of a hair store. The claims tagged `[hypothesis]` in
  [the spec](../../specs/actors/looks-of-a-person.md) are the list, and four requests for observations wait for somebody who runs the
  game.

## How to use it

There is nothing to switch on. Whoever is near in a world that the engine plays is shown like this. To begin a world, see
[a first walk](engine-first-walk.md).

To see people of your own game beside each other, without a world around them:

```sh
cd engine
mise exec -- cargo run -p nvengine-app --example people_of_a_game -- <folder with plugins> <folder for pictures> [FormIDs]
```

Pictures of a game are for you alone and never go into this repository.

A program that wants somebody to look otherwise puts their files into `FilesOfPeople::own`, and those come first.

## What happens

- **The body** comes from the race, for each sex. Clothes that cover a place take the part of the body there away.
- **Of two garments for one place** the better one is worn: first the one that holds more off, then the one that costs more. What covers the body goes first, so a better
  glove leaves nobody without their suit.
- **The hair** has the colour of the record. Under a hat it has its smaller shape, when its file has one.
- **The face** is the head of the race, and the numbers of the race and of the person move its corners. The same numbers colour the skin,
  on the head, on the body and where clothes show skin.
- **Hats and glasses** have the shape of the head below them, when their file has one.
- **People walk and run** by the movements for men, women or children, and stand by one for all.
- **A template** gives what the marks of the record say: the looks, the things, or both.
- **A list of clothes** gives each person one of its entries, and always the same one.
- **Somebody without a race** is a plain figure of two parts.
- **A file that a record names and that is missing** is a magenta cube, and the run log names it.

## Limits and known faults

- What is taken from a person, or given to them, does not change their clothes while the game runs.
- Everybody has the width of the skeleton. The weight in the record does nothing, and neither does the length of the hair.
- Creatures have no looks yet. Each is a plain figure of two parts.
- Nobody holds a weapon, and faces do not move: no lips, no moods, no eyes that look around.
- Skin and hair are lit like a wall. The light that goes through them is #613. Where a record gives a part another texture,
  its bumps and its shine stay those of the file.
- Nobody loses a limb yet. The pieces of a model that close a body then are left out.

## Where it lives

- What the records say: [`nvsim-actors`](../../crates/nvsim-actors/), `src/forms/looks/`.
- From there to the files: [`nvengine-actors`](../../engine/crates/nvengine-actors/), `src/looks/`.
- The face: [`nvengine-assets`](../../engine/crates/nvengine-assets/), `src/face.rs`, with the reader of
  [`nvdata-face`](../../crates/nvdata-face/).
- The picture: [`nvengine-render-wgpu`](../../engine/crates/nvengine-render-wgpu/), `src/figures.rs`.
- Rows of the catalogue: `animation.bodies.clothes`, `animation.bodies.faces`, `animation.bodies.hair_and_eyes` and
  `animation.bodies.body_size`.
