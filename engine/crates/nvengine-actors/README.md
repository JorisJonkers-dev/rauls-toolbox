# nvengine-actors

People in the picture, and the player who sees through the eyes of their own body: how a person moves between two ticks, where the camera is, and what the player can do with their body.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md).

| Item | Is |
| --- | --- |
| `ActorPlugins` | The one plugin group of this crate |
| `Person`, `PlayedBy`, `LooksUp` | A person of the simulation: the reference that is their body, who plays them, and how far up they look. The `Transform` beside them is where the feet are in this frame and how the body is turned. |
| `PersonMirror` | Shows the rows of [nvsim-actors](../../../crates/nvsim-actors) |
| `Figure`, `FigureShapes`, `Shape` | A plain figure for everybody who has no skin: the shapes of its two parts as points and triangles, and where they are in this frame |
| `Me` | Resource: the number of the player whose picture this is |
| `OwnBody` | Resource: which body is theirs, and where they look |
| `Wish`, `Wishes` | What the player wants their body to do in one tick, and all of this frame |
| `WishCommand` | Resource: how a `Wish` becomes a command |

An app adds one line to `EnginePlugins`: `.add_group(ActorPlugins)`.

## Where people are

Every person has an entity that this crate makes from their row alone. It stands and looks between the last two rows, the shorter way around.

- **Somebody who was put elsewhere is there at once.** A place that is more than two metres further than the body can have run in the longest tick was not walked to: that was a door, a script or a load. Nobody is seen between the two places.
- **A person whose reference is in no cell that is shown** has an entity all the same, and is where the row says. This crate does not look for the reference, so it does not matter which of the two comes first. Whoever draws leaves out what is not near.
- **The body of a person is a reference and has a row there too.** `nvengine-world` makes an entity for that row. `MirrorIndices` gives that one, and never the one of the person: `PersonMirror` is a second mirror for the same forms (`IN_INDEX` is false).
- **One reference cannot have two rows here.** The store in the simulation has one row for each form. Two people with the number of one player can only come from a fault. Then the one that was the player's body stays it, and without one it is the lowest id, so every machine takes the same one.
- **Somebody who leaves in the tick in which they came**, or in a later tick of the same frame, never gets an entity.
- **Somebody who comes back** is a new entity and is there at once. Nothing glides from where they stood before.

## The own eyes

The body that has the number in `Me` is the player's own. It has no `Figure`, because nobody sees their own body yet.

**Where the player looks is known at once.** The mouse turns the view in the frame in which it moves. The simulation is not asked, and a row that comes back does not turn the view. **Where the body is comes from the simulation**, between its last two ticks like everybody else. So looking is never late, and walking is late by at most one tick.

**The look in a wish is the one the player saw:**

- A frame without a tick turns the view and makes no wish. The next tick gets everything that was turned since the last one.
- A frame with several ticks heard of the devices once, before all of them. So the way of the mouse is in the wish of the first one, and the others have the same look.
- A stick does not say how far to turn but how fast. It is asked once for each tick, and every tick turns the view, also when one frame has several. The picture turns on with that speed until the next tick, and the wish of that tick has exactly the view that the picture came to. So a stick begins and ends to turn at most one tick after the hand; the mouse never waits.

The view is counted in whole numbers, 65,536 for each step of a `Look`, so nothing of a slow mouse is lost.

**The eyes are soft where the body is not.** These rules are in `src/eyes.rs`, are of the picture only, and need no Bevy:

- What the body goes by its velocity, the eyes go with it at once: walking, a hill, a jump, a fall.
- What it goes without a velocity is a step of a stair or a repair that the host sent. The eyes stay where they were and come after it. They have made up half of it after a ninth of a second, and 19 parts of 20 after a third.
- When the feet reach the ground after a fall, the eyes go down a little further and come back, by thirty centimetres at most.
- Somebody who was put elsewhere sees that place at once. The same goes for repairs that add up to more than two metres.

All of it follows from the rows and from how far the frame is between two ticks, so the frame rate changes nothing.

**Without an own body** the camera stays where it is, nothing that the player does is kept, and there are no wishes. That is so before the player has joined, after they left, and between a load and the first picture of it. When a body comes, the player looks where it looks.

## From the keys to the simulation

Between the stages `Input` and `Step`, the player gets one `Wish` for each tick that the frame will make, also when they do nothing. It has the numbers of the command `steer` of `nvsim-actors`: a direction as seen from the body, a share of the full speed, the look, and whether to jump. A jump is in one wish, also when the key was let go before the tick.

- **Nobody else reads devices.** The actions are declared as `told`, and `nvengine-input` says what happened to them and where they stand with each tick. This crate sends with its `send`, and changes no state of the simulation in any other way.
- **A menu that opens ends the walk with the next tick.** The wishes go on and say that the player stands. A jump that no tick has got yet is forgotten. A key that is held across the menu does nothing until it is pressed again; that is the rule of `nvengine-input` for every action.
- **The same input for the same ticks gives the same wishes**, on every system and whatever the frame rate is. Everything between the actions and the wish is whole numbers. Which tick gets what a device told is a rule of `nvengine-input`: what was heard in a frame counts for its first tick. A recording that is played again has to begin when the player has a body that looks where it did.
