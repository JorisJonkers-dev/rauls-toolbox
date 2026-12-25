# nvengine-render

What is drawn, as plain data that a test can read, and the seam that a graphics backend implements. [nvengine-render-wgpu](../nvengine-render-wgpu) is the backend that draws.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#rendering).

| Item | Is |
| --- | --- |
| `RenderPlugins` | The one plugin group of this crate |
| `SceneFrame` | Everything that is drawn in one frame: the camera, the meshes, the figures, the ground, and how far the frame is between two ticks. It holds no type of a graphics library. |
| `Tracked` | The state of many things after the last two ticks, and a list of what changed since the last frame |
| `Scene` | Resource: the `SceneFrame` of this frame, to read it |
| `Sky`, `SkyState` | Resource: the sky, with the air, the sun, the moon, the planets, the stars, the Milky Way and the light that they give. Nothing in it is the plain sky, in which there is one colour. [nvengine-sky](../nvengine-sky) fills it. |
| `GroundState`, `CellId` | The ground of one cell: 33 by 33 points, and for each quarter its textures with their opacity at each point |
| `Figures`, `FigureState` | Resource: the people in the picture, each with where they stand in this frame, a plain figure and a skin. Whoever has the people fills it before `Present`. |
| `PlainPart`, `Shape` | A part of a plain figure, and its corners and triangles, which many of them share |
| `SkinState` | The files of a skeleton and of the models on it, and where each bone is |
| `CameraState` | Resource: where the scene is seen from. Nothing moves it yet. |
| `RenderBackend`, `RenderCaps` | The seam: what draws takes a `SceneFrame`, and says what it can do |
| `MaterialModel` | A way in which a surface takes the light. A backend lists those that it has. |
| `Renderer` | Resource: the backend that is switched on. There is none at first. |

## A frame

Everything is in the stage `Present`, after the mirrors. The scene of the last frame is brought up to date from the components of [nvengine-world](../nvengine-world) and the last two rows that [nvengine-mirror](../nvengine-mirror) keeps, and then the backend gets it.

- A mesh is a placed reference whose object has a model, and `MeshState` names the file of it. A reference without a model is seen as nothing, so it is not in the frame. That the game does the same is a `[hypothesis]`.
- A mesh has its state after the last tick and after the one before it. `fraction` says how far the frame is between the two, so what moves is drawn that far between them. A frame without a tick changes `fraction` and nothing else.
- Only what is near the camera is in the frame: what `Near` of [nvengine-world](../nvengine-world#what-is-near) shows.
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
- The textures are the names of files. A backend mixes them.

The quarters, the rows of the opacity and the direction of the axes are those of [cell-world-land](../../../specs/records/cell-world-land.md), and several of them are a `[hypothesis]` there.

## A test of what is drawn

`DigestBackend` of [nvengine-testkit](../nvengine-testkit) hashes a frame in the place of drawing it. Only tests and examples link that crate. The tests of this one that use it are in `tests/scene.rs`.

It keeps the scene as a backend that uploads does: it takes in only what the frame lists as changed, and hashes what it has then. It fails when that is not the whole scene.

The hash is the SHA-256 of `StateHash` in [nvsim-core](../../../crates/nvsim-core#state-and-its-hash) and the same on every machine. The meshes come in the order of their ids, and the figures after everything else. A frame without one has the hash that it had before there were any. A number with a fraction counts in whole steps, because its last bit can differ between two processors:

| Number | Step |
| --- | --- |
| A place, also that of a bone and of a corner | 1/1024 of a metre |
| `fraction` | 1/1024 |
| The two directions that a rotation gives, ahead and up, the three axes of a bone, and where the ground or a shape faces | 1/4096 |
| An angle | 1/4096 of a radian |
| A direction in the sky | 1/4096, which is about a twentieth of the radius of the real moon |
| The radius of the sun and the moon | 1/262144 of a radian |
| A brightness, a colour and a magnitude | 1/4096 |

A change that is smaller than a step can go unseen, and a number right at the edge of a step can still give two hashes, so a test keeps clear of both. One test holds the hash of a made-up scene, which shows on every system that they agree.

## One more kind of thing

Lights and effects join with the first crate that fills them: a field of `SceneFrame`, with the `Tracked` states when there are many of them, a line in `SceneBuilder` that fills it, and its numbers in `DigestBackend` of [nvengine-testkit](../nvengine-testkit) with their steps.

## Open

- **The camera stands still.** It belongs to the player, and the simulation has none yet. Then a mirror writes it.
- **A reference does not turn**, as in [nvengine-world](../nvengine-world#open).
- `RenderCaps` says nothing about effects, because there are none. What a backend tells after a frame, such as how long it took, joins with the first one that has something to tell.
