# nvsim-world

What a plugin places in the world, and where it stands in play: a placed reference, which is a thing, a person or a creature at a place, made from a `REFR`, `ACHR` or `ACRE` record. And the places themselves: worldspaces, cells and their land.

Role: `domain`. No file, no clock, no process. The design is in [engine-extension.md](../../docs/design/engine-extension.md) and [data-and-identity.md](../../docs/design/data-and-identity.md).

This is the first domain of the simulation and the example for the next one. Every part is one file in the folder of its kind. The build finds the files, so nobody edits a list.

| Folder or file | Holds | Here |
| --- | --- | --- |
| `src/forms/` | What a record becomes. It never changes. | `reference.rs`: the base object, the position, the turn, the enable parent and where a door leads, and `find` and `all`, which know the people too. `person.rs`: the same from the record of a person or a creature. `size.rs`: how large each of them is, and `size_of` for any. `object.rs`: the file with the model of an object. `worldspace.rs`, `cell.rs`, `land.rs`: a worldspace, a cell, and the land of a cell. `land_texture.rs`: the file with the colours of a land texture |
| `src/stores/` | State in play, and the functions that change it | `positions.rs`: where every reference stands, `place_reference`, `move_reference` and `turn_reference`. `turns.rs`: how those are turned that were turned in play, and `turn_of` for any. `disabled.rs`: which are switched off, `enable_reference`, and who is switched together. `spaces.rs`: which are in another space than their plugin has them in, `space_of` for any, `send_reference`, and `behind`, which says what is behind a door. `attended.rs`: the cells near a player, and `Near`, which says what acts |
| `src/commands/` | What can be asked from outside | `move_.rs`: `WorldCommand::Move`. `turn.rs`: `WorldCommand::Turn`. `enable.rs`: `WorldCommand::Enable`, on or off. `place.rs`: `WorldCommand::Place`. `set_side.rs`: `WorldCommand::SetSide`, how large the square around every player is |
| `src/events/` | What has happened | `moved.rs`: `WorldEvent::Moved`. `placed.rs`: `WorldEvent::Placed`. `enabled.rs`: `WorldEvent::Enabled`, on or off. `crossed.rs`: `WorldEvent::Crossed`, a reference is in another space. `cell_reached.rs` and `cell_left.rs`: a cell is near a player from now on, or no longer near one |
| `src/rows/` | What readers outside the simulation get | `reference.rs`: the base object, the file with its model, the position, the turn, the size, the space in which it counts, and whether it is switched off. `cell.rs`: the space of a cell, its place on the grid, and its land with the files of its textures. `attended.rs`: a cell near a player |
| `src/water/` | Where water is. It is no state: nothing in play changes it yet | `water_of_cell`: how high it stands, of which kind it is and which picture of waves it has. `far_water_of_cell`: the same for somebody far away, and `far_water` what a worldspace says for that. `cells_with_water`, and `share_in_water`: how much of a body is in it |
| `src/section.rs` | The one section of this domain in a save | The references that do not stand where they were put first, those that were turned, switched or put into another space, those that were made in play, and what the players attend |
| `src/attend.rs` | The system `world.attend`, and `Around`, through which it asks where the players are | |
| `src/sharding.rs` | How two machines repair what the players attend | |
| `src/position.rs` | `Position`: three finite numbers, as the plugin file has them | |
| `src/space.rs` | `Space`: what a position counts in, a worldspace or one inner cell | |
| `src/turn.rs`, `src/stand.rs` | `Turn`: the three angles of a reference and what they mean. `Stand`: a place with or without a turn, before it is checked | |
| `src/size.rs` | `Size`: how many times as large as its model something is | |
| `src/family.rs` | Who is switched on and off together, and `rings`, which names the parents that go in a ring | |
| `src/cell_place.rs` | `CellPlace`: which cell of the grid of a worldspace, or which room | |
| `src/side.rs` | `Side`: how many cells the square around a player has along each side | |
| `src/ground.rs` | `Ground`: the surface of a cell, with its heights, normals, colours and what covers each quarter | |

## How to add the next thing

Take only the parts that the thing needs.

