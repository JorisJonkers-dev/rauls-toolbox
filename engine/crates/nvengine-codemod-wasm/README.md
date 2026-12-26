# nvengine-codemod-wasm

Runs code mods that are WebAssembly components, with [Wasmtime](https://docs.wasmtime.dev/). It also runs mods that are only text, with an interpreter that the engine brings.

`WasmRuntime` implements `ModRuntime` of [`nvengine-codemod`](../nvengine-codemod/README.md). The rules for mods are in that crate. This one only knows how a program is run.

```rust,ignore
let mut runtime = WasmRuntime::new()?;
let started = CodeModHost::start(&mut runtime, &setup);
```

## What a program gets

Everything of the interface `host` in [`mod.wit`](../nvengine-modsdk/wit/mod.wit), and nothing else: no file, no clock, no network, no random number and no other mod. A program that wants something else is refused with the name of it.

The interface is here in its version of today and in the one before it. The manifest of a mod says for which it was built, and a program that was built for another one is refused with both numbers. What a value is differs between the two, so `src/values.rs` has a type for each, and everything else is written once.

Threads, SIMD, memories with 64 bits, several memories, exceptions, references that a collector looks after, and tail calls are off. A program that has them is refused. SIMD can be turned on later without a change for any mod.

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

## Mods that are text

For a mod in a language like Luau, the engine brings the interpreter. It is one component for all mods of the language, and it is compiled once. The [design](../../../docs/design/code-mods.md#mods-that-are-text-p62-p63-p70) says why it is a component. The list `INTERPRETERS` is empty today, so no such mod runs yet.

```rust,ignore
runtime.bring(&interpreter)?; // Takes seconds, once for each start of the program.
let made = runtime.picture(&manifest, &files, budget.memory_bytes)?; // Once for each version of a mod.
let loaded = runtime.load(&manifest, &made.bytes, &names, budget); // The picture in place of a program.
```

### What an interpreter has to be

- **A component like a mod**, built for `mod.wit` of this engine, with the four functions of [`interpreter.wit`](wit/interpreter.wit) next to those of a mod. It gets what a mod gets and nothing else, and has no code that runs when it is loaded.
- **On the list**, with the digest of its program and with its limits. `WasmRuntime::knowing` takes another list, for tests and for trying one.
- **All that it knows is in its memory.** Its globals are not in a picture. After `read` it has to be as it is after `place` and `lay`, or the mod gets no picture: `picture` lays each new one into an instance and compares the whole memory.

The world to build it for is that of a mod and the interface `picture`:

```wit
world interpreter {
    include nvengine:code-mod/code-mod@0.5.0;
    export picture;
}
```

`wit-bindgen c` and `wasm-tools component new` build one from C or C++. The one thing that they do not give is `cabi_realloc`, the function by which the engine asks for room: after `place` it has to give the place that was named there. Luau 0.748 and mruby were built in this way by hand and run here, with a small piece of C that knew no functions of the game.

### The picture

`read` gets the files of the mod, runs what stands outside its functions, and can say in words why it cannot read them. It cannot call the engine, because there is no game when a mod is installed. The picture is what the memory then has that a fresh interpreter has not:

| Bytes | What |
| --- | --- |
| 8 | `nvpict`, and the version of the form |
| 32 | The SHA-256 of the interpreter |
| 4 + 4 | How many pages of 64 KiB the memory has, and how many pieces follow |
| 4 + 4 + n | Each piece: its place, its length and its bytes, in the order of their places |
| 32 | The SHA-256 of everything before it |

All numbers have the lowest byte first. The same text gives the same picture on every system.

Its bytes are not trusted, and their digest only shows damage. Whoever writes a picture himself can put anything into the memory of the interpreter for his own mod. That gives him what he has with a compiled mod: the same functions, permissions, steps and memory.

### What it may take

| What | Whose limit | How it ends |
| --- | --- | --- |
| Compiling the interpreter | `compile`, instead of the limits of a mod | It is not taken |
| Its own memory | `memory_bytes`, on top of what the mod may hold. Only what is above it is reported as memory of the mod | The mod is stopped |
| The bytes of a picture | `picture_bytes` | The mod has no picture, or is not loaded |
| Reading a mod | `read_steps`, and the memory of a mod | It has no picture |
| A new instance | `ready_steps`. They are in no cost of the mod: `MadePicture` has them, for Raul to show | It has no picture, or the call fails |
| A call | The budget of the mod, where `instructions_per_step` instructions are one step | The mod is stopped, as every other |

`InterpreterLimits::LARGEST` is the most that any language of the [trials](../../../docs/research/languages-in-the-sandbox-2026-12-26.md) needed. An interpreter on the list gets the numbers that it needs itself.

The steps for a new instance are 10,000, one for each 8 bytes of the data of the interpreter and of the picture, one for each 256 bytes of memory, one for each part, and the instructions of `place` and `lay` with 64 for each call. The size of the data comes from the program and not from Wasmtime: where Wasmtime shares the data instead of copying it, which it does on Linux only, it counts none. `src/runtime/tests.rs` compares both ways.

The larger the number of instructions for a step, the longer a mod that never ends can hold up the game: with 100 of them, a million steps are 11 ms for a loop in Luau and 36 ms in mruby, on an AMD Ryzen 7 5800X3D that had other work too.

Exceptions are on, because the interpreters of Luau and Ruby raise errors with them. Wasmtime needs a collector for them, and gets the one that never collects: what was thrown stays until the instance is gone, and counts as memory. An interpreter has an engine of Wasmtime for itself, so nothing of this changes for the program of a mod.

## The same on every machine

The same calls give the same results and the same costs on every system. NaN has one form, and memory never differs with how Wasmtime maps it. `tests/wasm/same.rs` holds the numbers, so a system on which they are others fails its tests.

One thing can differ between two kinds of processor: how many calls inside each other fit into the 128 KiB. A program that is stopped for that on one machine can go on a little on the other one. In co-op the host of the game sees the difference in the hash of the state and repairs it.

## One component

A program is one component. One made of several with code is refused: Wasmtime copies a text from one to another without a step for it, so such a program could take any time it wants. The empty component that the tools put inside for the names of types is fine.

## Dependencies

- `wasmtime` 48 is a long-term version. It is pinned, and so are `wasmparser` and the tools of the tests, because all of them have to be of one version. Only the component model, the runtime, the compiler Cranelift and, for the exceptions of an interpreter, the collector `gc-null` are used.
- `nvbase-digest` has the digests of interpreters and pictures.
- `scoped-tls-hkt` lends the host to the running program for one call, on its thread. Wasmtime only takes what lives as long as the program, and this crate has no `unsafe` code.

## Tests

- `tests/host.rs` runs the suite of `nvengine-codemod` with real components. It is the same code. Each line of a program there becomes WebAssembly.
- `tests/interpreted.rs` runs the same suite once more, with mods that are text beside a made-up interpreter. The answers, the steps and the refusals have to be the same.
- `tests/wasm.rs` has the programs that try to get around a limit, and compares the runtime with `mod.wit` and `interpreter.wit`. What is special about interpreters and pictures is in `tests/wasm/pictures.rs`.
- `tests/host/frame-0.4.wat` and `tests/wasm/mod-0.4.txt` are what a mod for version 0.4 was built with. They do not change any more.

All programs are written as text in the tests. No compiler for WebAssembly is needed.

Guide: [docs/extension-points.md](../../../docs/extension-points.md).
