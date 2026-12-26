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
| T3, CPython by `componentize-py` | **Works, and asks for nothing outside.** 16.5 MiB, 10.9 MiB of memory, 1.6 ms for a new instance. Four limits of today's host refuse it, and two names that hold only types. The same mod made twice gives two different programs |
| T4, RustPython | **Builds, and asks for nothing.** 15.0 MiB and 8.0 MiB of memory without its library, 26.8 MiB and 16.8 MiB with it. 0.6 ms for a new instance, and about twice as slow as CPython at work. With the library `random`, `dataclasses` and three more still do not load |
| T5, mruby | **Works.** 1.4 MiB, 0.44 MiB of memory, 0.24 ms for a new instance, no code that runs at load. It needs exceptions of WebAssembly, and higher limits on branches and pieces of data |
| T5, CRuby | **Works, with every import closed.** 8.0 MiB, 1.2 ms for a new instance, and 23 to 30 MiB of memory by what it is given; 16 are too few. No exceptions. It is over today's limits on branches, code, pieces of data and memory |
| T6, one interpreter for many mods | **Works** for mruby, Luau, RustPython and CRuby: compiled once, and then the picture of a mod is made in 0.5 to 132 ms. CPython was not tried in this way. The host has to take a picture as data, which it cannot today |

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
| `componentize-py` 0.26.0 | `github.com/bytecodealliance/componentize-py` | Apache-2.0; the CPython inside it has the PSF licence | `8a65cb80f5cbb0667ec9b696cefdd4aa46d74451c35133469bcc1ec1fdbfe509` |
| `rustpython-vm` 0.6.0 | `crates.io` | MIT | `0f5e6290260601ddbba6cbe917df9d24725aa6664f61c5bdc1ba24db9c81f346` |
| mruby 4.1.1 | `github.com/mruby/mruby` | MIT | `6cda5e4653568443f92006a0e46febd746098bd789ebac1feafa2498b953f299` |
| CRuby 4.0, in ruby.wasm 2.10.1, `minimal` for WASI preview 1 | `github.com/ruby/ruby.wasm` | ruby.wasm MIT; CRuby two-clause BSD or its own terms | `7df3dd3f72bbda49604d196cf662fed57f40d92daad5b995bf5bc7ab9dde249a` |
| Binaryen 134, for `wasm-opt --asyncify` | `github.com/WebAssembly/binaryen` | Apache-2.0 | `1d36402f83ccef82f7d53ed5cc4a1f55b73b4e9e141e469397cdcdc33d46f6dd` |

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
| CPython | 16.5 MiB | 13,996 | **6.5 MiB** | **681 M** / **1,427 M** | 1,552 | **39** | 10.9 MiB | **2,474,298** |
| RustPython, no library | 15.0 MiB | 16,412 | **10.6 MiB** | **920 M** / **1,918 M** | **10,004** | 4 | 8.0 MiB | 742,846 |
| RustPython, with its library | 26.8 MiB | **22,474** | **13.7 MiB** | **920 M** / **2,045 M** | **10,004** | 4 | **16.8 MiB** | **1,947,151** |
| mruby, core only | 0.7 MiB | 1,615 | 0.5 MiB | **153 M** / 248 M | 3,788 | 4 | 0.3 MiB | 51,317 |
| mruby, with its library | 1.4 MiB | 2,203 | 1.1 MiB | **210 M** / 422 M | **7,033** | 4 | 0.4 MiB | 79,338 |
| CRuby | 8.0 MiB | 6,031 | **6.0 MiB** | **2,021 M** / **7,134 M** | **14,284** | 4 | **30.2 MiB** | 471,315 |

These limits guard the compiler against the program of a stranger. An interpreter that the engine brings is no stranger:
it is one file with a known digest. So limits that are raised for it need not be raised for any mod.

## What each language costs

In the widened host; Luau has 300 functions of the engine. First the steps of one call when the instance is there
already, then the times.

| Steps of one call | nothing | the lamp | a loop | a table | errors |
| --- | --- | --- | --- | --- | --- |
| Rust | 90 | 1,769 | 17,597 | 278,461 | 235 |
| Luau | 1,308 | 2,936 | 396,736 | 489,187 | 85,354 |
| CPython | 28,608 | 81,634 | 1,453,663 | 713,933 | 72,749 |
| RustPython | 13,858 | 95,290 | 3,885,074 | 1,351,931 | 115,820 |
| mruby, with its library | 3,669 | 8,804 | 3,044,289 | 1,422,042 | 102,212 |
| CRuby | 4,539 | 7,689 | 1,788,184 | 1,300,063 | 238,759 |

