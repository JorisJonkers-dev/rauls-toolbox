# What Luau, Python and Ruby cost in the sandbox

Date: 2026-12-26. Status: research note for Task #639. It has the results of the trials T1 to T6 of
[making-mods.md](../design/making-mods.md). It says what the numbers speak for and against; every choice stays with the
owner.

Everything here was measured from the outside: a tool was fetched, built and run. No code of a tool was read, and
nothing of the trials is in the repository. A sentence without a tag is a result of these trials. `[documented]` names a
page, `[repo]` a file of this repository, `[hypothesis]` a reason that was not tested.

## In short

| Trial | Result |
| --- | --- |
| T1, Luau, the budget | **Passes with two rules, and prices of ours for the library.** The interrupts are the same count in a build for x86-64 and in one for wasm32, when the collector never runs in a state and the level of the compiler is fixed. A second real processor was not at hand. With the collector at work the count differs even between two runs on one machine. A plain search for a long text runs for 5.9 seconds without one interrupt |
| T1, a new state in every tick | 0.30 ms for a small mod with 300 functions of the engine, 0.53 ms for a mod of 100 KiB |
| T2, Luau, the order | **Fails as it comes.** A table with tables, functions, threads or buffers as keys is walked in another order in each run on x86-64, and in one more on wasm32. Texts and numbers are walked in one order, and the hash of a text has no seed |
| Luau in a component | Works, and has the order and the budget by construction. A tick costs 0.21 ms and 0.62 ms for the same two mods. It needs exceptions of WebAssembly, and higher limits on branches and pieces of data |

Today's host takes the mod in Rust and refuses every interpreter, each time first for "functions with too many branches
to compile".

## How it was measured

- **Machine**: AMD Ryzen 7 5800X3D, 8 cores and 16 threads, 46 GB, Linux 7.3.6. Rust 1.100.1, GCC 16.2.0. No processor
  of another kind was at hand; the second kind is wasm32, run by Wasmtime.
- **Host**: `nvengine-codemod-wasm` of this repository, used by path from a small program outside it, with Wasmtime
  48.0.12 and the limits of today. For a program that this host refuses there was a second build: a copy of the crate
  with higher limits (512 MiB, 200,000 functions, 256 MiB of code, 50 G and 500 G of work in branches, 400,000 pieces of
  data, 256 instances) and with exceptions on. Nothing else in it was changed. It counts steps and memory and makes a
  new instance in the same way. Below it is the *widened host*.
- **Quiet**: other builds ran on the machine that afternoon, so no whole minute was free. The program waited before each
  series until at most 4 of the 16 threads were busy, and took the series again when more than 5.5 were busy during it,
  its own one included. Before the 216 series that were kept, the others used 2.6 threads in the middle.
- **Times** are least / middle / most. A series has 100 repetitions or more, and fewer where the text says so. Steps,
  sizes and memory do not depend on the load, and were the same in every repetition; the program stops when one differs.
- **The five works**, written alike in each language:

| Work | What it does |
| --- | --- |
| nothing | The mod is called and gives a number |
| the lamp | One value of the engine is read, and one is set |
| a loop | 1,000 turns of a sum, a product and a remainder |
| a table | 100 texts are built, put into a table, sorted and joined, and 100 numbers are added |
| errors | Ten errors are raised and caught. In Rust they are results, not a panic, so its number compares with nothing |

### The tools

Each came from its project's own page. The checksum is that of the archive or of the crate. None of them came into the
repository.

| Tool | From | Licence | SHA-256 |
| --- | --- | --- | --- |
| wasi-sdk 35 | `github.com/WebAssembly/wasi-sdk` | Apache-2.0 | `92848e3c1e3ba924d88489232ab916af7e7ff143ae9dd5f0e437ee0ba4e88d72` |
| wasm-tools 1.264.0 | `github.com/bytecodealliance/wasm-tools` | Apache-2.0 or MIT | `cd8f0476b2cf39b5ea938b1617cfd26b288323049ba623db111b49da718fd4a1` |
| wit-bindgen 0.64.1 | `github.com/bytecodealliance/wit-bindgen` | Apache-2.0 or MIT | `89a947e25c2d5916e58c5d26a9e5c1e075844c5002644b1c37cf81be62a2558f` |
| Wasmtime 48.0.12, with `wasmtime wizer` | `github.com/bytecodealliance/wasmtime` | Apache-2.0 | `192000198d9ea5b543d4a4d8623fe222ac6648ee75537cb040a0677334d128d3` |
| Luau 0.748, in the crate `luau0-src` 0.24.1 | `crates.io` | MIT | `ab2f621c6f730cd6bce953ba86144e1c3acd1e7b4f0032bfac14d31ea2c9fb34` |
| `mlua` 0.12.3 | `crates.io` | MIT | `b9d9ed6deb2d17dbd89b71140f7fb8c6a3e5d897cd1bbc82ffaec1658bed6983` |

