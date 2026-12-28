# Who dies falls limp

Summary: a person or a creature without health falls down as a limp body, with the weight and the joints of their skeleton file, and comes to rest.

Whoever has no health left does not stand there any longer, and no animation of a death is played. The body falls by its own weight
over the ground, the steps and the walls that are there, bends only where the joints of its skeleton bend, and lies still after some
seconds. Whoever plays together sees the same body at the same place, and a save keeps it.

## State

Built, for people of made-up worlds and of the games. How it works and what was chosen is in
[the design](../design/bodies-that-fall.md), and what the files say in [the spec of the joints](../../specs/nif/joints.md).

## How to use it

There is nothing to switch on. The game lets somebody fall when the last of their health is gone.

There is no weapon to do that with yet, so the two walks have a key. Look at somebody up to forty metres away and press **K**: they
are pushed the way you look, and fall.

```sh
cd engine
mise exec -- cargo run -p nvengine-app --example first_walk
```

Two programs write a fall as a row of six pictures beside each other: the last moment on their feet, four on the way, and where
they lie.

```sh
cd engine
# A person and a hound of the made-up village.
mise exec -- cargo run -p nvengine-app --example first_walk -- --falls <folder for the pictures>
# People of your own game. Without numbers it takes eight different ones.
mise exec -- cargo run -p nvengine-app --example people_of_a_game -- <folder with plugins> <folder for the pictures> --fall [FormIDs]
```

Pictures of a game are for you alone and never go into this repository.

## What happens

- **The fall begins with what is seen.** The bones go from the pose of the animation into the fall within a third of a second, with
  the speed that the body had.
- **Whoever sits or lies falls out of that pose**, from the height of the chair or the bed, and does not stand up first.
  Thighs are a little in a seat then. The chair holds them there and never pushes them out.
- **A push** moves the part that was hit most, and all of the body a little. A second push wakes somebody who lies.
- **It comes to rest by itself**, a person after about three seconds, on a slope too. Nothing stops it in the middle of a movement.
  The longer it has something under it, the more counts as lying, so a hand that trembles comes to an end.
- **Nothing is flung by its own joints.** What puts a bent body right gives it no speed that the fall did not have.
- **A body that lies costs nothing.** Once a second it is looked at whether something still holds it, and it falls on when not.

## Limits and known faults

- Nobody stands up again, and nobody can be dragged.
- Bodies fall through each other, and people walk through them.
- Creatures have no looks yet (see [people](engine-people.md)), so only made-up ones fall.
- A player who dies does not fall yet: what they see then belongs to a menu that is not there.
- No blood and no wounds.
- What the original does with somebody who dies on a chair is a `[hypothesis]`, asked for in
  [furniture-of-the-dead](../../specs/observations/furniture-of-the-dead.md).
- Pushes are as strong as physics says. The original games throw people further (`[hypothesis]`, asked for in
  [push-of-a-death](../../specs/observations/push-of-a-death.md)); one number of the simulation, `Rules::pushes`, can do that here.
- Whoever has a skeleton without bodies falls over in one stiff piece.
- Whoever has a skeleton that weighs nothing in its file does not fall, because nothing can move it. They keep their place.
- Bodies stay forever. The original clears them away with the cell, and cells are not reset here yet.

## Where it lives

- The bodies and the joints in the file: [`nvdata-nif`](../../crates/nvdata-nif/), `src/joints/`.
- The fall: [`nvsim-physics`](../../crates/nvsim-physics/), `src/limp/`, with the command `fall` and the events `fell`, `rests` and `stays`.
- Who falls when: [`nvsim-game`](../../crates/nvsim-game/), `src/domains/physics.rs` and `src/skeletons.rs`.
- The picture: [`nvengine-actors`](../../engine/crates/nvengine-actors/), `src/limp/`.
- The key: [`nvengine-app`](../../engine/crates/nvengine-app/), `src/beside/let_fall.rs`.