| Microseconds | Load and compile, 5 times | A new instance | the lamp | a loop | a table | errors |
| --- | --- | --- | --- | --- | --- | --- |
| Rust | 68 / 68 / 75 ms | 13 / 17 / 52 | 0.8 / 1.0 / 1.5 | 4.0 / 4.1 / 5.3 | 20 / 21 / 43 | 0.3 / 0.4 / 0.6 |
| Luau | 1,638 / 1,662 / 1,762 ms | 209 / 213 / 444 | 1.0 / 1.1 / 3.1 | 24 / 24 / 46 | 36 / 37 / 82 | 19 / 19 / 40 |
| CPython | 9,443 / 9,706 / 10,113 ms | 1,512 / 1,586 / 3,997 | 13 / 13 / 32 | 127 / 129 / 206 | 86 / 88 / 185 | 11 / 11 / 494 |
| RustPython | 13,695 / 14,055 / 14,088 ms | 549 / 620 / 1,294 | 15 / 16 / 59 | 297 / 301 / 684 | 155 / 158 / 352 | 14 / 15 / 34 |
| mruby, with its library | 2,033 / 2,043 / 2,137 ms | 233 / 242 / 448 | 2.3 / 2.5 / 6.1 | 796 / 817 / 1,060 | 273 / 278 / 502 | 26 / 27 / 59 |
| CRuby | 12,156 / 12,243 / 12,459 ms | 1,079 / 1,164 / 1,895 | 2.3 / 2.4 / 6.3 | 173 / 175 / 243 | 157 / 159 / 357 | 44 / 45 / 153 |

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
| CPython | 1,529 / 1,588 / 2,189 | 716 / 725 / 994 |
| RustPython | 559 / 606 / 742 | 82 / 87 / 139 |
| mruby, with its library | 237 / 241 / 330 | 36 / 39 / 110 |
| CRuby | 1,093 / 1,149 / 1,946 | 1,102 / 1,159 / 2,867 |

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

## Python (T3, T4)

### CPython by componentize-py

`componentize-py -d mod.wit -w code-mod componentize --stub-wasi app -o mod.wasm` takes 0.7 seconds (709 / 733 / 11,847
ms in 11 runs, one of them slow for a reason that was not looked for) and gives one component with the interpreter, the
library and the mod in it.

- **It asks for nothing outside.** With `--stub-wasi` it wants the interface of a code mod, and two names that hold only
  types (`componentize-py:init/types` and `symbols`), which a host has to let through. Without the flag it wants 26
  interfaces of WASI. A mod that asks for a file, a folder or the time is stopped with a trap.
- **Four limits of today refuse it**: branches, code, instances (it is 38 modules) and the steps of a new instance. So
  do the two names. Its memory of 10.9 MiB fits in 16 MiB, and it needs no exceptions.
- About half of the steps of a new instance is the host's own price for its parts, which it multiplies by the 39
  instances.
- With 25 more modules of the library imported: 18.5 MiB, 12.9 MiB of memory and 2,754,359 steps, 1,681 / 1,739 / 2,754
  µs for a new instance. All of them were there, `json`, `re`, `random`, `dataclasses`, `datetime` and `decimal` among
  them.
- **The same mod made twice is not the same mod.** Three of three makings gave other bytes, and in the program another
  hash of one text, another order of one set and another first number of `random`, also with `PYTHONHASHSEED=0`. A
  dictionary kept the order of insertion. So every player needs the same file, made once by the author or by us, unless
  the tool learns to take a fixed seed.

### RustPython

`rustpython-vm` 0.6.0 builds for `wasm32-unknown-unknown` in about a minute and a half, on conditions:

- As released it does not build. Five crates `rustpython-ruff_*` have to go back from 0.16.10 to 0.16.5, and for the
  library `malachite-bigint` from 0.15.0 to 0.12.0.
- The seed of random numbers has to be given, `--cfg getrandom_backend="custom"`. Then it asks for nothing but the
  interface.