### How a component was made

`wit-bindgen c` writes the glue for `mod.wit`. The interpreter, the glue and the text of the mod are linked by `clang`
of wasi-sdk as a library (`-mexec-model=reactor`). Every WASI function that is still asked for gets a stub that gives an
error; the seed of random numbers gets fixed bytes and the clock a fixed time. `wasmtime wizer` starts the interpreter,
loads the mod and writes the memory back into the program: that is the *picture*. `wasm-tools component new` makes the
component. It asks for the interface of a code mod and for nothing else.

## What today's limits say

The bold numbers are over the limit of today `[repo: engine/crates/nvengine-codemod-wasm/README.md]`. "Work in branches"
is the number of instructions of a function times its branches, by which the host refuses what would take long to
compile.

| | Size | Functions | Code | Work in branches, one function / all | Pieces of data | Instances | Memory | Steps of a new instance |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| **Limit today** | 32 MiB | 20,000 | 4 MiB | 50 M / 500 M | 4,000 | 16 | 16 MiB | 1 M in one call |
| Rust | 0.06 MiB | 139 | 0.04 MiB | 0.5 M / 1.7 M | 4 | 4 | 1.1 MiB | 16,228 |
| Luau, 300 functions of the engine | 1.3 MiB | 2,259 | 0.9 MiB | **105 M** / 240 M | **4,626** | 4 | 0.7 MiB | 65,337 |
| The same with a mod of 100 KiB | 3.4 MiB | 2,259 | 0.9 MiB | **105 M** / 240 M | **10,004** | 4 | 3.0 MiB | 367,399 |

These limits guard the compiler against the program of a stranger. An interpreter that the engine brings is no stranger:
it is one file with a known digest. So limits that are raised for it need not be raised for any mod.

## What each language costs

In the widened host; Luau has 300 functions of the engine. First the steps of one call when the instance is there
already, then the times.

| Steps of one call | nothing | the lamp | a loop | a table | errors |
| --- | --- | --- | --- | --- | --- |
| Rust | 90 | 1,769 | 17,597 | 278,461 | 235 |
| Luau | 1,308 | 2,936 | 396,736 | 489,187 | 85,354 |

| Microseconds | Load and compile, 5 times | A new instance | the lamp | a loop | a table | errors |
| --- | --- | --- | --- | --- | --- | --- |
| Rust | 68 / 68 / 75 ms | 13 / 17 / 52 | 0.8 / 1.0 / 1.5 | 4.0 / 4.1 / 5.3 | 20 / 21 / 43 | 0.3 / 0.4 / 0.6 |
| Luau | 1,638 / 1,662 / 1,762 ms | 209 / 213 / 444 | 1.0 / 1.1 / 3.1 | 24 / 24 / 46 | 36 / 37 / 82 | 19 / 19 / 40 |

Every tick begins with a new instance (P1), so the second column comes on top once in each tick in which the mod is
called. A mod without news is not called `[repo: engine/crates/nvengine-codemod/src/host.rs]`. A tick of 60 in a second
is 16.7 ms long.

**Copy on write.** The host switches off the way in which Wasmtime shares the pages of a picture until they are written,
because it changes the number of steps from one system to the next
`[repo: engine/crates/nvengine-codemod-wasm/src/runtime.rs]`. A new instance and one call that does nothing, in
microseconds:

| | As the host does it | With copy on write |
| --- | --- | --- |
| Rust | 16 / 16 / 41 | 18 / 18 / 38 |
| Luau, 300 functions of the engine | 209 / 211 / 240 | 32 / 33 / 81 |
| The same with a mod of 100 KiB | 601 / 636 / 875 | 36 / 37 / 76 |

## Luau (T1, T2)

The same Luau 0.748 was built twice, for x86-64 with GCC and for wasm32 with clang, and ran the same programs. The text
compiles to the same bytecode, byte for byte, in both.

### Do interrupts count steps?

| Program | Collector at work, 30 runs on x86-64 | wasm32, 10 runs | Collector stopped, 50 runs on x86-64 and 20 on wasm32 |
| --- | --- | --- | --- |
| 300,000 short texts, nothing kept | 300,001 to 300,011 | 300,002 | 300,001, always |
| The same, and first a loop of 1,000 turns makes 1,000 tables that are kept | 301,001 to 301,089 | 301,004 to 301,033 | 301,001, always |
| 300,000 tables, all kept | 300,004 to 300,008 | 300,002 to 300,005 | 300,001, always |
| 100,000 turns of a loop | 100,001 | 100,001 | 100,001, always |
| A function that calls itself, 8,361 calls | 16,723 | 16,723 | 16,723, always |
| 2,000 numbers sorted with a function | 25,953 | 25,953 | 25,953, always |
| 200,000 small tables with a text each | 200,162 | 200,081 to 200,083 | 200,001, always |

