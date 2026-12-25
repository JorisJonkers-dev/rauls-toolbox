# nvengine-render

What is drawn, as plain data that a test can read, and the seam that a graphics backend implements. [nvengine-render-wgpu](../nvengine-render-wgpu) is the backend that draws.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#rendering).

| Item | Is |
| --- | --- |
| `RenderPlugins` | The one plugin group of this crate |
| `SceneFrame` | Everything that is drawn in one frame: the camera, the meshes, and how far the frame is between two ticks. It holds no type of a graphics library. |
| `Tracked` | The state of many things after the last two ticks, and a list of what changed since the last frame |
| `Scene` | Resource: the `SceneFrame` of this frame, to read it |
| `Sky`, `SkyState` | Resource: the sky, with the air, the sun, the moon, the planets, the stars, the Milky Way and the light that they give. Nothing in it is the plain sky, in which there is one colour. [nvengine-sky](../nvengine-sky) fills it. |
| `CameraState` | Resource: where the scene is seen from. Nothing moves it yet. |
| `RenderBackend`, `RenderCaps` | The seam: what draws takes a `SceneFrame`, and says what it can do |
| `MaterialModel` | A way in which a surface takes the light. A backend lists those that it has. |
| `Renderer` | Resource: the backend that is switched on. There is none at first. |

## A frame

Everything is in the stage `Present`, after the mirrors. The scene of the last frame is brought up to date from the components of [nvengine-world](../nvengine-world) and the last two rows that [nvengine-mirror](../nvengine-mirror) keeps, and then the backend gets it.

- A mesh is a placed reference whose object has a model, and `MeshState` names the file of it. A reference without a model is seen as nothing, so it is not in the frame. That the game does the same is a `[hypothesis]`.
- A mesh has its state after the last tick and after the one before it. `fraction` says how far the frame is between the two, so what moves is drawn that far between them. A frame without a tick changes `fraction` and nothing else.
- `changed` names what is new, what has other states than in the last frame, and what is gone. What is gone has no state. So a backend uploads only that and needs to look at nothing else.
- For a backend that was just switched on, everything is new, whether it is the first or takes the place of another.
- The sky is shared and not copied. As long as nobody made a new one, the frame has the same `Arc`, and by that a backend knows that there is nothing to do.
- After a load every reference is new. Nothing glides from where it stood in the game before.

## A test of what is drawn

`src/digest.rs` holds `DigestBackend`, which hashes a frame in the place of drawing it. It is compiled for the tests of this crate only, so no program links it. When another crate needs it, it moves to `nvengine-testkit`.

It keeps the scene as a backend that uploads does: it takes in only what the frame lists as changed, and hashes what it has then. It fails when that is not the whole scene.

The hash is the SHA-256 of `StateHash` in [nvsim-core](../../../crates/nvsim-core#state-and-its-hash) and the same on every machine. The meshes come in the order of their ids. A number with a fraction counts in whole steps, because its last bit can differ between two processors:

| Number | Step |
| --- | --- |
| A place | 1/1024 of a metre |
| `fraction` | 1/1024 |
| The two directions that a rotation gives, ahead and up | 1/4096 |
| An angle | 1/4096 of a radian |
| A direction in the sky | 1/4096, which is about a twentieth of the radius of the real moon |
| The radius of the sun and the moon | 1/262144 of a radian |
| A brightness, a colour and a magnitude | 1/4096 |

A change that is smaller than a step can go unseen, and a number right at the edge of a step can still give two hashes, so a test keeps clear of both. One test holds the hash of a made-up scene, which shows on every system that they agree.

## One more kind of thing

Lights, skins and effects join with the first crate that fills them: a field of `SceneFrame`, with the `Tracked` states when there are many of them, a line in `SceneBuilder` that fills it, and its numbers in `DigestBackend` with their steps.

## Open

- **The camera stands still.** It belongs to the player, and the simulation has none yet. Then a mirror writes it.
- **A reference does not turn**, as in [nvengine-world](../nvengine-world#open).
- `RenderCaps` says nothing about effects, because there are none. What a backend tells after a frame, such as how long it took, joins with the first one that has something to tell.
