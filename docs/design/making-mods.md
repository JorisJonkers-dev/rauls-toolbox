# Making mods: languages, one table and the kit

Status: draft for the owner's review, 2026-12-26, Task #631. The D, S and P rows of the
[README](README.md#decisions) hold; where this page would change one, the
[choices](#choices-for-the-owner) say so. The mods that exist are on [old-mods.md](old-mods.md) and
[existing-mods.md](existing-mods.md). A name marked `today` exists in the code; every other name is a proposal.

## In short

1. **One table, every language.** One generator turns a row of `nvdata-script` (`today`) into a
   function in each language, with its types, help, permission and errors. A new language costs
   one writer and one way to run it.
2. **Luau first, in the game** (D3). Rust for libraries. Python first **outside**, as a library
   over our readers of plugins. Inside, Python and Ruby run as an interpreter that the engine
   brings, in today's sandbox; no page says whether that fits the limits, so it must be tried.
3. **The sandbox gives** the budget (D26), the same result everywhere (D27) and the forgetting
   (P1) for nothing. An interpreter of ours in the engine (Luau) has to show each of them.
4. **Old and new together.** A new mod calls rows and user functions and hears events by name; an
   old script reaches a new mod by an event it can already send; a manifest names the scripts a
   mod stands in for, so one download works in the original game and here.
5. **The kit**: `raul mod new`, `check`, `test`, `watch`, `port`, `pack`; tests in a made-up world
   without the game; stubs for editors; one reference written from the rows.
6. **Blocking today**: a mod has no value for a form (W2), and the engine loads no mods (W6).
7. **Licence**: a mod that is only text holds nothing of ours; the [question](#licence) is open.

`[documented n]` names a page in [Sources](#sources), `[repo]` a file of this repository, and
`[hypothesis]` what no page says. Nothing here was read from the code of another project.

## Who makes mods, and with what

| Community | Language, and how it runs | What made it easy | What broke mods | What to take |
| --- | --- | --- | --- | --- |
| New Vegas and Fallout 3 today | Scripts of the editor, compiled into plugins; xNVSE adds user functions, arrays and events `[documented 13]`; plugin DLLs in native code; Mod Organizer 2 has a guide for plugins in Python `[repo: specs/coverage/mo2.md]` | One editor, one wiki with every function, a console to try a line | A missing extender plugin; a DLL bound to one version of the program; no way to test without playing `[hypothesis]` | The wiki's habit: one page per function. Our rows are that, for every language |
| Factorio | Lua 5.2, changed by the game `[documented 1]` | A data stage and a run stage; one table per mod that is saved; migrations that the save remembers `[documented 2]` | Work in the wrong handler after a load makes players differ `[documented 2]` | Its changes for the same result everywhere: `pairs` in the order of insertion, maths of its own, no clock, one seeded random `[documented 1]` |
| Roblox | Luau, from Lua 5.1, with types that can be added step by step `[documented 4]` | The editor completes, checks types and shows the help of every function `[documented 4]` | Nothing found on a page | The sandbox: libraries read-only, globals per script, an interrupt, no loading of bytecode `[documented 3]`. Help in the editor from the first day |
| Minecraft | Java with a loader, an API and a build plugin `[documented 5]`; data packs without code `[documented 6]` | Data packs: recipes, loot and functions as files, and a reload while the game runs `[documented 6]` | The format number of data packs took about 24 values since 1.13; newer ones have a minor number for changes that break nothing `[documented 6]` | Data before code. A version with a minor number for additions, which D42 has |
| Godot | A script language of its own, and native extensions `[hypothesis]`, page not found | | | Wanted page |
| Skyrim | Compiled scripts, and DLLs of a script extender `[hypothesis]` | | DLLs that follow the layout of the program `[hypothesis]` | The lesson of [ADR 0050](../adr/0050-plugin-dlls-in-a-sandboxed-host.md): never bind a mod to a layout |
| Morrowind, MWSE | Lua with events, beside the extended functions of the old scripts `[documented 7]` | A reference of events and types `[documented 7]` | Not said | Old and new functions side by side in one reference |
| Morrowind, OpenMW | Lua 5.1 in a sandbox per script `[documented 8]` | Kinds of scripts by what they may touch; a command that reloads scripts through save and load; a revision number of the API `[documented 8]` | Not said | The nearest to us. Events arrive a frame later, as D23; state lasts only as plain values, as D28; a mod may replace an interface of another, by load order `[documented 8]` |
| RimWorld | Data files with patch operations; C# that patches the game while it runs `[documented 9]` | Content without compiling `[documented 9]` | No formal interface for mods; a guide for every version `[documented 9]` | A formal interface is the thing they lack and we have |
| World of Warcraft | Lua add-ons with a list file `[documented 11]` | The list file names the versions it fits and the values that are saved `[documented 11]` | An add-on counts as out of date after a patch `[documented 11]`; since patch 2.0 add-ons may not decide in combat `[documented 10]` | Limits on what a display mod may do are normal (D31). Additions must never mark a mod as old (D42) |
| Blender | Python, its own API `[hypothesis]`, pages refused | | | The public precedent for our licence question; wanted pages |

Three things come back in every row. **Data first**: what needs no code breaks least. **A formal
interface with a version** is rare, and it is what keeps mods alive. **Help where the author
writes**, in the editor, beats any guide.

## Two places for a language

A language can be **in the game**, where a mod runs in every tick, in a sandbox, the same on every
machine. Or it can be **outside**, as a tool on the computer of the author or the player: it reads
plugins, patches a load order, checks a mod, builds one. Outside there is no budget, no co-op and
no sandbox, and a tool may use any library.

| | In the game | Outside |
| --- | --- | --- |
| Luau | Its home | Little use |
| Rust | Works in a test `[repo: docs/features/code-mods.md]` | Raul itself |
| Python | Heavy: an interpreter of tens of MiB against limits of 16 and 32 `[hypothesis]` | **Its home.** Mod Organizer 2 takes plugins in Python already, and people who work with tables of data know it |
| Ruby | As Python, lighter with mruby `[hypothesis]` | No community asks for it |

So Python matters most outside. A package for Python over `nvdata-esm`, `nvdata-loadorder`,
`nvdata-resolve` and `nvmod-conflicts` (all `today`) serves it, built with PyO3, which is under
Apache-2.0 or MIT and takes CPython from 3.9 `[documented 12]`. It reads first, and writes when the
writer of patches of [old-mods.md](old-mods.md) exists. Raul starts such a tool like any external
tool (D41). Python in the game is worth a trial, and is no promise.

## Languages

A mod can run in two ways. **An interpreter of ours in the engine**, as planned for Luau. Or **a
WebAssembly component**, which is how the mod in Rust runs `today`; an interpreter can be inside
such a component. The component route has the budget, the limits and the same result already
`[repo: engine/crates/nvengine-codemod-wasm/README.md]`. It refuses a program that asks for a file
or a clock, that has code which runs at load, or that has more than 32 MiB or 4 MiB of code.

| Language | Ways to run it safely | Size, start and memory | Budget (D26) | Same on every machine (D27) | Licence | Who would use it |
| --- | --- | --- | --- | --- | --- | --- |
| **Luau** (planned) | In the engine, through `mlua` 0.12: sandbox mode, an interrupt, a limit on memory `[documented 14]`. Or the interpreter in a component; no page names a tool | Small `[hypothesis]`. A new state in every tick (P1) is not measured | The interrupt comes at calls and loops, at some time `[documented 3]`: it is no count of steps. One long library call is not interrupted `[documented 3]` | No page says in which order a table with tables as keys is walked. Factorio changed its Lua for that `[documented 1]`. Maths from one library of ours ([code-mods.md](code-mods.md)). The native compiler `[documented 3]` stays off | MIT `[hypothesis]`, the site names none | People from Roblox, and from the Lua of other games |
| **Rust** (works in a test) | A component | 1.1 MiB, 20 µs in a tick `[repo]` | Steps of the sandbox | By construction | Ours | Few: authors of libraries, and of what DLLs did |
| **Python** | (a) CPython in a component, by `componentize-py` 0.26 of 9 December 2026, which has `--stub-wasi` `[documented 15]`. (b) RustPython, which says of itself that it is not for production and has half of the library `[documented 16]`. (c) A small Python; not looked at | The tool's own download is about 25 MB `[documented 15]`; the size of what it makes is on no page. Over our limits `[hypothesis]` | Steps count the interpreter, not the lines: a factor per language is needed | In a component by construction: the seed of text hashes is part of the picture, and a dictionary keeps the order of insertion. Imports are fixed at build time `[documented 15]` | PSF licence; RustPython MIT `[documented 16]` | The largest group. Most of it wants the tools outside |
| **Ruby** (low priority) | (a) CRuby 3.3 to 4.1 for WASI preview 1; no component on its page, no threads `[documented 17]`. (b) mruby 4.1.1 of 10 December 2026, a subset of the standard, made to be linked into a program `[documented 18]`, in a component | Not on a page. mruby is the small one `[hypothesis]` | As Python | As Python; a hash keeps the order of insertion | CRuby: Ruby licence; mruby: MIT `[hypothesis]`, its page names none | The owner, and Ruby people who play |
| JavaScript, TypeScript | A component by `jco` `[documented 19]`, with an engine inside | Large `[hypothesis]` | As Python | By construction | | Web developers; the best stubs of all |
| C#, Go | Named for components `[documented 19]`. Go has code that runs at load, which the host refuses `[repo]` | | | | | People from RimWorld and Unity; few for Go |
| C, C++ | `wit-bindgen` `[documented 19]`. C++ with global objects is refused for the same reason `[repo]` | Small | Steps of the sandbox | By construction | | Authors of plugin DLLs: their way to a mod that runs everywhere |

**Saving and loading** is the same for all, and is no work: a mod keeps nothing but its data in the
store (D28). When a new version of a mod keeps its data in another way, `migrate` of
[code-mods.md](code-mods.md) runs once on a copy. No language has to save its own state. That is the
hardest part of the Lua of Factorio and OpenMW `[documented 2, 8]`, and it does not exist here.

**What the component route gives.** The same program gets the same input on every machine, so it
gives the same output. NaN has one form `[documented 20]` and threads are off `[repo]`. Forgetting
(P1) is a new instance of the compiled program. That suits an interpreter: its state after start,
with the mod's text loaded, is made once at install, as a picture, and every tick begins from it. The
files of the mod import each other while the picture is made. A library from elsewhere has to be in the
mod, as text.

**What it costs.** A new instance is charged 10,000 steps, one for each 8 bytes of data and one for
each 256 bytes of memory `[repo]`. A picture with 16 MiB of data is 2.1 million steps, twice the
limit of one call. A program with 12.5 MiB of memory takes 140 µs in a tick `[repo]`. So an
interpreter in a component needs limits of its own (B9), and P1 has to be measured for it.

### Who brings the interpreter

| | The engine brings it | The mod brings it |
| --- | --- | --- |
| The mod is | Text files and a manifest | One component with everything inside |
| Same on every machine | One interpreter with one digest, checked like the mods of a session | Already so |
| Versions | The engine keeps old interpreters as it keeps old interfaces (D25) | The author's matter |
| Fits | Luau, Python, Ruby | Rust, C, C++, Go, C# |

The recommendation is the left column for the three text languages (B2). Raul fetches an
interpreter when the first mod needs it, so nobody downloads Python for nothing.

### What must be tried, because no page says it

| # | Question | Decides |
| --- | --- | --- |
| T1 | Luau, the budget: do interrupts come at the same places on two kinds of processor, so that they can be counted as steps? What does a new state in every tick cost? Which functions of the library can run long in one call, and does a limit on what goes into them hold them? | B1, P1 |
| T2 | Luau, the order: is a table with tables or functions as keys walked in the same order on two machines? Has the hash of a text a seed? | B1 |
| T3 | `componentize-py --stub-wasi`: does the result ask for nothing? Its size, code, functions, memory at rest, and the time of a new instance in our host | B3, B9 |
| T4 | RustPython for a target without a system: does it build, how large is it, which library is missing? | B3 |
| T5 | Ruby: mruby in a component, its size and whether it has code that runs at load; CRuby for WASI preview 1 as a component with every import closed | B4 |
| T6 | One compiled interpreter for many mods: the time to compile it once, and to make a picture per mod | B2 |

## One table behind all

```mermaid
flowchart LR
  R[Rows of nvdata-script<br/>and of the mods] --> S[Surface: one model<br/>api.json]
  O[Offer: events, hooks,<br/>projections] --> S
  S --> L[Luau: functions,<br/>definition file]
  S --> P[Python: package, .pyi]
  S --> Y[Ruby: module, RBS]
  S --> U[Rust: rows, rustdoc]
  S --> D[Reference pages]
  S --> C[raul mod check]
```

`surface` is a pure function in `nvdata-script`: rows in, one model out, as `api.json`. Each writer
is a pure function from the model to text. The SDK for Rust does this in its build script `today`;
it becomes the first writer. Nobody keeps a list (D29).

| Of the row | Luau | Python | Ruby | Rust |
| --- | --- | --- | --- | --- |
| `int`, `float` | `number` | `int`, `float` | `Integer`, `Float` | those of `guest::Value` (`today`) |
| `text` | `string` | `str` | `String` | `&str`, `String` |
| `form` | `Form`, a value of 64 bits ([ADR 0049](../adr/0049-no-fixed-limit-on-plugins-and-mods.md)) | `Form` | `Form` | `FormId` |
| `nothing` | no value | `None` | `nil` | `()` |
| A parameter that may be left out | a last argument that may be `nil` | a keyword with `None` | a keyword | `Option` |
| `effect = "reads"` | the value | the value | the value | `Result<T, CallError>` |
| `effect = "writes"` | a `Ticket` | a `Ticket` | a `Ticket` | `Ticket` (`today`) |
| `effect = "both"`, or not sorted | no function; the reference says why | the same | the same | the same (`today`) |
| An error | `error` with a table that has `kind` | an exception per kind | an exception per kind | `CallError` |
| `summary` | a comment for the editor | a docstring | a comment for the editor | a doc comment |
| `needs` and `effect` | The permission, such as `light.write`: in the help, and `raul mod check` compares what a mod calls with its manifest | | | |
| `source` | A link in the reference, never in the mod | | | |

A row lacks three things that the writers need, and gets them in W1:

- **`on`**: the kind of reference that the function is called on. Today only the summary says it
  `[repo: crates/nvdata-script/README.md]`. In every language it becomes the first parameter.
- **The kind of a form** in a parameter (a lamp, a cell, an item), so that stubs tell them apart.
- **`since`**: the version of the table in which the row got its body. On an older engine a call
  gives `NoBody`, as `today`, and `raul mod check` names the row before anybody plays.

### Names

The old name stays the key of the row. The name in a language follows from it by one rule and is
never written by hand: `getItemCount` in Luau and JavaScript, `get_item_count` in Python, Ruby and
Rust. A second name of a row gives no second function. Both are found: the help in the editor
carries the old name, `raul mod find GetItemCount` prints the name in every language, and
`game.call("GetItemCount", …)` takes it as text. A test fails when two rows would get one name.
An object layer (`lamp.radius`) can come later, as a library mod (D32).

### The same small mod five times

A lamp that the player can use: each time its light gets wider by half, three times at most. The
functions are rows with a body `[repo: crates/nvdata-script/FUNCTIONS.md]`. The event, the package
name `game` (it waits for the name of the engine) and a form as a value are proposals. First as a
script of the editor, then in Luau, Python, Ruby and Rust, whose functions for data exist `today`.

```
scn LampGrowsScript
short steps
float r
begin OnActivate
    if steps < 3
        set steps to steps + 1
        set r to GetRadius * 1.5
        SetRadius r
    endif
end
```

```lua
local game, data = require("game"), require("game.data")
game.on("world.activated", function(event)
    local lamp = event.target
    local steps = data.get("steps", lamp) or 0
    if steps < 3 then
        data.set("steps", steps + 1, lamp)
        game.setRadius(lamp, game.getRadius(lamp) * 1.5)
    end
end)
```

```python
from game import on, data, get_radius, set_radius

@on("world.activated")
def grow(event):
    lamp = event.target
    steps = data.get("steps", lamp, default=0)
    if steps < 3:
        data.set("steps", steps + 1, lamp)
        set_radius(lamp, get_radius(lamp) * 1.5)
```

```ruby
Game.on "world.activated" do |event|
  lamp = event.target
  steps = Game.data.get(:steps, lamp) || 0
  if steps < 3
    Game.data.set(:steps, steps + 1, lamp)
    Game.set_radius(lamp, Game.get_radius(lamp) * 1.5)
  end
end
```

```rust
fn on_events(engine: &mut dyn Engine, news: &News) {
    for event in news.of(events::WORLD_ACTIVATED) {
        let lamp = event.target();
        let steps = mod_data_int(engine, "steps", Some(lamp)).unwrap_or(0);
        if steps < 3 {
            let _ = set_mod_data_int(engine, "steps", steps + 1, Some(lamp));
            let wider = rows::get_radius(engine, lamp).unwrap_or(0.0) * 1.5;
            let _ = rows::set_radius(engine, lamp, wider);
        }
    }
}
```

One difference is real, and no writer hides it. The old script sees its own change at once (D13).
The new mod reads at once and writes for the next tick (D23): two uses in one tick both read the
old count. A write can carry its condition ([code-mods.md](code-mods.md)), and `raul mod check`
warns where a mod reads what it has just written.

## Old and new together

| From | To | How | Needs |
| --- | --- | --- | --- |
| New mod | A script function | The generated function. Every row with a body, of the game and of every extender | A value for a form (W2) |
| New mod | A user function of an old mod (`Call`) `[documented 13]` | A command: the function runs in the next tick, as the script would run it. Its result comes back with the ticket (B6) | User functions in the interpreter ([old-mods.md](old-mods.md)) |
| New mod | Events of xNVSE (`SetEventHandler`) `[documented 13]` | The mod subscribes to our event. One table says which event of ours stands behind which name of xNVSE, so both hear the same thing in the same tick | That table, with each event |
| New mod | An event with a name of its own (`DispatchEvent`, `DispatchEventAlt`) `[documented 13]` | A subscription by name; the values arrive with their types | The kind `script.named` in the `Offer` |
| Old script | A function of a new mod | By name, `mod-id:Function`, in a script that our compiler reads: script files that need no plugin. The original editor cannot compile such a call, because it knows no such function | The compiler ([old-mods.md](old-mods.md)) |
| Old script, compiled in the original editor | A new mod | It sends an event by name, which it can do today. In the original game nobody hears it, and nothing breaks | As above |
| Both | The same values in the save | The auxiliary variables of JIP and the data of a mod of xNVSE `[repo: specs/script/]` are kept in the mod data store under the name of the plugin. A mod that names the plugin under `shares` reads and writes them with `mod_data` permissions (B8). Globals and the variables of a quest are read and set through their rows | `nvsim-moddata` (`today`) |

A mod can say that it **stands in for scripts** (B7):

```toml
[[replaces]]
plugin = "Made Up.esp"
scripts = ["LampGrowsScript"]
```

While the mod runs, the engine does not run these scripts. When the mod is off, disabled (D26) or
missing, they run as before. Their variables get the newest values back from the values of `[data]` that
`migrate` took from them, so a quest does not start again at an old stage. The original game knows
nothing of the mod and runs them always. So
an author ships one download for both, and can move one script at a time.

### From an old script to a new mod, step by step

1. **Keep the plugin.** Records, quests and dialogue stay data (D34). Only scripts move.
2. **`raul mod port <plugin>`** writes each script as text (`nvdata-script::decompile`, `today`) and
   lists what it calls: rows with a body, rows without, events, variables.
3. **It writes a draft** in the chosen language: a block becomes a handler, a call the generated
   function, a variable a value of `[data]`. It marks what a person has to decide: every place
   that reads what the script has just written, and every row without a body.
4. **A twin test** plays the plugin twice in one made-up world, once with the scripts and once with
   the mod, and compares the events and the state tick by tick. A value that comes one tick later (D23)
   is shown as late and not as wrong. Whatever stays different is what the port changes.
5. **The data moves once.** `migrate` reads the variables of the old script from the save, which
   names them `[repo: crates/nvsim-script/README.md]`, into the values of the mod.
6. **`[[replaces]]`** names the scripts. The plugin is not changed.

Whoever ports the mod of another author rebuilds its behaviour: rule 9 of
[LEGAL.md](../../LEGAL.md) asks for that author's written permission, and the command says so. In
co-op nothing is new: every peer runs the mods, and only the host's copy hears events
([code-mods.md](code-mods.md#in-co-op-d27)).

## The kit

| Part | What an author does | From Raul | From the engine | From the simulation |
| --- | --- | --- | --- | --- |
| Template | `raul mod new lamp --language luau`: manifest, source, a test, the licence, stubs | The command; templates kept outside the workspaces (ADR 0013) | | |
| Check | `raul mod check`: the manifest, permissions asked against functions called, rows without a body, reading after writing, a walk over a table with objects as keys, the limits | The command. Raul must know a manifest, which lives in the engine's workspace `today` (W4) | | The model of W1 |
| Test, twin test | `raul mod test`: tests in the mod's own language, in a made-up world, without the game and without a window. A twin test plays the same world with the old scripts and with the mod | The command | The host, which is headless `today` | A playground: a small world from `nvdev-synth` (`today`), read by the real readers; ticks on request; hashes per tick, as `Replay` of `nvsim-testkit` gives them to tests `today` |
| Hot reload | `raul mod watch`: a changed file is in the game at the next tick | Watches the folder | Swaps the program between two ticks. Memory is cleared in every tick anyway (P1), so nothing is lost. More permissions ask again; a new schema migrates on a copy. Never in a session | |
| Console and log | A line in the mod's language, run as that mod, with its permissions. Every line of the log and every failure names the mod, the file and the line | `raul logs` filters by mod ([logging.md](logging.md)) | A source of commands of its own (D8), in a development mode. The fields `mod`, `file` and `line` in the record | |
| Stubs | The editor completes, checks types and shows the help | `raul mod stubs` writes them for the engine that is installed | | The writers of W1 and W9 |
| Reference and examples | One site: each row with its names, permission, effect, whether it has a body, and its source. Small mods that a check plays in every language | | | Written from the rows, as `FUNCTIONS.md` is `today` |
| Pack | `raul mod pack`: one archive with the manifest, the program, the source, the licence and the plugin; the same bytes from the same input | The command. Publishing stays with the author's own account at first | | |

A test in each language. `w` is the made-up world; nothing in it comes from a game.

```lua
test("the lamp grows three times", function(w)
    local lamp = w.place("lamp", { radius = 100 })
    for _ = 1, 5 do w.activate(lamp); w.tick() end
    expect(w.call("GetRadius", lamp)).equals(337.5)
end)
```

```python
@test
def the_lamp_grows_three_times(w):
    lamp = w.place("lamp", radius=100)
    for _ in range(5): w.activate(lamp); w.tick()
    assert w.call("GetRadius", lamp) == 337.5
```

```ruby
test "the lamp grows three times" do |w|
  lamp = w.place(:lamp, radius: 100)
  5.times { w.activate(lamp); w.tick }
  expect w.call("GetRadius", lamp), 337.5
end
```

```rust
#[test]
fn the_lamp_grows_three_times() {
    let mut w = Playground::with_mod::<Lamp>();
    let lamp = w.place("lamp", &[("radius", 100.0)]);
    for _ in 0..5 { w.activate(lamp); w.tick(); }
    assert_eq!(w.call("GetRadius", &[lamp.into()]), Value::Float(337.5));
}
```

A test is a program with one more capability, `test`, which only the test command offers. It runs
in the same sandbox as the mod, with the same budget, so its cost is part of the result.

## Licence

[ADR 0013](../adr/0013-the-code-mod-sdk-is-gpl-3.md) decides that the SDK and the interface are
GPL-3.0 and that a mod built with them has a GPL-3.0-compatible licence. The host refuses a
manifest that states another `today`. What a mod holds of ours differs by language:

| A mod | Holds of ours | Runs |
| --- | --- | --- |
| Rust or C component | The SDK, compiled into the program | In the sandbox |
| A component with its own interpreter | The generated functions, and the interpreter under its own licence | In the sandbox |
| Text in Luau | Nothing, when the generated functions are part of the engine | In the engine's process |
| Text in Python or Ruby, with the engine's interpreter | Nothing | In the sandbox |
| A script of the editor in a plugin | Nothing. ADR 0013 calls plugins data | In the engine's process |
| Any of them, in its repository | Stubs and a template that Raul wrote there | Not at all |

This page does not say what the law is. Two public positions belong on the lawyer's desk, of the
Free Software Foundation and of Blender; both are [wanted pages](#wanted-pages). **The questions
for the legal review:**

1. Must a mod that is only text, holds nothing of ours and calls the functions of the engine by
   name have a GPL-compatible licence by the licence itself? Or is that a rule of this project,
   which the host enforces by the manifest and which a site can ask for?
2. Does it matter whether the text runs in the engine's process or in the sandbox?
3. Do stubs and templates in an author's repository change the answer? Should they have a licence
   of their own?
4. A mod that stands in for the scripts of a plugin with other terms: what does the author of the
   plugin have to agree to, beyond rule 9?
5. Which notices does the engine owe when it brings an interpreter
   ([ADR 0048](../adr/0048-third-party-code.md))?

## Packages of work

Each is one builder, one pull request and one area (rule 6 of [AGENTS.md](../../AGENTS.md)). Where
a command of Raul belongs to a package of another area, it is a second, small pull request in
`raul-cli`. The first package gives something by itself.

| # | Package | Area and crates | Needs | Afterwards | Tested without the game by |
| --- | --- | --- | --- | --- | --- |
| W1 | The surface and the reference: `on`, the kind of a form and `since` on a row; the model `api.json`; the name rule; the reference pages | nvdata: `nvdata-script` | | An author of old or new mods finds every function, its name in each language, its permission and whether it works | Made-up rows; a golden page; no two rows with one name |
| W2 | A form as a value of a mod: interface 0.5, host and SDK | nvengine: `nvengine-modsdk`, `nvengine-codemod`, `nvengine-codemod-wasm` | | A mod in Rust calls the rows with a body | The suite of the host, in both runtimes |
| W3 | The trials T1 to T6, each a note with numbers under `docs/research/`; no product code | docs | | B1 to B4 and B9 are decided on numbers | The trials are the test |
| W4 | Raul's library knows a code mod: the manifest in the root workspace, read by the engine from there; the checks, the packing, the templates | nvmod: a new `nvmod-codemod` | W1 | Nothing yet for an author; W5 shows it | Made-up manifests and programs; the template builds |
| W5 | `raul mod new`, `check`, `find`, `pack`; the question to the player about permissions, and the file of grants | raul: `raul-cli`, `raul` | W4 | An author starts a mod with one command and is told what is wrong before playing | The commands over made-up folders |
| W6 | The engine starts the host from the file of grants | nvengine: `nvengine` | W2, W5 | A player uses a code mod | The engine's own test, with a made-up mod |
| W7 | The playground: a made-up world, ticks on request, the capability `test`, two runs compared tick by tick | nvdev: a new `nvdev-playground` | W2 | `raul mod test`: an author plays a mod without the game | Its own examples |
| W8 | The Luau runtime, `ModRuntime` for Luau. The dependency comes in a change of its own | nvengine: a new `nvengine-codemod-luau` | W2, T1, T2 | A mod is one text file and a manifest | The suite of the host, a third time |
| W9 | The writers for Luau and Rust, and the stubs | nvdata: `nvdata-script`; then the SDK uses the writer | W1, W8 | Completion, types and help in the editor | Golden files; the stubs pass the language's own checker |
| W10 | Events by name both ways, and `shares` | nvengine: `nvengine-codemod` | W6; of [old-mods.md](old-mods.md) R8, the events, and R11, the mod data | A new mod hears an old one, and both keep the same values | Made-up scripts from `nvsim-testkit` |
| W11 | User functions from a mod, with the result on the ticket; `[[replaces]]` | nvengine: `nvengine-codemod`; before it, `nvsim-script` gets the list of scripts that do not run | W10, B6, B7 | One download for the original game and for this engine | A twin of a made-up script |
| W12 | `raul mod port`: from the scripts of a plugin to a draft with a twin test | nvmod: `nvmod-codemod` | W7, W9 | An old script becomes a draft of a mod | Made-up plugins |
| W13 | The program swapped between two ticks, the console, and mod, file and line in the log | nvengine: `nvengine-codemod` | W6, W7 | `raul mod watch`: a change is in the game at the next tick | The test control |
| W14 | Python outside: a package over the readers | a folder of its own, outside the workspaces | | A tool in Python reads plugins, a load order and conflicts | Files from `nvdata-testkit` |
| W15 | An interpreter that the engine brings: the runtime kind, the picture at install, limits of its own; Python with its writer and stubs | nvengine: `nvengine-codemod-wasm`; the writer in `nvdata-script` first | W9, T3, T4, T6, B2, B9 | A mod in Python | The suite of the host, a fourth time |
| W16 | Ruby: the interpreter, the writer, the stubs | as W15 | W15, T5 | A mod in Ruby | The same suite |

W1, W2, W3 and W14 can start today, side by side. W16 proves that a language costs one writer.

## Choices for the owner

Until the owner answers, what is recommended holds: B1 to B10 are P62 to P71 of the
[README](README.md#decisions-that-were-provisional).

| # | Question | Recommendation | Against it | To change later |
| --- | --- | --- | --- | --- |
| B1 | How Luau runs | In the engine, as planned, when T1 and T2 pass. Otherwise as an interpreter in a component | Two runtimes must count and behave alike for ever; a walk in the order of addresses would make peers differ | Middling: the text of a mod stays, its cost changes |
| B2 | Who brings the interpreter of a text language | The engine, pinned by digest, fetched by Raul at first need | The engine keeps old interpreters alive (D25); more to download | Hard: mods come to depend on the version |
| B3 | Python | Outside first (W14). Inside only when T3 or T4 fits | People expect Python in the game; two packages for Python confuse | Easy |
| B4 | Ruby | After Python's way inside is proven, with mruby | mruby is a subset and has no gems; full Ruby is heavy `[hypothesis]` | Easy: nothing depends on it |
| B5 | Names in a language | By one rule from the old name; an object layer later, as a library mod | Plainer than the interfaces of Roblox or OpenMW | Additions are easy, a rename is hard |
| B6 | The result of a user function that a mod calls | It comes with the answer to the ticket. This adds a value to `Applied` of S10 | One tick late; a change to S10 | Hard after 1.0 |
| B7 | `[[replaces]]` | Yes | Two versions of one behaviour can drift; the twin test is the guard | Easy |
| B8 | The values of old scripts in the mod data store, shared by `shares` | Yes | It fixes early how these values lie in a save (D35) | Hard: a section of the save |
| B9 | Limits for an interpreter in a component | A second set of limits and a fixed factor for steps per language, both measured. P1 stays; if the measurement fails, P1 comes back to the owner for these mods only | Heavier mods; a factor is a guess until it is measured | Middling |
| B10 | The licence rule for mods that are only text | The same rule for every language: a GPL-compatible licence in the manifest, as a rule of the project, whatever the review says the law asks | Authors who want other terms stay away; the law may not ask for it | Easy to loosen, hard to tighten |

## Wanted pages

- `https://www.gnu.org/licenses/gpl-faq.html`, on programs for an interpreter under the GPL: too
  many requests, three times. `https://www.blender.org/about/license/` and the page on licences in
  Blender's manual, on add-ons that use its Python API: refused. The pages of Godot on native
  extensions and of TinyGo on components: not found at the address.
- On no page that was read: the size of a component from `componentize-py`; CRuby as a component;
  the licence of Luau and of mruby; how Luau walks a table; what Skyrim's script extender promises
  between versions; the block `OnActivate` on the GECK wiki. Said without a page read today: the
  order of a dictionary in Python and of a hash in Ruby, and the licences of CPython and CRuby.

## Sources

Read on 2026-12-26.

1. Factorio, libraries and functions: https://lua-api.factorio.com/latest/auxiliary/libraries.html
2. Factorio, data lifecycle: https://lua-api.factorio.com/latest/auxiliary/data-lifecycle.html
3. Luau, sandbox: https://luau.org/sandbox and https://luau.org/
4. Roblox, Luau: https://create.roblox.com/docs/luau
5. Fabric, developer guide: https://docs.fabricmc.net/develop/
6. Minecraft Wiki, data pack: https://minecraft.wiki/w/Data_pack
7. MWSE: https://mwse.github.io/MWSE/
8. OpenMW, Lua scripting: https://openmw.readthedocs.io/en/latest/reference/lua-scripting/overview.html
9. RimWorld Wiki, modding tutorials: https://rimworldwiki.com/wiki/Modding_Tutorials
10. Warcraft Wiki, secure execution: https://warcraft.wiki.gg/wiki/Secure_Execution_and_Tainting
11. Warcraft Wiki, TOC format: https://warcraft.wiki.gg/wiki/TOC_format
12. PyO3: https://pyo3.rs/
13. GECK Wiki, `Call`, `User_Defined_Function`, `SetEventHandler`, `DispatchEvent` and
    `DispatchEventAlt` under https://geckwiki.com/index.php?title= (claims: `specs/script/xnvse-events-*.md`)
14. mlua 0.12.3, `Lua`: https://docs.rs/mlua/latest/mlua/struct.Lua.html
15. componentize-py 0.26.0: https://pypi.org/project/componentize-py/
16. RustPython: https://rustpython.github.io/
17. ruby.wasm: https://ruby.github.io/ruby.wasm/
18. mruby: https://mruby.org/about/
19. The component model, languages: https://component-model.bytecodealliance.org/language-support.html
20. Wasmtime, the same result: https://docs.wasmtime.dev/examples-deterministic-wasm-execution.html
