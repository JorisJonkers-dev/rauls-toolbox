# engine

The engine product, the `nvengine-` family (a placeholder prefix; the engine has no name yet). This folder is its own Cargo workspace with its own lock file, because it is the only place that may link Bevy. It path-depends on the root crates of the `nvbase`, `nvdata`, `nvplay` and `nvsim` families and on nothing else from the root.

| Folder | Holds |
| --- | --- |
| `app/` | The engine program and its plugin wiring |
| `client/` | Rendering, audio, input, UI, settings |
| `mods/` | Extender functions, the code-mod host and its SDK |
| `net/` | Relay and lobby servers |
| `ffi/` | Bindings to C++ libraries, outside the default build |

Run Cargo from this folder, or pass `--manifest-path engine/Cargo.toml`.
