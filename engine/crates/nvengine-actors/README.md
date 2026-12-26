# nvengine-actors

People in the picture, and the player who sees through the eyes of their own body: how a person moves between two ticks, how they walk, jump and stand, where the camera is, and what the player can do with their body.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md).

| Item | Is |
| --- | --- |
| `ActorPlugins` | The one plugin group of this crate |
| `Person`, `PlayedBy`, `LooksUp` | A person of the simulation: the reference that is their body, who plays them, and how far up they look. The `Transform` beside them is where the feet are in this frame and how the body is turned. |
| `PersonMirror` | Shows the rows of [nvsim-actors](../../../crates/nvsim-actors) |
| `Does`, `Way`, `Moving` | What a person does: they stand, walk, run, jump, are in the air or land. `Moving` is the component that remembers it. |
| `FilesOfPeople`, `PersonFiles`, `MoveFiles` | Resource: which skeleton, animations and models everybody has |
| `Posed`, `Rig` | The pose of a person in this frame, with their files and their skeleton, for whoever draws them |
| `Figure`, `FigureShapes`, `Shape` | A plain figure for everybody who has no skin: the shapes of its two parts as points and triangles, and where they are in this frame |
| `Me` | Resource: the number of the player whose picture this is |
| `OwnBody` | Resource: which body is theirs, and where they look |
| `Wish`, `Wishes` | What the player wants their body to do in one tick, and all of this frame |
| `WishCommand` | Resource: how a `Wish` becomes a command |
| `MoverOf`, `Mover` | Resource: how the simulation would move the player's body now. Only a guest needs it, see [below](#when-the-simulation-answers-late) |

