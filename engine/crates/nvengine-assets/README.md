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

- There are converters for DDS and for the geometry of NIF. The one of the sounds is in [nvengine-audio](../nvengine-audio). Animations have none yet.
- A model rests. Shapes that a skeleton moves, particles and movement are left out, and nothing says so yet: `nvdata-nif` names them, and `AssetReport` has files only.
- Of the textures of a model only the one with the colours is used. The others belong to the material of the game, which is not made yet.
- That the colours of vertices are stored like those of a texture is a `[hypothesis]`.
- Textures repeat, whatever the file says.
- Alpha is tested for "greater" and "greater or equal" only. A part with another comparison is drawn as if it had none.
- A cube map gives its first side only, because `nvdata-dds` does not say that a file is one.
- A texture with the newer DDS header (BC7) gives its largest level only, without the smaller ones.
- One file has at most 512 MiB. The number is a guess that no real file has tested.
- `nvengine-app` does not list the group yet. Its line comes with the first crate that shows an asset.

Design: [docs/design/engine-side.md](../../../docs/design/engine-side.md), section Assets.