1. **A form**: a file in `src/forms/` with the struct, its `Form` and `pub fn register(kinds: &mut FormKinds)`. The layout of the record is in `nvdata-records`. A record that cannot be read is an error, which leaves out that one form.
2. **A store**: a file in `src/stores/` with its `StoreKey`, `pub fn register(start: &mut Start<'_>)`, which hands over the values that the game starts with, and the functions that write to it. Give a form a value even when it has the one of its plugin, because a reader gets a row for what is in the store. The type of the value says with `HashState` what two machines have to agree on.
3. **An event**: a file in `src/events/` with `pub struct Event`. The file `moved.rs` becomes `WorldEvent::Moved`. Who did it is not in the event: the log knows.
4. **The function that makes the change**: one function in the file of the store. It takes a `Change`, checks everything first, then writes and then emits the event. Commands, scripts and systems all call it, so a rule stands in one place.
5. **A command**: a file in `src/commands/` with `pub struct Command`, its `apply`, which calls that function, its `Guarded`, which names the permission it needs, and its `SaveCommand`, because a command can wait in a save. Without one of the three the crate does not compile. Its values come from outside and are not checked yet. The file `move_.rs` becomes `WorldCommand::Move`; a word of Rust gets a `_` at its end.
6. **A row**: a file in `src/rows/` with the struct and its `Projection`. It belongs to one store. What another store says of the same form it can say too, when `BESIDE` names that store. What never changes in play is in no store: then the file has a function that gives all rows at once, like `cells`, and a reader asks when a game starts.
7. **The save**: a field in `WorldSection` for what differs from the plugin, in `of`, `restore`, `write` and `read`. That is a new `VERSION` and one function more in `UPGRADES`, which brings the bytes of the version before it to the new one, here with an empty field. `read` gets the present version only. A field that a game cannot lose keeps `CAN_START_EMPTY` at `false`.

`cargo fmt` does not find the files in these folders. Format one with `rustfmt --edition 2024 <file>`.

[`nvsim-game`](../nvsim-game/README.md) puts the domains together. Its file `src/domains/world.rs` hands over the parts of this one.

A new domain takes over `build.rs` and the five folder modules of `src/lib.rs`, with its own names in them.

## Rules of this domain

