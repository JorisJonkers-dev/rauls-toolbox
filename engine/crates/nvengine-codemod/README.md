# nvengine-codemod

The host for code mods: programs by mod authors that the engine runs in a sandbox.

This crate holds everything that does not depend on the sandbox technology.

| Item | Purpose |
| --- | --- |
| `Manifest`, `parse_manifest` | The `mod.toml` a mod ships, and its rules |
| `Offer` | What this engine offers: the interface, the events, the rows and the hooks, each with its permission |
| `Interface` | The versions of the interface whose mods run, and which one a mod was built for |
| `order` | In which order the mods of a Profile run, and which of them cannot |
| `license_is_compatible` | Whether an SPDX expression names only licences compatible with GPL-3.0 |
| `parse_permission`, `groups` | What a mod can ask for, and the few plain words for it that a player is shown |
| `GrantSet`, `Standing` | What the player granted to one program of a mod, and whether that is enough for the program that is there now |
| `Limits`, `Usage` | What a mod may cost in one call and in one tick, and what it did cost |
| `LoadedMod`, `Note` | How a mod fares, and what there is to say about it in the run log |
| `ModRuntime`, `ModInstance`, `HostCalls` | The seam: the one trait a sandbox technology implements |
| `EngineRows`, `Caller` | What stands behind the rows of the engine when a mod calls one, and which mod that is |
| `data_rows`, `read_data`, `change_data` | The rows through which a mod reads and changes what it keeps, and what stands behind them |
| `News`, `Delivery` | What a tick brought, and what of it one mod is told |
| `CodeModHost` | Loads mods through a runtime and calls them inside their grants and their limits |

The host is headless: it links no Bevy and needs no game.

## The manifest

```toml
schema_version = 2
id = "made-up-mod"
name = "Made-up mod"
version = "1.0.0"
license = "GPL-3.0-or-later"
runtime = "component"                      # or "luau"
program = "made_up.wasm"                   # a file next to this one
permissions = [                            # <capability>.<read|write|show|run>
    "world.read",
    "log.write",
    "mod_data.read",
    "mod_data.write",
]
hooks = []

[requires]                                 # the interface the program was built for
"nvengine:code-mod" = "0.5"

[depends]                                  # other mods; 1.2 means 1.2 or newer, below 2.0
made-up-library = "1.2"

[[subscription]]                           # events to be told about
kind = "moved"
scope = "all"                              # or one form: "Made Up.esp:000801"

[[projection]]                             # rows whose changes to be told about
kind = "references"

[[function]]                               # what scripts and other mods may call
name = "Double"                            # its row is `made-up-mod:Double`
summary = "Twice a number."
returns = "int"                            # "int", "float", "text", "form" or "nothing"
params = [{ name = "number", type = "int" }]

[data]                                     # what lasts; the mod remembers nothing else
schema = 1                                 # one more with every change below

[data.values]
visits = { kind = "int" }                  # or "float" or "text": one value for the game
mood = { kind = "text", each = "form" }    # one for each form that the mod gives one

[budget]                                   # less than the host gives, never more
steps = 100000
```

- The capabilities are the words that the rows of the function table name in `needs`. There is no
  permission for files, and none for the network or the clock of the computer.
