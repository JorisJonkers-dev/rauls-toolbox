# nvengine-actors

People in the picture, and the player who sees through the eyes of their own body: how a person moves between two ticks, how they walk, jump and stand, where the camera is, and what the player can do with their body.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md).

| Item | Is |
| --- | --- |
| `ActorPlugins` | The one plugin group of this crate |
| `Person`, `PlayedBy`, `LooksUp` | A person of the simulation: the reference that is their body, who plays them, and how far up they look. The `Transform` beside them is where the feet are in this frame and how the body is turned. |
| `PersonMirror` | Shows the rows of [nvsim-actors](../../../crates/nvsim-actors) |
| `Does`, `Way`, `Moving` | What a person does: they stand, walk, run, jump, are in the air or land. `Moving` is the component that remembers it. |
| `LooksPlugin` | Reads from the records of everybody who is near which files they consist of |
| `FilesOfPeople`, `PersonFiles`, `MoveFiles` | Resource: which skeleton, animations and models everybody has, and how large they are |
| `Posed`, `Rig` | The pose of a person in this frame, with their files and their skeleton, for whoever draws them |
| `LimpPlugin` | Puts the bones of whoever has fallen down where the simulation has their parts, see [below](#who-falls-down-limp) |
| `Figure`, `FigureShapes` | A plain figure for everybody whose skin is not there: the shapes of its two parts as points and triangles, and where they are in this frame |
| `Bystanders` | Resource: the people of the plugins who are near, as long as the simulation moves nobody but the players |
| `Me` | Resource: the number of the player whose picture this is |
| `OwnBody` | Resource: which body is theirs, and where they look |
| `FreeCamera` | Resource: the place from which the picture is seen instead of through their eyes, such as for a view or a flight. The body stays where it is. |
| `Wish`, `Wishes` | What the player wants their body to do in one tick, and all of this frame |
| `WishSystems` | The system that makes the wishes and sends them. Whoever sends another command for the player's body comes after it |
| `WishCommand` | Resource: how a `Wish` becomes a command. At first that is `steer` of `nvsim-actors` |
| `MoverOf`, `Mover` | Resource: how the simulation would move the player's body now. Only a guest needs it, see [below](#when-the-simulation-answers-late) |

`GamePlugins` of [nvengine-app](../nvengine-app) has this group. It needs the `WorldPlugins` of [nvengine-world](../nvengine-world), and the `AssetPlugins` of [nvengine-assets](../nvengine-assets), which load the files of people.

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
- **The people and the creatures of the plugins** have a row while the simulation moves them: near a player, in a game in which somebody has a task. `src/bystander.rs` lets everybody else stand where their reference is. They have an entity like everybody else, only near the camera, and it goes when the simulation has a row for them. They are turned as their plugin has them, and one that is switched off is not there. Whoever comes nearer than five metres is looked at. That is a choice of this engine and no claim about the original.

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

`FilesOfPeople` has the files of everybody. Three things can give them, and the first that says something of a person counts:

1. `own`, for whoever wants somebody to look otherwise than their records say.
2. `of_records`, which `LooksPlugin` fills from the records of everybody who is near. See [below](#from-the-records-to-the-files).
3. `others`, for everybody who has none of the two.

Somebody without any of them is a plain `Figure`.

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

### Who sits, lies or leans

The simulation says who is on a piece of furniture and in which animation he rests there (`SeatRow` of [nvsim-game](../../../crates/nvsim-game)). `rests.rs` gives such a person a set of `MoveFiles` with his own skeleton and that one animation, so he goes through the same four steps as everybody. When he gets up he has his own files again. The head turns to the look here too.

### From the records to the files

`src/looks/` turns what [nvsim-actors](../../../crates/nvsim-actors) reads from the records into the files of a person. The claims are those of [looks-of-a-person](../../../specs/actors/looks-of-a-person.md).

| Of a person | Comes from | What is changed in the file |
| --- | --- | --- |
| The skeleton | The model of their own record or of their template. Without one, and for the marker without bones that some records name, the usual one | |
| The movements | The folder beside the skeleton: first what it has for men, women or children alone, then what it has for everybody | |
| The body and the hands | The race, for each sex, unless clothes cover the place | The texture of the race, and the colour of the skin |
| The head, the eyes, the mouth | The race | The texture of the race or of the eyes, the shape of the face, and for the skin its colour |
| The hair | Their own record. It is not there under what covers the hair | Its texture, the colour of their hair, the shape of the face, and the shape that fits under a hat |
| A beard, brows and more | Their own record, with everything that such a part names | The colour of the hair and the shape of the face |
| The clothes | What they carry: `worn` of nvsim-actors says what of it is on them | Textures of the record, and on skin that is seen the texture and the colour of who wears it. What is worn on the head has the shape of the face |
| How tall they are | Their own height times that of the race | |

- **One place has the names that no record says**: `src/looks/names.rs`. That is the names of the movements, of the bone of the head, of the two shapes of a hair and of the files beside a model. The files of both games have these names (`[observed]`). What the game does with each of them is a `[hypothesis]`, and two observation requests wait for it. Such a file is only asked for when it is there, so a wrong name costs what it stands for and nothing else.
- **A file that a record names and that is not there** is asked for, and is the usual magenta cube.
- **A person is read once.** When their reference gets another object, or another game begins, they are read again. What somebody takes from a person or gives them does not change their clothes yet.
- **Two people who look the same** have the same `PersonFiles` in memory.
- Somebody without a race has no files, because the body comes from it.

### For whoever draws people

- `Posed` is beside the `Transform` of a person and is right after the systems of `PosePlugin`, before the stage `Present`. `posed.files.models` are the files with the skin. `posed.rig.skeleton().places(&posed.pose)` gives the place of each bone in the space of the figure, and the `Transform` is the place of the figure.
- Somebody without files has no `Posed`, and neither has one whose files are still being loaded. Everybody has a `Figure`, also with a skin: only a backend knows whether the files of the models are there.
- `figure::fill` writes all of it into the `Figures` of [nvengine-render](../nvengine-render) in every frame, before the stage `Present`: the place and the turn of the body, the two parts of the plain figure, and for whoever has a model the skin with the place of every bone. What is the same as in the frame before is the same `Arc`, so a backend sees at once that it has nothing to do.
- **How often somebody has a new pose follows from how high they are in the picture** (`src/pose/often.rs`), as long as one picture follows the other as in a window:

  | In the picture | A new pose |
  | --- | --- |
  | 60 pixels or more | In every frame |
  | 25 to 60 pixels | In every 2nd frame |
  | 10 to 25 pixels, or only their shadow | In every 4th frame |
  | Less than 10 pixels | In every 8th frame |
  | Neither they nor their shadow | None. They keep the last one |

  - What they do goes on in every tick, so whoever comes nearer is where they would have been.
  - The turns are spread, so each frame has about as many as the next.
  - The frames count as if there were 240 in a second. When there are fewer, a new pose comes as soon as that time is over: on a machine with 60 frames in a second everybody who is seen has 30 poses in a second or more.
  - Who is seen only in water counts with the size that they have themselves.
  - A picture that is looked at by itself, as in a check, has every pose of its frame. `RunningPictures` of nvengine-render says which of the two it is.
- The player whose picture this is has neither.
- `Bystanders` write where somebody stands only when that is another place than before, because many steps look at everybody who was moved.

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
- Nobody is seen sitting down or getting up: somebody is on his feet in one picture and on the chair in the next.
- No upper body of its own: nobody holds or aims. No feet that reach for a slope or a stair.
- A `Rig` stays loaded when nobody needs it any more.

## Who falls down limp

`nvsim-physics` says where each part of a limp body is after a tick ([the design](../../../docs/design/bodies-that-fall.md)), and `src/limp/` makes the `Posed` of that body from it, after the systems of `PosePlugin`. A part gives the place of the bone with its name. A bone without a part goes with the bone above it, as the last pose of the animation had it. Between two ticks the places are mixed.

A fall begins with the last pose that was seen. How far each bone was from its part then is kept, and goes to nothing in 0.3 seconds. Whoever falls off a chair has lost his place in the same tick, and goes on from the pose in which he sat all the same. Whoever was limp already when they came into view, or in a game that was loaded, lies there at once. When the skeleton of the picture has other bodies than that of the simulation, they stay on their feet in the picture. Whoever lies still is worked out once and costs a frame nothing.

## The own eyes

The body that has the number in `Me` is the player's own. It is not drawn, because nobody sees their own body yet.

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

**The camera is in the space of the body.** `CameraSpace` of `nvengine-world` gets the worldspace or the inner cell of the own body, so the picture shows what is there. It follows the row of the reference, so it changes with the tick in which somebody goes through a door.

**A `FreeCamera` comes before the body**, for the place of the camera and for its space.

**Without an own body** the camera stays where it is, nothing that the player does is kept, and there are no wishes. That is so before the player has joined, after they left, and between a load and the first picture of it. When a body comes, the player looks where it looks.

## When the simulation answers late

Whoever plays alone or is the host has the answer to a wish in the same frame. For a guest a wish travels to the host, waits there for a batch, and comes back with it. That can take a third of a second. So the picture moves the body on by itself, with the function that the simulation will use for the same wish. `src/predict/` does that. It knows no Bevy, no clock and no network.

1. **What was asked and not answered.** A wish is kept with the number of its command. It goes as soon as a tick has answered that number or a higher one.
2. **Where the body will be.** `step_body` of [nvsim-physics](../../../crates/nvsim-physics) moves it on from the last tick that answered something, once for each wish that waits. The picture stands between the last two of these places, as it stands between two ticks for whoever is alone.
3. **When the simulation says something else**, all that waits is worked out again from there, and the eyes make up for the difference like for a step of a stair. More than two metres, another space or a load are seen at once.
4. **While the world rests** nothing is worked out, and what waited is forgotten. The body comes back to where the simulation has it, and nobody walks on by themselves when the world goes on.

**It is the same to the bit.** The function, the numbers of a body, the length of a tick and the solids are those of the simulation, and so is its last answer. As long as nothing comes in between, a guest sees in every frame exactly the picture of somebody who plays alone, however long the answers take. An answer that has the same bits as what was worked out for its wish changes nothing, so then each wish is worked out once.

**Whoever is alone pays nothing.** Every wish is answered before the picture is made, so nothing waits and nobody asks for a `Mover`. The picture is that of the simulation, bit for bit, and a test counts that no solids were asked for.

**When messages come in clumps**, the host does one wish in each tick all the same: [nvsim-coop](../../../crates/nvsim-coop/README.md#one-wish-for-each-tick) lets as many wait as the link needs, so nothing is put right, and a test compares that picture with the one of somebody who is alone. Until the host knows what a link needs, and when a message is later than ever before, a tick has no wish of the player. The simulation lets the last one go on, and the host skips as many of the late ones. When the player wanted something else in them, the body is up to that many ticks of way off, and the picture goes there softly, as below. Two rules keep the picture steady then:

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

## Open

- **Nobody hands over a `Mover` yet.** `MoverOf` gives none until `nvsim-game` can say how it would move a body. Then its default becomes that, and nothing else changes.
- **A session has to say some things** that a game of one player says already: a tick in `Acts` for every tick that is due by the clock of this machine, also when no batch is there; `Frame::fraction` from the last of them; and in `Frame::answers` the number that `send` of `nvengine-input` gave for a wish.
- **Something that turns the player**, such as a door or a script, does not turn the view: only a new body does. The row says where the body looks and not who turned it, so it needs an answer from the simulation.
- **Another game that stands at exactly the tick of the last one**, such as a new game after one that never ran, is not noticed before its first rows. The wishes of that one frame are still made with the look of the last game.
- **What opens or closes on the way** counts for the wishes after it. For those that were worked out before, it counts when the simulation has answered them.
- No view from behind, and no own body in the picture. Weapons and doors answer when the simulation does.
