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

An app adds one line to `EnginePlugins`: `.add_group(ActorPlugins)`. It needs a game that has the people of `nvsim-actors`; see [Open](#open).

## What a player can do

| Action | Keys and mouse | Controller |
| --- | --- | --- |
| Walk ahead and back, to the sides | W and S, D and A | Left stick |
| Run, for as long as it is held | Left Shift | Press the left stick |
| Jump | Space | The lower button |
| Look | Mouse | Right stick |

The player can give every action other keys, like all actions of [nvengine-input](../nvengine-input). Two keys at once walk between both directions and no faster. A stick that is half way out walks at half the speed, and turns the view at a quarter of it, so that a small push aims finely.

| Setting | Is | At first |
| --- | --- | --- |
| `view.mouse-speed` | How far the view turns for one step that the mouse counts, in thousandths of a degree | 60 |
| `view.stick-speed` | How fast the view turns when the stick is all the way out, in degrees per second | 180 |
| `view.inverted` | Whether up is down, for the mouse and the stick | off |
| `view.field-of-view` | The angle between the lower and the upper edge of the picture, in degrees | 60 |
| `view.height-of-eyes` | How high the eyes are above the ground, in centimetres | 165 |

All of them count at once. They change the picture and what the player tells their body; no setting here changes the simulation.

All numbers are choices of this engine. Three of them stand in for one of the original game that nobody has measured:

| Number | Claim | Waits for |
| --- | --- | --- |
| 165 cm | The eyes of a standing player are about as high in the original. `[hypothesis]` | An observation of the height of a thing that is seen level with the horizon |
| 60 degrees | The original shows about as much from the lower to the upper edge. `[hypothesis]` | An observation of how large a thing of known size is in the picture |
| 40 % | Somebody who walks has about this share of the speed of somebody who runs. `[hypothesis]` | The observation of the speeds of a body, B2 of the first playable stretch |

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

## What a drawing needs

Nothing draws a `Figure` yet: every mesh of a `SceneFrame` is a file. This is what the change needs that draws it:

1. **In [nvengine-render](../nvengine-render)**, because that crate cannot depend on this one: `Shape` moves there, and beside it come a state and a resource.

   ```rust
   pub struct ShapeState {
       pub shape: Arc<Shape>,
       pub place: Vec3,
       pub rotation: Quat,
   }

   /// Who has shapes writes them before the stage `Present`, as with `CameraState`.
   pub struct Shapes(pub BTreeMap<(InstanceId, u8), ShapeState>);
   ```

2. **`SceneFrame`** gets the field `shapes: Tracked<(InstanceId, u8), ShapeState>`, also in `all_new`. `SceneBuilder` calls `begin`, sets what is in `Shapes` and removes the rest. Both states are the one of this frame, because a `Figure` stands between its two ticks already. Whoever is not near is left out there, as with the meshes. Two states with one shape are compared by `Arc::ptr_eq` and not point by point.
3. **`DigestBackend`** takes in the place and the rotation with the steps that it has for them, and the points, normals and triangles of each shape once.
4. **This crate** keeps the two shapes of `FigureShapes` as `Arc`s, and writes `Shapes` from every `Figure` with the `FormId` of its `Person`: 0 is the body and 1 the head.
5. **[nvengine-render-wgpu](../nvengine-render-wgpu)** makes one `Mesh` of triangles for each `Arc<Shape>`. The points, normals and numbers go in as they are: metres, Y up, -Z ahead, counterclockwise from outside. It gets one plain material, and each part its `Transform`.

A skin takes the place of a figure without a change of `PersonMirror`: `FigurePlugin` then leaves out who has one.

## Open

- **`nvsim-game` has no people yet.** Following the rows of a store that is not there is a fault, so `ActorPlugins` joins `EnginePlugins` with the change that joins `nvsim-actors` to the game.
- **Nobody is steered yet.** `WishCommand` gives no command until `nvsim-game` has the one of `nvsim-actors`. Then its default becomes this, and nothing else changes:

  ```rust
  |Wish { direction, share, look, jump }| {
      let (walk, around, up) = (Walk { direction, share }, look.around(), look.up());
      Some(ActorCommand::from(steer::Command { walk, around, up, jump }).into())
  }
  ```

- **Something that turns the player**, such as a door or a script, does not turn the view: only a new body does. The row says where the body looks and not who turned it, so it needs an answer from the simulation.
- **Another game that stands at exactly the tick of the last one**, such as a new game after one that never ran, is not noticed before its first rows. The wishes of that one frame are still made with the look of the last game.
- **The space of the camera.** When a scene says in which space it is seen, `see` in `src/own.rs` takes that of the own body.
- No collisions, no guess of where the own body will be, no view from behind, and no own body in the picture.
