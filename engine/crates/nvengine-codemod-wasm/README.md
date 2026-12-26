# nvengine-codemod-wasm

Runs code mods that are WebAssembly components, with [Wasmtime](https://docs.wasmtime.dev/).

`WasmRuntime` implements `ModRuntime` of [`nvengine-codemod`](../nvengine-codemod/README.md), and is all that this crate offers. The rules for mods are in that crate. This one only knows how a program is run.

```rust,ignore
let mut runtime = WasmRuntime::new()?;
let started = CodeModHost::start(&mut runtime, &setup);
```

## What a program gets

Everything of the interface `host` in [`mod.wit`](../nvengine-modsdk/wit/mod.wit), and nothing else: no file, no clock, no network, no random number and no other mod. A program that wants something else is refused with the name of it.

The interface is here in its version of today and in the one before it. The manifest of a mod says for which it was built, and a program that was built for another one is refused with both numbers. What a value is differs between the two, so `src/values.rs` has a type for each, and everything else is written once.

Threads, SIMD, memories with 64 bits, several memories, exceptions and tail calls are off. A program that has them is refused. SIMD can be turned on later without a change for any mod.

## Limits

| What | How it ends |
| --- | --- |
| Steps | Each instruction is one, and one that fills or copies much is one for each byte or element. Time counts nowhere. The engine takes steps too for what it does for the program: 64 for a call, and one for each 8 bytes that cross. |
| Memory | Memories and tables count together, from the first byte that a program declares. A program that asks for more than its limit is stopped. It is not told that it got none. |
| Texts and lists | What a program hands over in one call can be as much as it may hold itself. Wasmtime looks at a length before it takes memory for it. |
| Calls inside each other | A program has 128 KiB of the stack of the thread. Four mods, as deep as each can be, fit on a thread with 1 MiB, which is what the main thread has on Windows. |
| Size | 32 MiB with what is there for a debugger, 20,000 functions, 4 MiB of code, 4,000 pieces of data and 16 instances of modules. The instructions of a function times its branches are 50 million at most, and 500 million in all functions together. A program in Rust of 3 MB with four large libraries has 16 and 165 million, and compiles in 3 seconds. The worst one that was found and is let through takes 12, and there is no way to stop that. |

A program that was stopped is thrown away, and the next call starts with a new one.

## Forgetting

`clear` throws the instance away. The next call makes a new one from the compiled program, and pays for it: 10,000 steps, one for each 8 bytes of data, one for each 256 bytes of memory, and one for each part that has to be put into place, such as a global or an entry of a table.

No code of the mod runs for that, because a program with start code is refused. Compilers write such code for a language that makes its global values before anything else, like C++ or Go. A mod in Rust has none.

One new instance and a small call take this long, on an AMD Ryzen 7 5800X3D:

| The program has | A tick | Another call in the same tick |
| --- | --- | --- |
| 64 KiB of memory | 15 µs | 0.2 µs |
| 1.1 MiB, the sample mod in Rust | 20 µs | |
| 1.25 MiB, with 300 KB of data | 120 µs | 0.2 µs |
| 12.5 MiB, with 1 MB of data | 140 µs | 0.2 µs |

A million steps, the limit of one call, take between 0.2 and 5 ms. A program of a few lines loads in 3 ms, and the sample mod in 60 ms.

## The same on every machine

The same calls give the same results and the same costs on every system. NaN has one form, and memory never differs with how Wasmtime maps it. `tests/wasm/same.rs` holds the numbers, so a system on which they are others fails its tests.

One thing can differ between two kinds of processor: how many calls inside each other fit into the 128 KiB. A program that is stopped for that on one machine can go on a little on the other one. In co-op the host of the game sees the difference in the hash of the state and repairs it.

## One component

A program is one component. One made of several with code is refused: Wasmtime copies a text from one to another without a step for it, so such a program could take any time it wants. The empty component that the tools put inside for the names of types is fine.

## Dependencies

- `wasmtime` 48 is a long-term version. It is pinned, and so are `wasmparser` and the tools of the tests, because all of them have to be of one version. Only the component model, the runtime and the compiler Cranelift are used.
- `scoped-tls-hkt` lends the host to the running program for one call, on its thread. Wasmtime only takes what lives as long as the program, and this crate has no `unsafe` code.

## Tests

- `tests/host.rs` runs the suite of `nvengine-codemod` with real components. It is the same code. Each line of a program there becomes WebAssembly.
- `tests/wasm.rs` has the programs that try to get around a limit, and compares the runtime with `mod.wit`.
- `tests/host/frame-0.4.wat` and `tests/wasm/mod-0.4.txt` are what a mod for version 0.4 was built with. They do not change any more.

All programs are written as text in the tests. No compiler for WebAssembly is needed.

Guide: [docs/extension-points.md](../../../docs/extension-points.md).
