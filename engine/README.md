# engine

The engine product, the `nvengine-` family (a placeholder prefix; the engine has no name yet). This folder is its own Cargo workspace with its own lock file, because it is the only place that may link Bevy. It path-depends on the root crates of the `nvbase`, `nvdata`, `nvdiag`, `nvplay` and `nvsim` families and on nothing else from the root.

Every crate is one folder in `crates/`, named like its package. They are in four areas of [`areas.toml`](../areas.toml), which also names the crates that the design plans and nobody has written yet:

| Area | Holds |
| --- | --- |
| `engine-app` | The engine program, its plugin wiring and its tests, and the client: files of the game, the mirror of the simulation, drawing, sound, input, menus, settings |
| `engine-modding` | Extender functions, the code-mod host and its SDK, the host of plugin DLLs |
| `engine-net` | Relay and lobby servers |
| `engine-ffi` | Bindings to C++ libraries, outside the default build |

Run Cargo from this folder, or pass `--manifest-path engine/Cargo.toml`.
