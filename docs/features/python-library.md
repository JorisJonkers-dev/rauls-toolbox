# The Python library

Summary: read plugins, a load order and the conflicts of two Mods from Python, with `import rauls_toolbox`, for people who write tools for mods.

```python
from rauls_toolbox import LoadOrder

order = LoadOrder.from_folder("made-up/Data")
for weapon in order.records("WEAP"):
    print(weapon.form_id, weapon.name, weapon["DATA"]["weight"], "from", weapon.plugin)
```

```text
MadeUpWorld.esm:000802 Made-Up Pistol 1.1 from MadeUpWorld.esm
MadeUpWorld.esm:000801 Made-Up Rifle 7.5 from StrongerRifle.esp
StrongerRifle.esp:000801 Made-Up Knife 0.5 from StrongerRifle.esp
```

These are the weapons as they are in the game, each from the plugin that wins. Put your own `Data` folder in the place of
`made-up/Data`. The folder `made-up` holds small plugins that this project makes itself, and "Build and install" below
says how to get it.

## State

Built: reading. The library reads plugins of Fallout: New Vegas and Fallout 3 with the same readers as `raul`, so both
agree on which record wins. It writes nothing. It is not on PyPI and nothing else publishes it: you build it from this
repository.

## How to use it

### Build and install

You need Python 3.11 or newer, Rust, and a clone of this repository. In the folder of the clone:

```sh
pip install ./python
cargo run --manifest-path python/Cargo.toml --example made-up-mods -- made-up
```

The first line builds the library and installs it. It downloads the build tool `maturin` and the Rust packages, and takes
a few minutes the first time. The second line writes the folder `made-up`, which the examples on this page read. Then
save an example as a file and run it with `python`, or type it in after `python`.

An editor shows the help and the types of everything here, because the package has them with it. `help(rauls_toolbox)`
shows the same help in Python.

### One plugin

```python
from rauls_toolbox import Plugin

plugin = Plugin("made-up/Data/StrongerRifle.esp")
print(plugin.name, "needs", plugin.masters)
for record in plugin:
    state = "is deleted" if record.deleted else record.editor_id
    print(record.type, record.form_id, state)
```

```text
StrongerRifle.esp needs ['MadeUpWorld.esm']
WEAP MadeUpWorld.esm:000801 MadeUpRifle
WEAP StrongerRifle.esp:000801 MadeUpKnife
GLOB MadeUpWorld.esm:000803 is deleted
```

A form ID is a text: the plugin that the record comes from, and its number there. So it stays the same in every load
order. `plugin.record("MadeUpWorld.esm:000801")` finds one record by it, or gives `None`.

### The fields of a record

```python
from rauls_toolbox import Plugin

world = Plugin("made-up/Data/MadeUpWorld.esm")
rifle = next(world.records("WEAP"))
print(rifle["DATA"])
for field in rifle.fields:
    print(field.type, "is", field.name, "with", len(field.data), "bytes")

[weapons] = world.records("FLST")
print(weapons.all("LNAM"))
```

```text
{'value': 250, 'health': 400, 'weight': 7.5, 'base_damage': 24, 'clip_size': 5}
EDID is Editor ID with 12 bytes
FULL is Name with 14 bytes
DATA is Data with 15 bytes
['MadeUpWorld.esm:000801', 'MadeUpWorld.esm:000802']
```

`record["DATA"]` is the first field of that type, `record.all("LNAM")` every one, and `record.get("DATA")` is `None` when
there is none. The values are plain Python:

| In the file | In Python |
| --- | --- |
| A number, a text | `int` or `float`, `str` |
| A form ID | Its text, or `None` when it is empty |
| A choice, such as a kind of sound | Its name, or its number when it has none |
| Flags | A list of the names that are set; one without a name is its number |
| Several parts | A `dict` |
| Several of the same | A `list` |
| Something whose layout is not known | `bytes`, and `field.problem` says why |

### Which plugin wins, and what it wins over

```python
from rauls_toolbox import LoadOrder

order = LoadOrder.from_folder("made-up/Data", "made-up/loadorder.txt")
print(order.plugins)
for conflict in order.conflicts():
    print(conflict.type, conflict.form_id, "goes to", conflict.winner)
    for record in conflict.records():
        print("  ", record.plugin, record["DATA"])
```

