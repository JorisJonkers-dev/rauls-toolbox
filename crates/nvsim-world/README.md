# nvsim-world

What a plugin places in the world, and where it stands in play: a placed reference, which is an object at a place, made from a `REFR` record. And the places themselves: worldspaces, cells and their land.

Role: `domain`. No file, no clock, no process. The design is in [engine-extension.md](../../docs/design/engine-extension.md) and [data-and-identity.md](../../docs/design/data-and-identity.md).

This is the first domain of the simulation and the example for the next one. Every part is one file in the folder of its kind. The build finds the files, so nobody edits a list.

| Folder or file | Holds | Here |
| --- | --- | --- |
| `src/forms/` | What a record becomes. It never changes. | `reference.rs`: the base object and the position. `object.rs`: the file with the model of an object. `worldspace.rs`, `cell.rs`, `land.rs`: a worldspace, a cell, and the land of a cell. `land_texture.rs`: the file with the colours of a land texture |
| `src/stores/` | State in play, and the functions that change it | `positions.rs`: where every reference stands, `place_reference` and `move_reference` |
| `src/commands/` | What can be asked from outside | `move_.rs`: `WorldCommand::Move`. `place.rs`: `WorldCommand::Place` |
| `src/events/` | What has happened | `moved.rs`: `WorldEvent::Moved`. `placed.rs`: `WorldEvent::Placed` |
| `src/rows/` | What readers outside the simulation get | `reference.rs`: the base object, the file with its model, the position, and the space in which it counts. `cell.rs`: the space of a cell, its place on the grid, and its land with the files of its textures |
| `src/section.rs` | The one section of this domain in a save | The references that do not stand where they were put first, and those that were made in play |
| `src/position.rs` | `Position`: three finite numbers, as the plugin file has them | |
| `src/space.rs` | `Space`: what a position counts in, a worldspace or one inner cell | |
| `src/ground.rs` | `Ground`: the surface of a cell, with its heights, normals, colours and what covers each quarter | |

## How to add the next thing

Take only the parts that the thing needs.

1. **A form**: a file in `src/forms/` with the struct, its `Form` and `pub fn register(kinds: &mut FormKinds)`. The layout of the record is in `nvdata-records`. A record that cannot be read is an error, which leaves out that one form.
2. **A store**: a file in `src/stores/` with its `StoreKey`, `pub fn register(start: &mut Start<'_>)`, which hands over the values that the game starts with, and the functions that write to it. Give a form a value even when it has the one of its plugin, because a reader gets a row for what is in the store. The type of the value says with `HashState` what two machines have to agree on.
3. **An event**: a file in `src/events/` with `pub struct Event`. The file `moved.rs` becomes `WorldEvent::Moved`. Who did it is not in the event: the log knows.
4. **The function that makes the change**: one function in the file of the store. It takes a `Change`, checks everything first, then writes and then emits the event. Commands, scripts and systems all call it, so a rule stands in one place.
5. **A command**: a file in `src/commands/` with `pub struct Command`, its `apply`, which calls that function, its `Guarded`, which names the permission it needs, and its `SaveCommand`, because a command can wait in a save. Without one of the three the crate does not compile. Its values come from outside and are not checked yet. The file `move_.rs` becomes `WorldCommand::Move`; a word of Rust gets a `_` at its end.
6. **A row**: a file in `src/rows/` with the struct and its `Projection`. It is made from one store and from the forms. What never changes in play is in no store: then the file has a function that gives all rows at once, like `cells`, and a reader asks when a game starts.
7. **The save**: a field in `WorldSection` for what differs from the plugin, in `of`, `restore`, `write` and `read`. That is a new `VERSION` and one function more in `UPGRADES`, which brings the bytes of the version before it to the new one, here with an empty field. `read` gets the present version only. A field that a game cannot lose keeps `CAN_START_EMPTY` at `false`.

`cargo fmt` does not find the files in these folders. Format one with `rustfmt --edition 2024 <file>`.

[`nvsim-game`](../nvsim-game/README.md) puts the domains together. Its file `src/domains/world.rs` hands over the parts of this one.

A new domain takes over `build.rs` and the five folder modules of `src/lib.rs`, with its own names in them.

## Rules of this domain

- **What is not in the store is not there.** A move of it is refused with a reason, and so is a move to a place with an infinite number or one that is not a number. Nothing is changed then.
- **A move to where a reference already stands** is done, and there is no event.
- **A placed reference is a reference.** `Place` makes one to an object of a plugin, and from then on forms, stores, rows and commands treat it like those of the plugins. An object that no plugin has is refused. Every record that is not a reference counts as an object, because the simulation does not know yet which types can be placed.
- **An object says what it looks like.** The record of twelve types of object names a model. The folder that this path counts from is a `[hypothesis]`: `meshes`. A weapon and an armour have more than one model, and which of them lies in the world is open, so they have none here.
- **A reference is in a space, and its position says in which cell.** The space comes from the group in which the plugin has the reference. All persistent references of a worldspace are in one cell that stands for the whole of it, so that cell says nothing about where they are. One that was made in play has no space yet, because no command says it.
- **Cells and land are no state.** They come from the plugins and nothing in play changes them, so they are in no store, no hash and no save.
- **A land is whole or it is not there.** When one part of its record cannot be read, the problems of the start name the record, and the cell has no land.
- **The save holds only what differs.** A reference that was never moved, or that went back to its place, is not in it, so it follows its plugin when a new version of the plugin moves it. One that was moved stays where play put it.
- **What is gone sleeps.** When the plugin of a saved reference is missing, or no longer has the reference or the object of one that was made in play, `WorldSection::restore` gives the entry back. `nvsim-game` keeps it and hands it to `WorldSection::of` with every save. The reference is at its place again when the plugin is back.
- **One order.** Rows come in the order of the ids, events in the order of the changes, and the forms of the section in the order of the names of their plugins and their ids there. So the section has the same bytes when the plugins change places.
- **The land of every cell is in memory**: 4 KB of heights, up to 7 KB of normals and colours, and 300 bytes for each layer of a texture. For the 20,000 cells or more of a large game that is some hundreds of megabytes. Reading a land when a camera comes near is open.
- **Both zeros are one number** in a `Position`, so equal positions have equal hashes.