| | Without the library | With it |
| --- | --- | --- |
| Size, code | 15.0 MiB, 10.6 MiB | 26.8 MiB, 13.7 MiB |
| Memory | 8.0 MiB | 16.8 MiB, 24.1 MiB after 24 imports |
| A new instance | 742,846 steps, 549 / 620 / 1,294 µs | 1,947,151 steps, 1,283 / 1,397 / 2,171 µs |
| Modules of 26 that were tried | `itertools` and `time` | 21 |
| Not there | 24, also `math`, `json`, `re` | `random`, `dataclasses`, `statistics`, `contextlib`, `os`: each wants a system |

Against CPython it takes 2.3 times as long in a loop and 1.8 times as long with texts, and its new instance takes two
fifths of the time. Its page says that it is not for production `[documented 16 of making-mods.md]`.

### What it means for P64

- T3 fits the memory of today and is over four other limits. With limits of its own it works, for 1.6 ms a tick for each
  mod that is called. Three such mods take almost a third of a tick.
- T4 is over the limits on what is compiled too. Without its library it fits the memory, and is then a language without
  `math`. With its library it is over the memory of today as well.
- Each mod made by `componentize-py` brings its own interpreter: 16.5 MiB and 9.7 seconds to compile for each. That is
  not what P63 says, and a shared CPython was not tried.
- For Python outside the game nothing here changes.

## Ruby (T5)

### mruby

mruby 4.1.1 builds with the WASI toolchain that it brings, in about two minutes. Two were made: the core with the
compiler, and one with its library (`stdlib`, `math`, `pack`, `sprintf`, `struct`, `data`, `metaprog`, `method`).

- **No code runs at load.** After the picture is made there is no start function, and it asks for nothing.
- It needs exceptions of WebAssembly: its errors are `setjmp`, which wasi-sdk builds on them. Nothing else was tried.
- Three makings gave the same bytes. A picture can be made at each player.
- A loop with a block is slow: 3 million steps for 1,000 turns, 173 times those of Rust. Under today's million steps for
  a call a mod gets about 330 such turns.

### CRuby

CRuby 4.0 from ruby.wasm, linked as a library with the glue of a code mod, works as a component with every import
closed.

- It needs no exceptions, as it saves its stack by `--asyncify` of Binaryen, which has to stand before `-O3`. That step
  takes 50 seconds.
- **It takes all the memory it is given**: 286 MiB without a limit, 30.2 MiB when the picture is made under 64 MiB, 23.2
  MiB under 24 MiB. Under 16 MiB it does not start.
- The ready-made `ruby` program of the same project is 25.8 MiB, asks for 37 functions of WASI and is no component.

### What it means for P65

- mruby fits the memory, the size and the steps of a new instance. Its new instance takes less than a sixth of the time
  of that of CPython, and it then takes six times as long in a loop and three times as long with texts. It is over the
  limits on branches and pieces of data, and it needs exceptions.
- CRuby is the faster one, almost five times in a loop and almost twice in a table. It costs almost five times as much
  in each tick, and needs more than the memory of today's limit.

## One interpreter for many mods (T6)

A component holds the picture inside the program. So each mod is a program of its own, and each has to be compiled: the
column "Load and compile" above, for every mod. This trial took the interpreter as a plain module instead, compiled it
once, and kept the picture of each mod as data beside it. It was a program of its own on Wasmtime, with the same
settings as the host: a new instance, the picture copied into its memory, one call.

| Milliseconds | mruby, with its library | Luau | RustPython, no library | CRuby |
| --- | --- | --- | --- | --- |
| Compile once, 5 times | 1,532 / 1,594 / 1,632 | 1,337 / 1,341 / 1,423 | 12,837 / 13,108 / 13,530 | 10,946 / 11,229 / 11,519 |
| Machine code on the disk | 4.2 MiB | 3.8 MiB | 34.3 MiB | 26.2 MiB |
| Load it from the disk, 20 times | 0.20 / 0.21 / 0.28 | 0.19 / 0.30 / 0.40 | 0.73 / 0.74 / 1.1 | 0.35 / 0.39 / 0.58 |
| Make the picture of a mod, 20 times | 0.46 / 0.47 / 0.66 | 0.42 / 0.43 / 0.64 | 11 / 12 / 17 | 104 / 132 / 136 |
| Memory, and how much of it the picture changes | 448 KiB, 136 KiB | 640 KiB, 228 KiB | 8,128 KiB, 1,964 KiB | 286 MiB, 1,724 KiB |
| A new instance, its picture, and a call that does nothing | 0.13 / 0.14 / 0.32 | 0.13 / 0.14 / 0.26 | 0.96 / 1.0 / 1.5 | 1.4 / 1.4 / 1.8 |

