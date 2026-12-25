# nvengine-assets

Files of the game as engine assets. The engine gets every file from here, and no other crate of it looks for one.

| Item | Purpose |
| --- | --- |
| `AssetPlugins` | The one plugin group of this crate. It adds Bevy's `AssetPlugin`, `ImagePlugin` and `MeshPlugin` too, so no other crate does. |
| `Layers`, `AssetSource` | Where the files are, and the reader of them. It opens a file by its path in the game and names the mod that provides it. |
| `GameFiles` | Resource: the `AssetSource` of the running game. The program puts it in before the first asset is loaded. |
| `AssetLoader` | System parameter: gives a handle for a path, always |
| `Converter`, `ConverterPlugin` | Turns the bytes of one file format into an asset. One file per format in `src/convert/`, one line in `AssetPlugins`. |
| `EngineAsset` | What an asset type needs to be loaded: its uses, the placeholder for each, and what is made of it on the way in |
| `Model`, `Part`, `Look` | What is seen of a model: parts with a mesh, a texture and the way they are drawn |
| `AssetReport` | Resource: every file that is missing or refused, with the mod and the reason |

## How it behaves

- `nvdata-vfs` decides which copy of a file wins. This crate gives it the folders and archives in their order and asks. Which of two archives wins is a `[hypothesis]` there.
- A file is read and converted on another thread. The handle is there at once, the asset some frames later. `Loads::pending` counts what is on its way.
- A missing or refused file gives a placeholder that code makes: magenta and black squares for colours, a flat surface for values, and a magenta cube of a metre for a model. A copy that loses is never used in its place.
- An archive that cannot be read is left out whole. `AssetSource::refused` and the run log name it.
- A model is made from what `nvdata-nif` reads of a `.nif` file. Its vertices get the axes and the unit of `nvengine_world::axes`, with the place of each part in the model worked in. The texture with the colours is asked for when the model is ready, and comes later.
- A part whose alpha is tested against a number is cut there, also when the file asks for a mixture too.
- An asset stays for the frame in which it is ready, also when nobody holds it.
- A converter that panics costs one asset. Damaged files are refused.
- Bevy gets handles and never a path, because `#` and `://` in a path have a meaning for it.
- The run log gets one line for each of the first 100 files, and then the number of files at each further 100 and at the end.

## Limits

- There are converters for DDS, and for the geometry, the skins, the skeletons and the animations of NIF and KF. Sounds are not converted here: `nvengine-audio` reads them.
- A `Model` rests. A shape with a skin has the pose of the file in it; `SkinnedModel` is what a skeleton moves. Particles and movement inside a `.nif` are left out, and nothing says so yet: `nvdata-nif` names them.
- Of the textures of a model only the one with the colours is used. The others belong to the material of the game, which is not made yet.
- That the colours of vertices are stored like those of a texture is a `[hypothesis]`.
- Textures repeat, whatever the file says.
- Alpha is tested for "greater" and "greater or equal" only. A part with another comparison is drawn as if it had none.
- A cube map gives its first side only, because `nvdata-dds` does not say that a file is one.
- A texture with the newer DDS header (BC7) gives its largest level only, without the smaller ones.
- One file has at most 512 MiB. The number is a guess that no real file has tested.
- `nvengine-app` does not list the group yet. Its line comes with the first crate that shows an asset.

Design: [docs/design/engine-side.md](../../../docs/design/engine-side.md), section Assets.

## Figures: skeletons, skins and animations

A figure is a person or a creature. Its parts come from different files that name the same bones: a skeleton, one body, several pieces of clothes, and the animations. Each kind of file is one asset with one job. Nothing here draws, and nothing decides which animation somebody plays.

| Item | Purpose |
| --- | --- |
| `Skeleton`, `Bone` | From a `.nif`: the bones with name, parent and place at rest |
| `SkinnedModel` | From a `.nif`: the same `Part`s as a `Model`, with four bones and weights for each corner |
| `Animation` | From a `.kf`: the ways of the bones, with `start`, `stop`, `frequency`, `repeat` and `marks` |
| `Fit`, `PartFit` | A `SkinnedModel` on a `Skeleton`: for each part the numbers of its bones and their bind matrices |
| `Moves` | An `Animation` on a `Skeleton`: which bones it moves |
| `Matcher` | System parameter: makes `Fit` and `Moves` and tells the report which names do not fit |
| `Pose`, `Place` | One place for each bone, beside the bone above it, with the axes and the unit of `nvengine_world::axes` |
| `AssetReport::notes` | The files that are used although something in them does not fit |

### The rule for names

`Skeleton::find` is the only place that looks for a bone.

| The name in a model or an animation | What happens | In the report |
| --- | --- | --- |
| is there as it is written | that bone | nothing |
| is there in another case only | that bone | a note |
| is there twice | the first that is written alike, or else the first | a note |
| is not there, in a model | what the bone moves goes with the nearest bone above it in the file of the model that the skeleton has, as if fastened to it. With none above, the first bone of the skeleton stands for the root of the file | a note |
| is not there, in an animation | that track is left out | a note |

- A note has the path and the mod of the model or the animation, the skeleton and the first names. A file gets one note.
- A part without a skin hangs from its node by the same rule, and gets a note only when no node above it is a bone either.
- A bone that an animation does not move keeps the place that the pose had before: that of rest, or that of the animation that was played on it first.
- What the game does with such names is not known, so all of this is a choice: `[hypothesis]`.