```text
['MadeUpWorld.esm', 'LighterRifle.esp', 'StrongerRifle.esp']
WEAP MadeUpWorld.esm:000801 goes to StrongerRifle.esp
   LighterRifle.esp {'value': 250, 'health': 400, 'weight': 5.0, 'base_damage': 24, 'clip_size': 5}
   StrongerRifle.esp {'value': 250, 'health': 400, 'weight': 7.5, 'base_damage': 30, 'clip_size': 5}
```

The order comes from a list file, from a list of names, or from the folder alone. `LoadOrder([...])` takes the paths of
the plugins themselves, for plugins in different folders. `order.winner(form_id)` and `order.versions(form_id)` ask for
one record, and `order.conflicts("A.esp", "B.esp")` for what those two both change.

### The conflicts of two Mods

```python
from rauls_toolbox import PluginError, conflicts

both = conflicts("made-up/mods/Lighter Rifle", "made-up/mods/Stronger Rifle")
for file in both.files:
    print(file.path, "comes from", file.winner)
for record in both.records:
    print(record.type, record.form_id, "comes from", record.winner)

try:
    conflicts("made-up/mods/Lighter Rifle", "made-up/odd")
except PluginError as error:
    print("damaged:", error.path.name)
```

```text
Textures/Made-Up/Rifle.dds comes from Stronger Rifle
WEAP MadeUpWorld.esm:000801 comes from StrongerRifle.esp
damaged: CutHeader.esp
```

The files of the second Mod win, as those of a Mod further down in the list of Mod Organizer 2. Which record wins is up to
the load order of the plugins: give yours with `load_order=order`. It has to have the plugins of both Mods. Those that it
lacks are in `both.missing_plugins`, and their records are not compared.

## What happens

- **A damaged file is a `PluginError`** with the file in `path` and what is wrong in `reason`. A file that is not there is
  a `FileNotFoundError`, as always in Python, and one that another program holds is another `OSError`. A wrong argument is
  a `ValueError`. A fault in the library itself is an exception too and never ends Python.
- **Damage in one plugin stops the whole load order**, because the record that wins could be in that plugin.
- **The order of a folder** is masters first, then the others, each by the time of the file. That is how both games order
  their plugins, with a master known by a mark in the file and not by its ending. `[documented]`
  ([LOOT, Introduction To Load Orders](https://loot.github.io/docs/help/introduction-to-load-orders/))
- **The last plugin that has a record wins it**, as a whole record. `[documented]` (the same page)
- **A conflict** is a record that two or more plugins change. The plugin that the record comes from does not count: to
  change a record of its master is what a plugin is for.
- `missing_masters` names the masters that are not in the load order. The other plugins are still read.
- `problems` of a plugin or a load order lists what is odd without being damage, such as a record that is there twice.
- `Plugin(...)` and `LoadOrder(...)` read each file once to find its records. What is in a record is read from the file
  while you walk. When the file was changed in between, which its length and its time show, the next record is a
  `PluginError`.
- Python can do something else in another thread while a file is read.

## Limits and known faults

- It only reads. There is no way to change or write a plugin.
- `conflicts` of two Mods compares loose files and plugins. It does not look into BSA archives.
- When both Mods have a plugin of one name, it is among the `files`, and only the one of the second Mod is looked into.
- A record whose number is 0 is there when you walk its plugin. It wins nothing and is in no conflict.
- The package has to be built on each kind of system. One build works for Python 3.11 and every newer one.
- A record type or a field without a known layout is `bytes`.
- Texts are read as Windows-1252, like in `raul`.

## Where it lives

- The library: [`python/`](../../python/), a workspace of its own, so that the libraries of Python stay out of the lock file
  of `raul`. `src/` is Rust: the reading without Python in it, and `src/module.rs`, which gives it to Python. The readers
  are [`nvdata-records`](../../crates/nvdata-records/), [`nvdata-resolve`](../../crates/nvdata-resolve/) and
  [`nvmod-conflicts`](../../crates/nvmod-conflicts/).
- The types for an editor: `python/rauls_toolbox.pyi`. A test compares them with the module.
- The tests: `python/tests/`, which also run the examples of this page. `cd python && mise exec -- python check.py` builds
  the library and runs them.