- **Compile once** and keep the machine code: an install needs the seconds one time for each interpreter, and a start of
  the game takes about a millisecond at most.
- **A picture for each mod** at install is short, and was the same in every making. Luau had two functions of the engine
  here. CRuby had no limit on its memory, and took 286 MiB.
- **What the host lacks**: it takes a whole component today. It would take an interpreter by its digest, and a picture
  that is only bytes of memory and a few numbers. The module needs no import but the interface.
- CPython from `componentize-py` was not tried in this way. It is 38 modules with memories, tables and values of their
  own, and its picture is not the same twice.
- Compiling was on one thread, as the host does it.

### What it means for P63

- For the engine as the one that brings it: one compile and one file for all mods; a mod stays a text. This is shown for
  Luau, mruby, RustPython and CRuby. For CPython it is open.
- Against it: without a picture as data, "the engine brings it" saves the download but not the compile, 1.7 to 14
  seconds for each mod. So the picture as data is the first thing that W15 needs from the host.

## Limits of their own (P70)

The smallest limits under which each language would run, from the tables above:

| | Work in branches, one function / all | Code | Pieces of data | Instances | Memory | Steps for the new instance | Exceptions |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Today | 50 M / 500 M | 4 MiB | 4,000 | 16 | 16 MiB | in the 1 M of a call | off |
| Luau | 105 M / 240 M | as today | 10,004 | as today | as today | as today | on |
| mruby | 210 M / 422 M | as today | 7,033 | as today | as today | as today | on |
| CPython | 681 M / 1,427 M | 6.5 MiB | as today | 39 | as today | 2.5 M | off |
| RustPython, no library | 920 M / 1,918 M | 10.6 MiB | 10,004 | as today | as today | as today | off |
| CRuby | 2,021 M / 7,134 M | 6.0 MiB | 14,284 | as today | above 16, 24 MiB is enough to start | as today | off |

How many times the steps of Rust one call takes, without the new instance:

| | a loop | a table | the lamp |
| --- | --- | --- | --- |
| Luau | 23 | 1.8 | 1.7 |
| CPython | 83 | 2.6 | 46 |
| RustPython | 221 | 4.9 | 54 |
| mruby | 173 | 5.1 | 5 |
| CRuby | 102 | 4.7 | 4.3 |

- **One factor for a language is a rough thing.** Within one language it is 13 to 45 times higher in a loop than with
  texts. For CPython it is 83 and 2.6: a factor that serves the loop gives a mod that works with texts thirty times what
  it needs. A budget in time is no way out, as it is not the same on every machine (D27).
- **A step is not a step.** A million steps took 0.06 ms in the loop of Luau, 0.09 ms in that of CPython, 0.10 in CRuby,
  0.08 in RustPython and 0.27 in mruby. So a higher number of steps for CPython costs the machine less than its factor
  says.
- **The new instance is a cost of its own.** It is nothing an author can change, and could be counted apart from the
  steps of a call.
- **Copy on write** makes the new instance of Luau, mruby and RustPython 5 to 7 times cheaper, and that of CPython
  twice. It is off because the host counts the bytes that Wasmtime says it copied. If the host took the size of the data
  from the program instead, that reason would be gone `[hypothesis]`.

## Not tried

- A processor of another kind, such as arm64, or another system than Linux.
- MicroPython, and CPython built by hand instead of by `componentize-py`.
- mruby without exceptions, for example by `--asyncify`.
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
4. Python: the command in its section, with `engine/crates/nvengine-modsdk/wit/mod.wit`. RustPython: a crate with
   `crate-type = ["cdylib"]`, `rustpython-vm` with `default-features = false` and the features `compiler` and `gc`, then
   `cargo update -p rustpython-ruff_python_parser --precise 0.16.5` and the same for `python_ast`, `python_trivia`,
   `source_file` and `text_size`.
5. Ruby: `MRUBY_CONFIG=<file> ruby minirake` with `conf.toolchain :wasi` and the gems named above; link with `-lsetjmp`.
   CRuby: link `libruby-static.a` of the archive, `wasm-opt --asyncify -O3 --pass-arg=asyncify-ignore-imports`, start it
   with `--disable=gems`, and give `wasmtime wizer` the flag `-W max-memory-size=67108864`.
6. One interpreter: the module before `wizer`, with `Module::deserialize_file` for the second start, and the bytes of
   its memory that differ from a fresh one as the picture.
