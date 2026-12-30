# nvsim-testkit

What the tests of the simulation crates share. Everything in it is made up.

Role: `testkit`. Only tests depend on it. The unit tests of `nvsim-world`, `nvsim-script` and `nvsim-game` can use `Plugins`, `placed`, `object`, `schema` and `script`, which have no type of an `nvsim` crate; a `Replay` is for tests in `tests/`.

| Item | Is |
| --- | --- |
| `Plugins` | Generated plugins in a load order, with their record table: what a game starts from |
| `CellSpec`, `worldspace`, `inner_cells`, `cell`, `land_texture` | A cell with what is in it, in the groups in which a plugin has them, and the records of a cell and of what covers its ground. `Plugins::from_files` takes the plugin that holds them. |
| `placed`, `object` | The record of a reference that a plugin puts at a place, and that of an object which references stand for |
| `Replay` | A game from a seed: its plugins, and the commands that players, mods and tools send to it. `start` starts it and `run` makes ticks and gives the hash after each. A game that was loaded from a save goes on with the same `run` |
| `systems` | Two made-up systems that move every reference in every tick. On request one number is wrong in one tick, which a test that compares hashes has to see |
| `script` | Compiled scripts from code: `Script` has the variables and the blocks, a `Line` is a statement and a `Part` a part of an expression. `record` gives the record of a plugin; `scripted` is an object with a script, and `a_global` a global |
| `limbs`, `UPRIGHT`, `hound_limbs`, `HOUND` | The bodies and the joints of a made-up person and of a made-up hound, on the bones that a skeleton is made from |
| `records` | The records of quests, topics, lines, conditions, land and people, and the players of a game |
| `village` | A made-up village that players play from the start to the reward. `errand` is the list of what they do there, and a `Visitor` does it by looking at the game, in one program or over a bad link. `functions` is the table of script functions with made-up numbers |
| `ChaosNet`, `ChaosTransport`, `Weather` | A network between the machines of one test: it delays, loses, repeats and reorders messages by a seed, and its time passes only when the test says so. A machine can fall silent after a number of messages |
| `schema` | The layouts of the records of Fallout: New Vegas, from `nvdata-records` |