- One permission is no capability of that table: `test.run`. A program with it is a test of a mod ([below](#programs-that-test-a-mod)).
- An event, a projection and a hook need a permission too. It has to be in `permissions`.
- `[data]` needs the permission `mod_data.write`, and a permission for `mod_data` needs `[data]`.
- A manifest of the format before this one is refused, with what its author has to change.

## Around a tick

1. `begin` starts the tick. Every mod has its limits again and remembers nothing of the tick before.
2. While the simulation makes it, `run_hook` lets mods change a value inside a rule, and
   `call_function` runs a function of a mod for a script.
3. After it, `deliver` tells every mod what it wants to know, and gives back the commands of the mods
   for the next tick, and notes for the run log. The one who calls it writes the notes there.

After a load `go_on_from` takes the numbers of the last commands from the save, so that no command of
a mod is taken for one from before.

## Data that lasts

What a mod declares in `[data]` is kept in the simulation ([`nvsim-moddata`](../../../crates/nvsim-moddata/README.md)), so it is in the save. The mod reaches it with `call`, through the rows of [src/data/rows.toml](src/data/rows.toml): `ModDataInt("visits")` reads, `SetModDataInt("visits", 3)` changes it with the next tick, and a last argument is the form that the value is about. A value that is not there yet reads as 0 or as an empty text, and `HasModData` tells the difference.

Whoever starts the host does three things:

1. It puts `data_rows()` among the rows of the `Offer`.
2. Its `EngineRows` asks `read_data` and `change_data` first. The host names the mod that calls, and no row takes a mod as an argument.
3. After `CodeModHost::start` and after every `go_on_from`, before the first tick, it calls `open_data` with what the game keeps and queues the commands that it gives. Commands of the last tick can wait in a save, and `ModData::after` says what the game keeps with them. A mod whose data is as it wants it sends nothing, so a game that was loaded goes on like one that was not.

What `open_data` does depends on the data that is there:

| The data in the game | The mod |
| --- | --- |
| None | Starts with none |
| Has the schema of the mod | Goes on with it |
| Has an older schema, one behind or more | `migrate` makes the new data from a copy, once. When it fails, or gives what cannot be kept, the mod is disabled and the data stays as it is |
| Has a newer schema, or other names under the same version | Is disabled |
| Is of a mod with the same id from somewhere else (`ModFiles::came_from`) | Is among the questions of `open_data`, which name both. A second call with its id says yes, and then the rows above count |

A mod whose data nobody opened is disabled in the first tick. The data that it does not get waits as it is for the mod that it fits.

What a mod left behind goes away for good only when the player asks for it. `CodeModHost::clean_up` gives a text that says how much there is and how many forms of this game it is about, and the command to send when the player agrees. It refuses for a mod that uses its data. A player who wants a mod that is among the questions of `open_data`, but not with the data of the other one, removes that data first: the mod starts with none when `open_data` is called again. Without a yes and without a clean-up nothing is lost, and the mod does not run.

`migrate` gets every value with its name and a number that says which values are about the same form, also when that form is not there now. What it does not give is gone. It has limits of its own (`Limits::migrate`), can send nothing, does not see its data through the rows before it is done, and calls no function of another mod: that one may not have its data yet.

## Forms

A form is a value of 64 bits: a lamp, a door or a person of this game. A mod gets forms from the rows, the events and its own functions, and hands them back. It is the host that looks at each one, so the rules are the same for every runtime, every language and every machine.

| What a mod hands in | What it gets |
| --- | --- |
| A form that is there | It goes on to the row |
| A form that is gone, or a number that the mod made up | "there is no form with the id 00000099". The two are one case, because nobody can tell them apart later. The call is refused and the mod goes on. When a hook or a function of the mod gives back such a form, that call has failed |
| A form that it was given in the same call, by a script or a rule | It can give that back, also when it is gone by now |
| A form that is gone, for its own data | It can read and remove what it kept for the form. A new value is refused, with the reason in the answer under the ticket |
| No form | It says `nothing`. Where a form can be left out, that is leaving it out. Where one is needed, it is refused |
| A number or a text where a form belongs | "`which` is Form, not Int" |

- A form can go after the mod handed it in and before the next tick applies the command. Then the simulation refuses, and the answer under the ticket gives the reason.
- An event can be about a form that is gone by now. The mod is told, and finds out as above.
- The number of a form changes with the load order, so a mod does not keep it. A value with `each = "form"` stays with its form in every load order. For a single one a mod keeps the name as a text: `form-name` gives `Lamps.esp:000801` and `form-named` finds the form again. That is the name that a manifest writes as a `scope`.
- While a plugin is not loaded, `form-named` says that. What the mod kept for its forms waits, and is there when the plugin is back.
- A form that was made in play has no name. A mod can keep values for it, and cannot keep the form itself.

Whoever starts the host answers one question for it: `EngineRows::has_form`, from the state of the simulation.

A mod that was built for version 0.4 of the interface knows none of this. It gets nothing in the place of a form, and names one by its number to the rows for its data.

## Programs that test a mod

A test in a language of its own is a program like a mod: a manifest, the same sandbox, the same limits. It asks for the permission `test.run`, and what it does goes through functions that no mod has, such as "place a lamp" and "make a tick".

- Whoever runs tests puts these functions into `Offer::tests` and does them in `EngineRows::test`. They answer at once, and an argument or a value of the type `any` can be everything that a mod can say.
- Where `Offer::tests` is empty, which is every game, a program that asks for `test.run` is refused before the runtime sees it. The grant of a player changes nothing.
- A mod without the permission does not find the functions, and a call by their number is refused.

The interface `mod.wit` has no part in it, so every language that can write a mod can write a test. The functions themselves are in [`nvengine-playground`](../nvengine-playground/README.md).

## Promises of the host

- A mod runs after the mods it needs, and apart from that in the order of the Profile. The names of mods decide nothing.
- A missing mod, a wrong version and a circle are refused by name, and so is a mod that changes the game and needs one that only shows something. A mod that is not loaded takes along those that need it, and no other one.
- The runtime sees a program only after the manifest, its place in the order, what it names of the engine and the permissions all pass.
- Nothing is granted by default. A grant counts for one mod and one program.
- A mod that asks for more than was granted is not loaded, and the answer names what is new. An update that asks for nothing new is loaded without a question, and the host gives back its new grant.
- A mod has what its manifest asks for and nothing more, also when more was granted before. `CodeModHost::grants` gives the same to the gate of the simulation.
- A mod never gets more budget than the host allows, in one call and in all calls of a tick together. Steps, memory, commands and calls to the host are counted apart. `Limits::DEFAULT` holds every number.
- Every host function checks the calling mod's permissions. A call that is refused gives the mod a reason, and the mod goes on.
- A mod is told of the events and rows it subscribed to and of nothing else, in one delivery with a limit. What does not fit comes with the next one, with a mark that more follows. A row that changes again while it waits is told once, as it is now. A mod that falls too far behind gets a mark that something is missing.
- A row that reads is answered at once. A row that writes gives a ticket, and nothing is changed yet. A later delivery says what became of it, to the mod that has the ticket and to no other. A row that does both, or that nobody sorted, cannot be called.
- What a mod sends goes through the gate of the simulation with the mod as its source.
- No form that is not there gets from a mod to a row or to another mod, but for the rows for its own data, which touch nothing of the world. A rule or a script gets one like that back only when it gave it to the mod in the same call.
- A hook can only read. Its value keeps its type.
- A function of a mod that does not run, or fails, gives the script an empty value.
- NaN never crosses the border between a mod and the engine, and `-0.0` crosses it as `0.0`.
- A mod calls functions of the mods that it names under `depends`. Such a function only reads. Its value can hold what its mod knows, so the caller needs every permission that the other mod has for reading, and those of its events, projections and hooks. The steps and calls count for the mod that was called first, and there is a limit on how many stand inside each other. The memory is that of each mod itself.
- A program that asks for `test.run` never runs in a game.
- A call that fails or goes over a limit loses its commands. The memory of the mod is cleared and the mod goes on; its next delivery says that something is missing. The cost that a runtime reports is checked again by the host.
- A call only starts when all the steps and calls to the host that it may use are left for the tick. Otherwise the mod is not called again before the next one. A command over the limit of the tick gets the answer that it was dropped. Both are no failure, and neither is a line over the limit of the log.
- A mod that fails too often within a short time is disabled for the session, and so are those that need it. A function that fails when another mod calls it does not count, so no mod can have another one disabled.
- A mod remembers nothing from one tick to the next, on every machine, but what it keeps as its data.
- A mod reads and changes its own data and no other, also when another mod calls its function. A call that failed changed nothing of it, and the mod goes on from what is kept.
- A mod brings its data to a new schema once, on a copy, before the first tick. When it fails the game has the old data.
- Another mod with the same id gets the data only after somebody agreed.
- A mod whose data does not fit it is disabled with the reason, and the data stays as it is. `Limits::data` holds how much a mod can keep.
- The same calls give the same commands, answers and costs. The host asks for no clock and depends on no order of a hash map, no address and no thread.
- A text of a mod is cut and cleaned before anybody sees it.

`tests/host.rs` shows each promise with a made-up runtime. A real runtime passes the same tests: [`nvengine-codemod-wasm`](../nvengine-codemod-wasm/README.md) runs these files with real programs.

## Not here

- The settings of a mod that only shows something. They are kept for each player outside the game.
- The start of all this in the program `nvengine`. No game loads a mod yet.
- Menus of mods, and which mods count in a session.
- Where the grants of the player are kept, and the question to the player: whoever starts the host brings the grants and keeps the renewed ones.

## Runtimes

`nvengine-codemod-wasm` runs WebAssembly components, and no other crate has to know of it. Luau is planned: a manifest with `runtime = "luau"` is accepted, and its mod is not loaded.

The numbers of `Limits::DEFAULT` for steps were measured with that runtime. The others are first guesses.

Guide: [docs/extension-points.md](../../../docs/extension-points.md).