- **With the collector stopped the interrupts are a count**, about one for each turn of a loop and each call. The two
  builds agreed on each of the 13 programs that do work, among them closures, coroutines, errors, texts and garbage. It
  was stopped when the state was made and never ran. That fits a state that lives for one tick. For a state that is
  kept, with a collector that runs between two ticks, nothing was measured. That a real second processor gives the same
  count is a `[hypothesis]`: both builds ran on the same one.
- **With it at work they are none** as soon as a program makes much garbage, not even on one machine. It is not the
  addresses: the program for wasm32 has the same ones in every run, and its count changes too. Most likely the pace of
  the collector follows the time `[hypothesis]`.
- The price: what a mod throws away stays until the tick ends. The last program of the table takes 26.8 MB on x86-64 and
  22.5 MB on wasm32. The limit on memory ends such a mod, and after the tick the memory is gone anyway (P1).
- A limit on memory in bytes is **not** the same in the two builds, as these numbers say. At the limit a script gets the
  error "not enough memory" and can catch it. So a mod that comes near the limit could go on in two ways on two
  machines. The host has to end the tick for that mod at the first such error, and even then only a budget of steps that
  ends it earlier is the same everywhere.
- The count changes with the level at which the text is compiled. The level and the version of the compiler belong to
  the digest of the runtime.

### Calls of the library that take long

One call each, at least 5 times. A dash means that none came but those at the start.

| Call | Interrupts | Milliseconds |
| --- | --- | --- |
| A pattern of four stars, 50 bytes | 3,795,013 | 50 / 50 / 51 |
| The same, 100 bytes | 101,158,773 | 1,297 / 1,320 / 1,334 |
| A pattern of two stars, 500 bytes | 21,210,003 | 266 / 270 / 280 |
| A pattern of one star, 10,000 bytes | 50,025,003 | 625 / 642 / 647 |
| `gsub` of 1 MiB by a text | 1,048,579 | 21 / 24 / 29 |
| **A plain search for 100 KB in 4 MiB** | - | 5,856 / 5,878 / 5,879 |
| The same for 10 KB | - | 420 / 421 / 430 |
| The same for 1 KB | - | 66 / 67 / 70 |
| `split` of 4 MiB at a text of 10 KB | - | 401 / 403 / 405 |
| `table.sort` of 500,000 numbers | - | 49 / 49 / 51 |
| `table.sort` of 100,000 texts | - | 19 / 19 / 22 |
| `split` of 200,000 commas | - | 5.8 / 5.8 / 7.0 |
| `reverse` of 4 MiB | - | 5.4 / 5.5 / 7.4 |
| `upper` of 4 MiB, and `utf8.len` | - | 3.1 / 3.2 / 4.0, and 3.8 / 4.2 / 5.0 |
| `table.concat` of 200,000, `table.create` of 900,000, `rep` to 8 MiB | - | 2 each |
| `table.insert` at the front of 500,000, `table.find`, `clone`, `move`, `buffer.fill`, `buffer.create`, `format`, two texts joined or compared | - | Under 2 each |

- **A search with a pattern can be stopped**: it calls the interrupt all the time. No limit on the length of its text
  would hold it: 100 bytes are enough for 100 million interrupts.
- **The others cannot**, and no count of interrupts sees them. The limit on memory holds most of them: with 16 MiB they
  end within 51 ms. **It does not hold a plain search for a long text**, whose time grows with the length of both: 100
  KB in 4 MiB took 5.9 seconds, without one interrupt.
- So each such call needs a price by the length of what goes in, and the plain search one by both lengths. That is a
  wrapper of ours around those functions.

### A new state in every tick

500 times each, through `mlua`, in microseconds. The mod is the five works; the second one has 100 KiB more of
functions.

| | No function of the engine | 300 functions | 300 functions, a mod of 100 KiB |
| --- | --- | --- | --- |
| A new state | 69 / 74 / 324 | 240 / 251 / 624 | 249 / 257 / 474 |
| Load the compiled mod and run its top | 3.0 / 3.2 / 17 | 3.1 / 3.5 / 21 | 172 / 176 / 273 |
| Throw the state away | 12 / 13 / 32 | 44 / 47 / 111 | 89 / 91 / 175 |
| **All of it, with the lamp** | 85 / 91 / 369 | 289 / 302 / 696 | 513 / 526 / 798 |
| Memory with the mod | 538 KiB | 688 KiB | 1,152 KiB |
| Keep the state, and give the mod new globals only | 3.5 / 3.7 / 34 | 2.8 / 5.6 / 43 | 147 / 158 / 919 |