An app adds one line to `EnginePlugins`: `.add_group(ActorPlugins)`. It needs a game that has the people of `nvsim-actors`, see [Open](#open), and the `AssetPlugins` of [nvengine-assets](../nvengine-assets), which load the files of people.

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

## How people move

A pose follows from the rows of a person and from nothing else. There are four steps in `src/pose/`. Each is plain functions that know no entity and no frame, and one system in `run.rs` takes everybody through them.

1. **What somebody does** (`does.rs`) comes from the row of each tick, its events and what they did before. A small gap at every border keeps it from changing to and fro.
2. **Which animation that is** (`files.rs`, `rig.rs`): their own one for it, or the next best one.
3. **Where in it they are** (`playing.rs`): a walk and a run go on by the way of the body, and everything else by the time.
4. **The pose** (`step.rs`, `head.rs`): what lies between the last two ticks at the moment that the picture shows. One animation goes over softly into the next, and the head turns to the look.

- **The frame rate changes nothing.** A tick moves everything on, and a picture only looks at what is between two of them. Nothing here goes back to the simulation.
- **A foot stays on its spot of the ground** at every speed. The simulation moves the body, so the way that the animation goes is taken out of the bone that walks away, evenly over one run. How that bone sways and how high it is stays as in the file.
- **A walk that becomes a run goes on with the same foot.** Both step at the same moment while one goes over into the other, and their steps grow from those of the walk to those of the run.
- **Nothing glides from where somebody was before.** Whoever comes into view, is put elsewhere or is there after a load is in the middle of what they do. Everybody who stands there breathes at another moment.
- **Nothing jumps.** At most four animations go over into each other at once. When there are more changes than that, the next one waits.
- **Somebody who goes on after a jump does not stop to land.** An edge that leaves a body without ground for a tenth of a second is no fall.
- **The head** goes 40 degrees up and 50 down. It has made up half of the way to the look after a fourteenth of a second. It never turns to the side, because the body is always turned to where the person looks.

**When the world rests**, in a conversation or a pause, the rows say that no body has a velocity, and rows that do not change do not come. So nobody walks on the spot, without a word to this crate:

| Goes on | Stands still |
| --- | --- |
| Whoever stands breathes | The walk of whoever walked: they go over softly to standing and breathe |
| Whoever lands comes to stand | Whoever is in the air hangs there, and goes on when the world does |
| The head comes after the look | |

### Which files

`FilesOfPeople` has the files of everybody, and other ones for single people. **It is empty until somebody fills it**, and then everybody is a plain `Figure`. That will be whoever reads the records of a person. Nothing here knows how a file or a bone of the game is called.

```rust
let moves = MoveFiles {
    skeleton: "meshes/made/skeleton.nif".into(),
    animations: BTreeMap::from([(Does::Walks(Way::Ahead), "meshes/made/walk.kf".into())]),
    head: "Made Head".into(), // the bone that turns to the look; empty for none
};
files.others = Some(Arc::new(PersonFiles { moves: Arc::new(moves), models }));
```

A movement whose animation is missing, damaged or made for other bones has the next best one, and at last rest:

| Movement | Is tried in this order |
| --- | --- |
| A run | The run that way, then the walk that way, each also the opposite way and played backwards; for a side also the one ahead; standing |
| A walk | The same with the walk first |
| A jump | Being in the air, standing |
| Being in the air | The jump, which stays at its end, standing |
| A landing | Standing |

The log names all of them in one line, once for each set of files. People with the same `MoveFiles` share one `Rig`, and its files are loaded once.

### For whoever draws people

- `Posed` is beside the `Transform` of a person and is right after the systems of `PosePlugin`, before the stage `Present`. `posed.files.models` are the files with the skin. `posed.rig.skeleton().places(&posed.pose)` gives the place of each bone in the space of the figure, and the `Transform` is the place of the figure.
- Somebody without files has no `Posed`, and neither has one whose files are still being loaded. They have a `Figure`, which goes away as soon as there is a `Posed` with a model.
- **Nobody works out the pose of somebody who is more than ten metres behind the camera.** They keep the last one. What they do goes on, so they are right in the frame in which they are seen again.
- The player whose picture this is has neither.

**What it costs:** for 40 people of 100 bones with 30 keys each, one frame takes 0.9 ms when everybody plays one animation, and 1.7 ms when everybody goes over from one to another. That is with the rows of a tick, the turn of the head and the places of all bones, on one thread of a Ryzen 7 5800X3D and in a release build. The test `the_poses_of_forty_people_fit_into_a_frame` measures it. Loading, and three or four animations at once, cost more and are not in it.

### What nobody has measured

All numbers of the movements are choices of this engine, at the top of the files in `src/pose/`. What is guessed about the original game or its files:

| Claim | When it is wrong |
| --- | --- |
| The animations of a walk and of a run begin with the same foot, and one for the way back is like one for ahead that goes backwards. `[hypothesis]` | Whoever changes from one to the other crosses their feet for a fifth of a second |
| A bone that the animation names as its root of accumulation carries the way of a walk. `[hypothesis]` | The walk goes by the time, and the feet slide |
| An animation of a jump does not lift the body itself, or only a little. `[hypothesis]` | Whoever jumps goes up twice, once by the simulation and once by the file |

### Limits of the poses

- While one movement goes over into another, for a fifth of a second, a foot can slide a little.
- An animation that goes less than 0.2 metres in one run counts as a walk on the spot. It goes by the time while the body goes, so its feet slide.
- The bone above the one that walks away is taken to stand still. An animation that moves it as well lets the feet slide.
- Whoever turns on the spot stands, and their feet turn with them.
- There are four ways to go and none between them. Somebody who goes ahead and to the side has the walk ahead, and the feet slide sideways.
- Whoever stands on something that carries them sideways walks on it: the row has one velocity, with everything that carries the body.
- No upper body of its own: nobody holds, aims or sits. No feet that reach for a slope or a stair.
- A `Rig` stays loaded when nobody needs it any more.

## The own eyes

The body that has the number in `Me` is the player's own. It has no `Figure`, because nobody sees their own body yet.

**Where the player looks is known at once.** The mouse turns the view in the frame in which it moves. The simulation is not asked, and a row that comes back does not turn the view. **Where the body is comes from the simulation**, between its last two ticks like everybody else. So looking is never late, and walking is late by at most one tick, also for a [guest](#when-the-simulation-answers-late).

**The look in a wish is the one the player saw:**

- A frame without a tick turns the view and makes no wish. The next tick gets everything that was turned since the last one.
- A frame with several ticks heard of the devices once, before all of them. So the way of the mouse is in the wish of the first one, and the others have the same look.
- A stick does not say how far to turn but how fast. It is asked once for each tick, and every tick turns the view, also when one frame has several. The picture turns on with that speed until the next tick, and the wish of that tick has exactly the view that the picture came to. So a stick begins and ends to turn at most one tick after the hand; the mouse never waits.

The view is counted in whole numbers, 65,536 for each step of a `Look`, so nothing of a slow mouse is lost.

**The eyes are soft where the body is not.** These rules are in `src/eyes.rs`, are of the picture only, and need no Bevy:

- What the body goes by its velocity, the eyes go with it at once: walking, a hill, a jump, a fall.
- What it goes without a velocity is a step of a stair, a repair that the host sent, or something that a guest could not know. The eyes stay where they were and come after it. They have made up half of it after a ninth of a second, and 19 parts of 20 after a third.
- When the feet reach the ground after a fall, the eyes go down a little further and come back, by thirty centimetres at most.
- Somebody who was put elsewhere sees that place at once. The same goes for repairs that add up to more than two metres.

All of it follows from the rows and from how far the frame is between two ticks, so the frame rate changes nothing.

**Without an own body** the camera stays where it is, nothing that the player does is kept, and there are no wishes. That is so before the player has joined, after they left, and between a load and the first picture of it. When a body comes, the player looks where it looks.

## When the simulation answers late

Whoever plays alone or is the host has the answer to a wish in the same frame. For a guest a wish travels to the host, waits there for a batch, and comes back with it. That can take a third of a second. So the picture moves the body on by itself, with the function that the simulation will use for the same wish. `src/predict/` does that. It knows no Bevy, no clock and no network.

1. **What was asked and not answered.** A wish is kept with the number of its command. It goes as soon as a tick has answered that number or a higher one.
2. **Where the body will be.** `step_body` of [nvsim-physics](../../../crates/nvsim-physics) moves it on from the last tick that answered something, once for each wish that waits. The picture stands between the last two of these places, as it stands between two ticks for whoever is alone.
3. **When the simulation says something else**, all that waits is worked out again from there, and the eyes make up for the difference like for a step of a stair. More than two metres, another space or a load are seen at once.
4. **While the world rests** nothing is worked out, and what waited is forgotten. The body comes back to where the simulation has it, and nobody walks on by themselves when the world goes on.

**It is the same to the bit.** The function, the numbers of a body, the length of a tick and the solids are those of the simulation, and so is its last answer. As long as nothing comes in between, a guest sees in every frame exactly the picture of somebody who plays alone, however long the answers take. An answer that has the same bits as what was worked out for its wish changes nothing, so then each wish is worked out once.

**Whoever is alone pays nothing.** Every wish is answered before the picture is made, so nothing waits and nobody asks for a `Mover`. The picture is that of the simulation, bit for bit, and a test counts that no solids were asked for.

**When messages come in clumps**, a tick of the host can have no wish of a player, and the next one several. The simulation lets the last wish go on, so the body goes as far as it would have, as long as the player wants the same. When the wish changes within such a clump, the simulation uses only the last wish of it, and the body is up to that many ticks of way off. The picture then goes there softly, as below. A host that keeps the wishes and takes one for each tick would not have this; that belongs to `nvsim-coop`. Two rules keep the picture steady then:

- A tick without an answer is passed over. It says nothing new about a wish that waits.
- An answer that is off by two ticks of the way or less moves nobody at once, because the next clump evens it out. After thirty such answers in a row, half a second, the picture follows. Without wishes that wait it follows at once, so whoever stands is where the simulation has them.

**When nothing arrives any more**, the body goes on for 30 wishes and then stands still. After ten seconds of wishes without an answer they are forgotten, and the body is back where the simulation has it. With a delay of more than half a second it also stops and goes on in turns; a session of `nvsim-coop` allows no longer one.

Only the camera is ahead. The entity of the own body stays where the simulation has it, and so does everything that others see.

### Who hands over the solids

The simulation does, through `MoverOf`. A `Mover` has the space of the body, the numbers of a body, the length of a tick, and the solids of a cell and those around it. They have to come from the same function and the same `SolidsCache` as those of the system `physics.move`:

- From another source the two disagree at the first wall, and the picture trembles there.
- Only that system says to its cache when a tick is over. Another cache would keep every cell for ever.

Without an answer nobody moves here. That is so while the world rests, and it is the default until `nvsim-game` has bodies: then a guest sees what the simulation says, late.

### What it costs

Nothing while every answer comes in the same frame. In a frame with a tick, for somebody with 30 wishes that wait, in a cell with 206 boxes:

| What the simulation says | Time |
| --- | ---: |
| What was worked out. Only the new wish is worked out | 0.002 ms |
| Another place in every tick. All 30 are worked out again each time | 0.09 ms |

That is on one thread of a Ryzen 7 5800X3D, in the build of the tests. A frame of 60 in a second has 16.7 ms. The test `the_longest_delay_fits_into_a_frame` measures it.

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

A skin takes the place of a figure: `FigurePlugin` leaves out who has a `Posed` with a model.

## Open

- **`nvsim-game` has no people yet.** Following the rows of a store that is not there is a fault, so `ActorPlugins` joins `EnginePlugins` with the change that joins `nvsim-actors` to the game.
- **Nobody is steered yet.** `WishCommand` gives no command until `nvsim-game` has the one of `nvsim-actors`. Then its default becomes this, and nothing else changes:

  ```rust
  |Wish { direction, share, look, jump }| {
      let (walk, around, up) = (Walk { direction, share }, look.around(), look.up());
      Some(ActorCommand::from(steer::Command { walk, around, up, jump }).into())
  }
  ```

- **Nobody hands over a `Mover` yet.** `MoverOf` gives none until `nvsim-game` can say how it would move a body. Then its default becomes that, and nothing else changes.
- **A session has to say some things** that a game of one player says already: a tick in `Acts` for every tick that is due by the clock of this machine, also when no batch is there; `Frame::fraction` from the last of them; and in `Frame::answers` the number that `send` of `nvengine-input` gave for a wish.
- **Something that turns the player**, such as a door or a script, does not turn the view: only a new body does. The row says where the body looks and not who turned it, so it needs an answer from the simulation.
- **Another game that stands at exactly the tick of the last one**, such as a new game after one that never ran, is not noticed before its first rows. The wishes of that one frame are still made with the look of the last game.
- **The space of the camera.** When a scene says in which space it is seen, `see` in `src/own.rs` takes that of the own body.
- **What opens or closes on the way** counts for the wishes after it. For those that were worked out before, it counts when the simulation has answered them.
- No view from behind, and no own body in the picture. Weapons and doors answer when the simulation does.