- **What is not in the store is not there.** A move of it is refused with a reason, and so is a move to a place with an infinite number or one that is not a number. Nothing is changed then.
- **A move that changes neither the place nor the turn** is done, and there is no event.
- **A move keeps the turn.** `move_reference` takes three numbers, or a `Stand` that has a turn too, and then both are one event. `Turn` as a command turns a reference where it stands. What is placed in play is not turned until somebody says so.
- **What the three angles mean stands in one function**, `Turn::axes`, and in `turn_to_bevy` of `nvengine-world` for the picture, whose tests hold that both give the same. They are applied about the axes of the world, first Z, then Y, then X, each clockwise. The order is a `[hypothesis]`, claim C10 of [placed-reference.md](../../specs/records/placed-reference.md), which the request `placed-rotation-order` settles. That the numbers are radians is claim C11. An angle is kept as it came, also when it is more than a whole turn.
- **Only a turn that differs from the first is in a store.** `turn_of` answers for every reference. So a world in which nothing turns costs nothing in the save, in the hash and in memory.
- **A thing has a size of its own**, `XSCL` in its record, and so has a person. It says how many times as large as its model it is, along all three axes alike and around its place: claims C13 to C20 of [placed-reference.md](../../specs/records/placed-reference.md), of which the documentation says little and the rest is a `[hypothesis]`. `size_of` answers for every reference, and it is 1 for one without. How tall a person is stands in the record of who they are as well. Nobody reads that yet.
- **A damaged size leaves out the size and not the thing.** One that is no number, not above 0 or more than 1000 is refused, the thing is as large as its model, and the problems of the start name its record as left out in part. The limit of 1000 is our choice, because no page that was read gives one. For this the size is a form of its own, beside the one of the reference. That costs a start of the game 0.4 seconds for a million references.
- **Nothing in play changes a size yet.** So it is in no store, no hash and no save, and what is made in play is as large as its model.
- **What is switched off is still there.** It keeps its place, and it can be moved. Its row has `is_disabled` and no model, so the picture leaves it out. The record says with a flag which references start like that. Whoever lets something act, be touched or be taken asks `stores::disabled::is_enabled`; a script of it still runs.
- **A parent decides for its children.** A record can name an enable parent (`XESP`) and say that the child is the opposite of it. Then switching the child by itself is refused, and switching the parent switches it, over any number of steps, in the same change. Each that changed is one event, and the cause of all the others is that of the one that was switched, not that of the child in between. What the own record of a child says about the start does not count, which is a `[hypothesis]`. Several choices are ours, because no page that was read answers them: a parent that no plugin has is none; in a ring of parents everybody is switched by itself, and `rings` names each ring once for whoever shows the problems of a start; and a reference that is not in the world, like one that was taken, is switched like any other, by itself or by its parent, but without an event of its own. So its children can always be switched.
- **The save names who decides.** It has the references that were switched and not their children, so a child that a new version of a plugin brings follows at once. When a plugin gives a switched reference a parent, that one decides, and the entry sleeps. It is the same when the plugin of the parent was gone, a player switched the child by itself meanwhile, and the plugin is back: the parent decides again, and what the player did shows only while that plugin is gone. When a child loses its parent with a plugin, it is as its own record says, like everything that the save does not name.
- **A placed reference is a reference.** `Place` makes one to an object of a plugin, and from then on forms, stores, rows and commands treat it like those of the plugins. An object that no plugin has is refused. Every record that is not a reference counts as an object, because the simulation does not know yet which types can be placed.
- **A person and a creature are references too.** They stand, move, turn and sleep in a save as a thing does. Their records are of other types, so `Forms::get::<ReferenceForm>` does not find them: ask `forms::reference::find`. One whose record says no place is not in the world, and that alone is no problem of the plugin, because other domains read who somebody is from the same record. So a record that names nobody is one, with a place or without. A person has no model here, so the picture shows nothing for them.
- **An object says what it looks like.** The record of twenty types of object names one model, in `MODL`: what stands somewhere, what one can carry, and a group of objects, whose model is all of them in one file. A weapon and an armour have up to four, and here they have the one that is seen where they lie: of a weapon its model for the world, and else the one that is held; of an armour the one for the ground of a man, and else that of a woman. An armour without either is seen as nothing, because what is worn is made for a body. [The spec](../../specs/records/what-is-seen.md) says what of this is documented and what is a `[hypothesis]`. The folder that the paths count from is one too: `meshes`. For what has no model, `ReferenceRow::unseen` says why: no plugin has the object, it is a person or a tree that another domain reads, nobody reads what its type looks like yet, or its record names no model. So a report can count what is still missing by its type.
- **A reference is in a space, and its position says in which cell.** The space comes from the group in which the plugin has the reference. All persistent references of a worldspace are in one cell that stands for the whole of it, so that cell says nothing about where they are. `Place` names the space of what it makes, and a space that no plugin has is refused by name.
- **A move stays in the space, and `send_reference` goes into another one.** It puts a reference into a space at a place there, turned or not, and `WorldEvent::Crossed` alone says so. `space_of` says in which space a reference is now; `ReferenceForm::space` only says where it was first. The position, the row and the cells near the player follow in the same tick.
- **A door knows what is behind it.** `behind` gives the door on the other side, its space, and where and how one comes out, from the record (`XTEL`), which is `[documented]`: claim C18 of [ground-for-paths.md](../../specs/world/ground-for-paths.md). That the place counts in the space of the other door is a `[hypothesis]`. A door that is switched off or not in the world leads nowhere. The other side does not count: also when that one is switched off or gone, one arrives there, because the place is in the record of the door one goes through. That makes a way that goes one way only, and it is our choice, because no page that was read says it. Who may go through is not asked here, because this domain knows neither locks nor who acts. Whoever knows it calls `behind` and then `send_reference`.
- **Cells and land are no state.** They come from the plugins and nothing in play changes them, so they are in no store, no hash and no save.
- **Water is what the cell, its worldspace and that one's parent say together**, in the order of [water.md](../../specs/records/water.md). Only a cell with the mark for it has any. Nearly every cell outside has it, also those that lie on dry hills: whoever draws or swims compares the height with the ground. A room without a height of its own has none. A height that is no number counts as not said, so a damaged cell has the water of its worldspace.
- **A land is whole or it is not there.** When one part of its record cannot be read, the problems of the start name the record, and the cell has no land.
- **The save holds only what differs.** A reference that was never moved, or that went back to its place, is not in it, so it follows its plugin when a new version of the plugin moves it. One that was moved stays where play put it. The turn, the space and the switch are the same: what play puts back as the plugin has it is as if it had never changed, on purpose, so the next version of the plugin decides again. The turn counts apart: one that was only turned still follows its plugin to another place. One that is in another space is kept whole, with its space, its place and its turn, because without the space neither means anything. While that space is gone it stands where its plugin has it, and when play moves or turns it there, that counts and the space is forgotten. One that was not in the world, like the body of a player who left, is not in it while the space is gone either. What was made in play in a space that is gone, and had left it, counts as made where it is, so a player is not lost with the room in which they joined.
- **What is gone sleeps.** When the plugin of a saved reference is missing, or no longer has the reference, or the object or the space of one that was made in play, `WorldSection::restore` gives the entry back. `nvsim-game` keeps it and hands it to `WorldSection::of` with every save. The reference is at its place again when the plugin is back.
- **One order.** Rows come in the order of the ids, events in the order of the changes, and the forms of the section in the order of the names of their plugins and their ids there. So the section has the same bytes when the plugins change places.
- **The land of every cell is in memory**: 4 KB of heights, up to 7 KB of normals and colours, and 300 bytes for each layer of a texture. For the 20,000 cells or more of a large game that is some hundreds of megabytes. Reading a land when a camera comes near is open.
- **Both zeros are one number** in a `Position` and in a `Turn`, so equal ones have equal hashes. Two machines compare a position in steps of 1/16 of a unit, and an angle in steps of 1/4096 of a radian.