### What comes out of it

- **A missing file costs what it is.** Without its skeleton a model stands in the pose of its file and does not move. Without its animation a figure is at rest. In the place of a model there is the magenta cube.
- **A `.nif` with a skin that is loaded as a `Model` stands in the pose of its file.** Its skinned parts come after the others. A file without a skin gives the same `Model` as before.
- **A corner has four bones, as in Bevy.** Of more, the four with the largest weights stay, and their weights are made to be 1 together. A corner without any weight goes with the first bone of its part.
- **A pose is data.** `Skeleton::pose` is a function of a skeleton, an animation and a time, and needs no entity. For 40 people of 100 bones with 30 keys each, one frame takes 0.8 ms with one animation, and 1.8 ms with two that go over into each other and the matrices of five parts for everybody. That is one thread of a Ryzen 7 5800X3D and a release build; a frame of 60 in a second has 16.7 ms. The test `the_poses_of_forty_people_fit_into_a_frame` measures it.
- **Marks** are handed on with their time and the text of the file. Nothing follows from them here.

### For the poses (task 2g)

```rust
let moves: Moves = matcher.moves((skeleton_path, &skeleton), (animation_path, &animation)); // once
let time: f32 = animation.time(seconds); // f64 seconds since it began, by its speed and its repeat
let mut pose: Pose = skeleton.pose(&moves, time);

upper.play(&mut pose, upper_time); // another animation on top: it moves its own bones only
pose.mix(&next, share); // one goes over into the next: 0 is this pose, 1 is the next one
```

- `Animation::length` is the time of one run in seconds.
- `Animation::accumulation_root` names the bone that walks away with the figure. Its movement is in the pose like any other. The simulation moves the body, so whoever plays a walk has to take that movement out of the bone, or the figure runs ahead and jumps back.
- Which of two animations matters more for a bone (the priority of a track) is not handed on yet.

### For the backend (task 2f)

What Bevy 0.20 needs to draw a skin:

1. Load `Skeleton` and one `SkinnedModel` for each file of the figure, and wait until they are in their `Assets`.
2. `let fit = matcher.fit((skeleton_path, &skeleton), (model_path, &model));` once for each pair. Everybody with the same two files shares it.
3. One entity for each bone of the figure, with a `GlobalTransform` and no `Transform`. Without a `Transform`, Bevy's own propagation leaves it alone. It is needed because a `SkinnedMesh` names its bones as entities. They belong to the backend: no other crate sees them.
4. One entity for each part, with `Mesh3d(part.mesh)`, its material, `DynamicSkinnedMeshBounds` and

   ```rust
   SkinnedMesh {
       inverse_bindposes: bind_poses.add(SkinnedMeshInverseBindposes::from(part_fit.binds.clone())),
       joints: part_fit.bones.iter().map(|bone| bones[usize::from(*bone)]).collect(),
   }
   ```

   `bind_poses` is `Assets<SkinnedMeshInverseBindposes>`, which `MeshPlugin` adds, and one asset serves everybody with the same `Fit`.
5. In each frame, before `PostUpdate`: `skeleton.places(&pose)` gives a `Place` for each bone in the space of the figure. The `GlobalTransform` of a bone is the place of the figure in this frame times `place.affine()`. Take that place from the `SceneFrame` and not from a `GlobalTransform`, which Bevy works out in `PostUpdate` only, or the skin is a frame late. Bevy uploads what changed.

- A mesh of a `SkinnedModel` must not be drawn without its `SkinnedMesh`: Bevy chooses the pipeline by the attributes of the mesh and the bones by the component, and the two then do not fit. Load the file as a `Model` for that.
- The place of the part's own entity does not move its corners. It matters for the box by which Bevy leaves out who is not seen, and `DynamicSkinnedMeshBounds` works that box out from the bones. The meshes have what it needs.
- A mesh may have 256 bones where the graphics card has no storage buffers, and any number otherwise. No part here has more than 256.
- A backend without entities can use `PartFit::matrices`, which gives what the shader multiplies a corner with, in the space of the figure.
- For a test, `nvdata_nif::figure::Figure::to_file` and `nvdata_nif::motion::Motion::to_file` make the files of a figure from code, and `Skeleton::new` makes a skeleton without one.

### Limits of figures

- What one figure may cost: a skeleton and the file of a model have at most 1024 nodes (`MAX_BONES`), with names of at most 256 bytes. A model has at most 256 parts with 256 bones each, 524,288 corners and 1,048,576 triangles, which is some 50 MB in the memory of the engine and 44 MB on the graphics card. The curves of an animation have the limit of `nvdata-nif`, 64 MiB for a file. A pose takes at most 32 KiB. What is larger is refused, like a damaged file. The numbers are guesses that no real file has tested.
- Nine numbers in a skeleton that are not quite a turn become the nearest one, and what is no turn at all becomes none. A bone that the skeleton mirrors stays mirrored whatever an animation says.
- An animation file has one animation. Of more, the first counts. Its tracks for anything but the place of a bone are left out, and nothing says so.
- Animations inside a `.nif` are not read here.
- A part without a skin whose file has no node with the name of a bone, as a hat may be, stands at the first bone. By what else such a file names its bone is not known here yet.
- Which piece of a body a part belongs to (its partitions) is not handed on.
- How a skin puts its corners is claim C6 of [the spec](../../../specs/nif/skins-and-animations.md), a `[hypothesis]`.
