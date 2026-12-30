# nvengine

The engine product, the `nvengine-` family (a placeholder prefix; the engine has no name yet). It is its own Cargo workspace in `engine/`, with its own lock file, because it is the only place that may link Bevy. Its crates are in [`engine/crates/`](../../engine/crates/), one folder per package. See [engine/README.md](../../engine/README.md).

## Crates

| Crate | Purpose |
| --- | --- |
| [`nvengine`](../../engine/crates/nvengine/) | The engine program: its verbs, the ownership check before a start, and the window that says why there is none |
| [`nvengine-app`](../../engine/crates/nvengine-app/) | The plugin wiring of the engine, and the start of its run log |
| [`nvengine-loop`](../../engine/crates/nvengine-loop/) | The engine steps the simulation: the plugins it starts from, the four stages of a frame, and what the ticks gave |
| [`nvengine-mirror`](../../engine/crates/nvengine-mirror/) | Entities that follow the simulation: one trait for each kind of row, and one plugin that runs them all |
| [`nvengine-world`](../../engine/crates/nvengine-world/) | What the plugins place in the world as entities: a placed reference at its place |
| [`nvengine-render`](../../engine/crates/nvengine-render/) | The scene of a frame as plain data, and the seam for what draws it |
| [`nvengine-places`](../../engine/crates/nvengine-places/) | What a place consists of, such as light, water and plants, from the rows of the simulation to the scene of a frame. It has the far land: which block at which level, and which ones are in memory. |
| [`nvengine-wgpu-seam`](../../engine/crates/nvengine-wgpu-seam/) | What the backend that draws and its parts share: the camera, the order of the systems, the values of a view, and one piece of shader |
| [`nvengine-wgpu-far`](../../engine/crates/nvengine-wgpu-far/) | The far land from the edge of the near cells to the horizon: land, things and trees of the blocks that `nvengine-places` chooses, cut where the near ground is drawn |
| [`nvengine-wgpu-plants`](../../engine/crates/nvengine-wgpu-plants/) | Grass and trees, moved by the gusts of the wind and lit through their leaves; the wind as a rule for whatever else swings; the settings "Grass distance", "Grass density" and "Foliage quality" |
| [`nvengine-ui`](../../engine/crates/nvengine-ui/) | Every menu as one tree of parts: what a menu is, which one is open and what has the focus. It knows no Bevy. |
| [`nvengine-ui-bevy`](../../engine/crates/nvengine-ui-bevy/) | The menus on the screen, with the pause menu and the settings page |
| [`nvengine-assets`](../../engine/crates/nvengine-assets/) | Files of the game as engine assets, with a placeholder for what is missing |
| [`nvengine-systest`](../../engine/crates/nvengine-systest/) | Test level T2 for the engine workspace: headless runs of the engine wiring |
| [`nvengine-extenders`](../../engine/crates/nvengine-extenders/) | Script function bodies that need the client, and the plugin that builds the function table |
| [`nvengine-codemod`](../../engine/crates/nvengine-codemod/) | The host for code mods: manifest, order, grants, deliveries, limits and the runtime seam |
| [`nvengine-codemod-wasm`](../../engine/crates/nvengine-codemod-wasm/) | Runs code mods that are WebAssembly components, with Wasmtime |
| [`nvengine-modsdk`](../../engine/crates/nvengine-modsdk/) | The interface between the engine and code mods (WIT) and what a mod in Rust is written with, GPL-3.0-only |
| [`nvengine-playground`](../../engine/crates/nvengine-playground/) | A small made-up world in which the author of a code mod plays it in a test, tick by tick and without the game |

Guide: [docs/extension-points.md](../extension-points.md).
