# nvengine-render

What is drawn, as plain data that a test can read, and the seam that a graphics backend implements. [nvengine-render-wgpu](../nvengine-render-wgpu) is the backend that draws.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#rendering).

| Item | Is |
| --- | --- |
| `RenderPlugins` | The one plugin group of this crate |
| `SceneFrame` | Everything that is drawn in one frame: the camera, the meshes, the figures, the ground, the sky, what else is in the place, and how far the frame is between two ticks. It holds no type of a graphics library. |
| `Tracked` | The state of many things after the last two ticks, and a list of what changed since the last frame |
| `Scene` | Resource: the `SceneFrame` of this frame, to read it |
| `Sky`, `SkyState` | Resource: the sky, with the air, the sun, the moon, the planets, the stars, the Milky Way and the light that they give, and whether that light is of a weather of the game. Nothing in it is the plain sky, in which there is one colour. [nvengine-sky](../nvengine-sky) fills it. |
| `GroundState`, `CellId` | The ground of one cell: 33 by 33 points, and for each quarter its textures with their opacity at each point |
| `DefaultGround` | Resource: the texture for ground of which no plugin says with what it is covered. Whoever starts a game takes it from the settings files of the game. Without one that ground has a plain colour |
| `Figures`, `FigureState` | Resource: the people in the picture, each with where they stand in this frame, a plain figure and a skin. Whoever has the people fills it before `Present`. |
| `PlainPart`, `Shape` | A part of a plain figure, and its corners and triangles, which many of them share |
| `SkinState` | The files of a skeleton and of the models on it, and where each bone is |
| `Place`, `PlaceFrame` | Resource: what else the place consists of, [kind by kind](#the-place). Whoever knows a kind fills its field before `Present`. In the frame it is `SceneFrame::place`, with what changed. |
| `PlaceList` | Everything of one kind in a `Place`: a map that notes when somebody writes in it |
| `digest` | What a state is made of, for a digest: `Digest`, and the steps in which numbers count |
| `SceneStage` | Resource: things and ground that are shown while no game runs, such as the place of a preview. They become meshes and ground of the frame as those of a game do, and go with the resource. |
| `CameraState` | Resource: where the scene is seen from. Nothing moves it yet. |
| `RunningPictures` | Resource: how large the pictures are while one follows the other quickly, as in a window. A backend writes it. Nothing means that each is looked at by itself |
| `RenderBackend`, `RenderCaps` | The seam: what draws takes a `SceneFrame`, and says what it can do |
| `MaterialModel` | A way in which a surface takes the light. A backend lists those that it has. |
| `Renderer` | Resource: the backend that is switched on. There is none at first. |

## A frame

Everything is in the stage `Present`, after the mirrors. The scene of the last frame is brought up to date from the components of [nvengine-world](../nvengine-world) and the last two rows that [nvengine-mirror](../nvengine-mirror) keeps, and then the backend gets it.

- A mesh is a placed reference whose object has a model, and `MeshState` names the file of it. A reference without a model is seen as nothing, so it is not in the frame. That the game does the same is a `[hypothesis]`.
- A mesh is turned about its place, and it is as many times as large as its model as `size` says, along all its axes alike and around that place. `turn_to_bevy` of [nvengine-world](../nvengine-world) gives the turn, and nothing here knows the axes of a file. What a size does is a `[hypothesis]`: claim C16 of [placed-reference](../../../specs/records/placed-reference.md).
- A mesh has its state after the last tick and after the one before it. `fraction` says how far the frame is between the two, so what moves or turns is drawn that far between them, and a turn goes the short way round. A frame without a tick changes `fraction` and nothing else.
- Only what is near the camera is in the frame: what `Near` of [nvengine-world](../nvengine-world#what-is-near) shows. The cells of a new place come one after another, as many in a frame as its `Portion` allows, each with its ground and its things.
- `StillToCome` is where a backend says how much of the scene it has not put into its picture yet. The loading screen stays until that is nothing.
- `changed` names what is new, what has other states than in the last frame, and what is gone. What is gone has no state. So a backend uploads only that and needs to look at nothing else.
- For a backend that was just switched on, everything is new, whether it is the first or takes the place of another.
- The sky is shared and not copied. As long as nobody made a new one, the frame has the same `Arc`, and by that a backend knows that there is nothing to do.
- After a load every reference is new. Nothing glides from where it stood in the game before.

## People

`Figures` has a `FigureState` for each person, by the id of their reference. It is written anew in each frame, like the camera. It holds no handle and no entity, so any backend can use it.

- **A pose belongs to its frame.** A figure has one state and not two. `place`, `rotation` and the bones are where they are in this frame, already between the last two ticks, and nothing is mixed on top of it. `Tracked` has the same state twice, and `fraction` does not count for it.
- **Everybody has a plain figure**, also with a skin. It is what a backend shows while files are on their way or when there are none. So no backend can be left with nobody to show, and which of the two is seen is its own matter.
- **A skin is names.** `SkinState` has the path of a skeleton, the paths of the models on it, and for each bone of the skeleton file where it is in the space of the figure: metres, feet at zero, looking along -Z. The backend loads the files and brings bones and models together.
- **The same `Arc` is the same thing.** Shapes are compared by it and by nothing else, so one shape has to stay one `Arc`. Clothes and bones are compared by it first and then by what is in them. Who gives the same again changes nothing.
- **Who is not near is left out**, by the same rule as a mesh. The space is that of the person's reference, and the place is that of the figure. A figure without a reference is always there, and so is one whose reference has no space.

## The ground

A cell that has a land has a `GroundState`. One without shows none, and so does one whose land is damaged; the problems from the start of the game name that record.

- **Neighbours meet without a gap.** Both have the points of their border, and the place of a point is worked out from the zero of the world in whole steps. So both cells get the same number down to the last bit. When a plugin changed the heights of one cell at its border and not those of the other, the plugins themselves have a step there, and it is shown.
- Each square between four points is cut in two triangles, one way and the other way by turns. Which way the game cuts them is open.
- A point without a normal gets one from the heights around it. At the border of a cell only one side of it is known, so there the light can have an edge.
- A texture is the names of its files: the colours, and the directions with the gloss when its set has some. A backend mixes them.

The quarters, the rows of the opacity and the direction of the axes are those of [cell-world-land](../../../specs/records/cell-world-land.md), and several of them are a `[hypothesis]` there.

## The place

A place consists of more than meshes, people and the ground. [original-places.md](../../../docs/design/original-places.md) says what the files of the games have, and each kind of it is one field of `Place` and one file in `src/place/`:

| Field | Is |
| --- | --- |
| `time` | How long the place has been there. What moves by itself goes by it. |
| `light`, `lamps`, `glows` | The light of a room, each lamp that is on, and the things whose glow comes from outside, such as a window by day |
| `fog`, `wind` | The fog and the wind, one of each for everything |
| `clouds`, `dome` | The layers of clouds with the light of a lightning, and the sky of the original for when the real one is off |
| `falls` | How much rain and snow falls around the camera by the weather, how wet the ground is, and how high what stands around is, as the roofs under which it is dry |
| `screen` | What is done to the whole picture: the image space of the place with its modifiers |
| `waters` | The surface of each water, and its look, which all water of one kind shares |
| `emitters` | Fire, smoke and steam: a file, a seed and when it began. The particles are not here. |
| `marks`, `effects` | Marks on surfaces, and what effects do to the figure of somebody |
| `grasses`, `trees` | The grass of each cell and the trees that are flat pictures, one entry for each kind in a cell |
| `far_land`, `far_things`, `far_trees`, `near` | The far land in blocks, and the square of near cells along which it is cut |

**Nothing of it is drawn yet, and nobody fills it.** The fields are there so that those who read the records and those who draw can work side by side.

- **Whoever knows a kind writes its field** before `Present` and leaves the others alone. What is not in it any more is gone. Everything in it is in the frame, so the writer leaves out what is too far away.
- **All of it belongs to its frame**, like a figure: nothing lies between two ticks. A lamp that flickers has another colour in each frame.
- **Nobody looks at a list in which nobody wrote** since the last frame (`PlaceList`). A place outside has more than a thousand things that stay as they are. Everything that could change a list counts as writing, also `get_mut` and `retain`, so do it only when something is another one.
- **Files are paths**, as for a mesh. A backend loads them.
- **What is long is a `Shared`**: the tufts of a cell, the trees, the look of a water. The same `Arc` is the same thing, and nobody looks inside. So whoever has nothing new gives the one of before again.
- **Numbers of a record come as the record has them** where nobody knows yet what the original makes of them: the exponent of a lamp, the power of a fog, most of `screen` and of the look of a water. What the engine makes of them is one rule in the backend.

Rooms and portals and what is behind a door have no field: they decide what is in the others. What the numbers of an image space say about a sun, grass, trees and skin that are to be darker is left out, because no part of the design draws it.

## A test of what is drawn

`DigestBackend` of [nvengine-testkit](../nvengine-testkit) hashes a frame in the place of drawing it. Only tests and examples link that crate. The tests of this one that use it are in `tests/scene.rs`.

It keeps the scene as a backend that uploads does: it takes in only what the frame lists as changed, and hashes what it has then. It fails when that is not the whole scene.

The hash is the SHA-256 of `StateHash` in [nvsim-core](../../../crates/nvsim-core#state-and-its-hash) and the same on every machine. The meshes come in the order of their ids, and the figures after everything else. A frame without one has the hash that it had before there were any. After them comes [the place](#the-place), each kind with its name, and a kind of which nothing is there adds nothing. A number with a fraction counts in whole steps, because its last bit can differ between two processors:

| Number | Step |
| --- | --- |
| A place, also that of a bone and of a corner, a size and a distance | 1/1024 of a metre |
| `fraction` | 1/1024 |
| The two directions that a rotation gives, ahead and up, the three axes of a bone, where the ground or a shape faces, and how many times as large as its model a thing is | 1/4096 |
| An angle | 1/4096 of a radian |
| A direction in the sky | 1/4096, which is about a twentieth of the radius of the real moon |
| The radius of the sun and the moon, and of what else is on the sky | 1/262144 of a radian |
| A brightness, a colour, a magnitude, a share, and every other number of a place | 1/4096 |
| The time of a place | It counts exactly, because it is whole nanoseconds. |

A change that is smaller than a step can go unseen, and a number right at the edge of a step can still give two hashes, so a test keeps clear of both. One test holds the hash of a made-up scene, which shows on every system that they agree.

## One more kind of thing

A kind of thing of a place is a file in `src/place/` with its state and, below it, one line with `digest!` that names each field and its step. `src/place.rs` names every kind: in `Place`, in `PlaceFrame` and in its four functions. One more field of a kind that is there changes the file of that kind alone. It does not compile until `digest!` names the field too, and `tests/place.rs` has a line for each number, so that one with a wrong step is seen.

## Open

- **The camera stands still.** It belongs to the player, and the simulation has none yet. Then a mirror writes it.
- **A thing counts in the cell of its place.** One that is so large that it reaches over two cells goes with that cell, also while a part of it is near.
- **People are not made larger.** `FigureState` has no size, and the size of a placed person is in their row for whoever makes the pose.
- `RenderCaps` says nothing about effects, because there are none. What a backend tells after a frame, such as how long it took, joins with the first one that has something to tell.