## The cells near the players

A cell near a player is **attended**, and only there do things act (decision D27 in [co-op.md](../../docs/design/co-op.md)). The system `world.attend` finds the cells in every tick, after the commands. So whoever joins, leaves or goes through a door counts in the same tick.

- **Out of doors** it is a square of cells with the cell of the body in the middle, 5 by 5 as the game starts. **In a room** it is that room alone. Several players attend the union.
- **The side of the square** belongs to the save and to the session, not to a machine: an odd number from 3 to 15, which `WorldCommand::SetSide` changes. That 5 is right is a `[hypothesis]`.
- **An arrival is told once**, with `WorldEvent::CellReached`, and `WorldEvent::CellLeft` comes when the last player is away. In one tick the cells that were left come first, each group in the order of the ids. What is attended is in the save, so the first tick after a load tells nothing that was told before it.
- **At a border** a body keeps its middle cell until it is 512 units, an eighth of a cell, beyond it, and has to go as far to be back. So nobody who walks along a border makes cells come and go. The size is our choice.
- **Two machines agree.** The decision takes positions in the same steps of 1/16 of a unit in which the hash compares them, so two positions that count as equal give one cell. The middle cell of every player is state, and is in the hash and in the save.
- **Where there is no cell**, beyond the edge of a worldspace, nothing is told, but the square is there: `Near::holds` says of any place whether it is near, and what stands there acts. `Near::places` gives all of them, for whoever keeps a list by cell. More than 2^24 cells from the middle of the world a player attends nothing.
- **A door** ends one space and begins the other in one tick. There is no margin between spaces.
- **A place that is not a number** cannot come in, because `Position` refuses it. A body in no space, or in one that no plugin has, attends nothing.

This domain does not know who plays. Whoever joins the domains answers `Around` with the bodies, and lets what acts run after `Attend::ID`.

The cost of one tick, from `cargo bench -p nvsim-world --bench attend` on a desktop with other work, in a worldspace of 22,500 cells:

| Players | Cells | Middle | 99 of 100 below, the worst of four runs |
| --- | --- | --- | --- |
| Nobody | 0 | 0.15 µs | 0.3 µs |
| One who stands | 25 | 1.2 µs | 3.0 µs |
| Four who stand together | 25 | 3.4 µs | 6.3 µs |
| Four who stand far apart | 100 | 4.9 µs | 8.6 µs |
| One who goes to another cell in every tick | 25 | 2.2 µs | 3.9 µs |
| Four far apart who do that | 100 | 9.0 µs | 16 µs |
| Four who stand far apart, with 15 by 15 cells each | 900 | 46 µs | 90 µs |

The limit is 50 µs for one player who stands still.
