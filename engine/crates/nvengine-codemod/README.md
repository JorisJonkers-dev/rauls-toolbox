# nvengine-codemod

The host for code mods: programs by mod authors that the engine runs in a sandbox.

This crate holds everything that does not depend on the sandbox technology.

| Item | Purpose |
| --- | --- |
| `Manifest`, `parse_manifest` | The `mod.toml` a mod ships, and its rules: id, licence, plain program file name, no permission twice |
| `license_is_compatible` | Whether an SPDX expression names only licences compatible with GPL-3.0 |
| `InterfaceVersion` | The version of the interface, and whether this host runs a mod built for another one |
| `Permission`, `Policy` | What a mod asks for and what the player grants. Nothing is granted by default. |
| `Budget`, `Usage` | What one call may cost and what it did cost |
| `ModRuntime`, `ModInstance`, `HostCalls` | The seam: the one trait a sandbox technology implements |
| `CodeModHost` | Loads mods through a runtime and calls them inside policy and budget |

The host is headless: it links no Bevy and needs no game.

## Promises of the host

- The runtime sees a program only after the manifest, the interface version, the permissions and the id all pass.
- A mod never gets a permission the policy does not grant, and never more budget than the policy allows.
- Every host function checks the calling mod's permissions.
- A mod whose call fails or goes over budget is disabled and not called again. The usage a runtime reports is checked again by the host.

`tests/host.rs` shows each promise with a fake runtime. A real runtime must pass the same tests.

## No real runtime yet

Neither WebAssembly components (Wasmtime) nor Luau is linked. Wasmtime brings a large dependency tree into the engine lock, and it was not added before its licences, advisories and the 7-day registry rule have been checked in a pull request of its own (label `deps`). Until then the `ModRuntime` trait is the whole seam and the tests use the fake. No mod can run in the engine today.

Guide: [docs/extension-points.md](../../../docs/extension-points.md).