- Ten small mods that are called in every tick cost 3 ms of the 16.7 ms of a tick, before they do anything.
- Most of it is the 300 functions. The last row keeps them. Six ways to leave something behind for the next tick were
  tried: the sandbox mode refused five, and the sixth went with the mod's own globals. It is cheap, but P1 then rests on
  our own code and on that of Luau, and no longer on memory that is gone.
- Compiling the mod of 100 KiB takes 5.7 ms and is done once.
- The works in that state, in microseconds: the lamp 0.2 / 0.2 / 8.6, a loop 18 / 18 / 39, a table 19 / 20 / 57, errors
  18 / 23 / 54.

### The order of a table

24 keys of each kind were put into a table and walked, 200 runs on x86-64 and 20 on wasm32.

| Keys | The order |
| --- | --- |
| Texts, numbers, whole numbers, vectors | One order, in every run and in both builds. The hash of a text has no seed |
| Tables, functions, threads, buffers | On x86-64 another order in each of the 200 runs. On wasm32 one order, another one than on x86-64 |

- With all memory of the state taken from one fixed address, 100 runs on x86-64 gave one order. That shows the reason,
  the address of the key. It is one way out, but every machine has to have that address free, and it was tried on one
  kind of processor only.
- Other things that differ between two runs or two builds: `math.random` before a seed is set, `tostring` of a table or
  a function (it shows an address), `os.clock`, and the last digits of `math.sin`, `exp` and others. Seeded,
  `math.random` gave the same numbers in both builds.

### The interpreter in a component

It works. It needs exceptions of WebAssembly, by which Luau raises its errors when clang builds it; Wasmtime lists them
in its first tier `[documented: docs.wasmtime.dev/stability-wasm-proposals.html]`. The host keeps them off today.

| | New native state, 300 functions | New instance of the component, 300 functions |
| --- | --- | --- |
| Small mod, one tick with the lamp | 289 / 302 / 696 µs | 212 / 215 / 327 µs |
| Mod of 100 KiB, one tick with the lamp | 513 / 526 / 798 µs | 597 / 622 / 829 µs |
| A loop, when it is there | 18 / 18 / 39 µs | 24 / 24 / 46 µs |
| A table and texts, when it is there | 19 / 20 / 57 µs | 36 / 37 / 82 µs |
| The same order and count on every machine | Only by rules of ours | By construction |
| Budget | Interrupts, and prices of ours for the library | Steps, library included |

So P1 costs about the same in both. While a mod works, the component takes a third longer in a loop and almost twice as
long with texts. It needs no fixed address, no rule for the collector and no price list. With copy on write, in the
table above, a tick would cost it 0.04 ms also for the mod of 100 KiB, less than a tenth of a new native state.

### What it means for P62

- For the engine: T1 passes, with a collector that never runs, one version and level of the compiler, and prices for the
  library. The plain search needs one before anything else.
- Against it: T2 fails as Luau comes. To pass, the state has to live at one address on every machine, all with addresses
  of the same width, or a table must refuse such keys. The first was tried on one machine, the second not at all.
  Whether `mlua` can take memory from a place of ours was not looked up. With it come an own `math`, a seed, and
  `os.clock` and addresses taken away.
- For the component: it works once exceptions are on and two limits are raised. Order, count, seed, clock and `math` are
  then the same everywhere without a rule of ours, because all of it is inside the program.

## Not tried

- A processor of another kind, such as arm64, or another system than Linux.
- Mods larger than 100 KiB, many mods at once, and the drawing of a frame beside them.
- How any of these behaves with a hostile mod, beyond the limits that are named here.

## To repeat it

Take the tools of the table, check their checksums, and put everything into a folder outside the repository.

1. Write a program that depends on `nvengine-codemod-wasm` and `nvengine-codemod` by path. It loads a component with the
   limits of the host, calls it for the five works, and prints steps, memory and times. A mod that answers `on-hook`
   with a number for the work is enough; its host has two functions, one that reads and one that sets.
2. For the widened host copy the crate and raise the numbers that "How it was measured" names, and switch exceptions on.
3. Luau: `clang++ --target=wasm32-wasip1 -O2 -fwasm-exceptions -mllvm -wasm-use-legacy-eh=false` for its library and the
   glue; link with `-mexec-model=reactor -lunwind`; `wasmtime wizer -W exceptions=y`. For the counts, set the callback
   `interrupt` to add one, and compare the program for x86-64 with the one for `wasm32-wasip1` under `wasmtime run`,
   with and without `lua_gc(L, LUA_GCSTOP, 0)`.
