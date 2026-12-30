# nvsim-core

What every simulation crate shares. It knows no rule of the game: the types of commands and events are parameters, and each domain crate owns its own.

Role: `domain`. No file, no clock, no process. The design is in [docs/design/engine-extension.md](../../docs/design/engine-extension.md).

| Module | Holds |
| --- | --- |
| `ids` | `ModId`, `PeerId`, `StoreId`, `SystemId` and `Tick` |
| `form` | `Form`: what one type of record becomes. `FormTable` makes a form from every record in play when the game starts and never changes after that. `Forms` is what systems and scripts ask, for these forms and for those that were made in play. `Overrides` holds what play changed of the forms of plugins, and `Forms` reads it first. A record that gives no form is a `FormProblem` |
| `store` | `Store`: the values of one domain by form. It notes in which tick each value changed and who changed it, and `changed_since` names what a reader has to learn. `touched` names every form whose value is not as the plugins gave it, since the start of the game, so a save looks at nothing else. Writing goes through a `StoreMut`, which carries the tick and the `Origin` |
| `stores` | `Stores`: every store of a world under its name, beside the forms it is about. A `StoreKey` gives the store with the type of its values, and `forms` gives the forms |
| `start` | `Start`: the stores before the first tick. The file of a store hands it over with the values that follow from the plugins |
| `save` | `CoreSection`: the section `core` of a save. `SaveCommand`: how a command that waits is written. `DomainSection`: what the section of a domain does, so that all are saved and loaded in one way |
| `schedule` | `SimSystem`: a part of the simulation that runs once per tick and keeps nothing itself. `Access` says which stores it reads and writes, what it runs after, and whether it may run scripts. `Schedule` puts the systems in one order |
| `change` | `Change`: the stores and the event log in the hands of one writer for one tick. Every change and every event made through it carries the same `Origin`, so a command, a system and a script write through the same functions of a domain |
| `hash` | `StateHash`: one SHA-256 of the state. A type says with `HashState` what of it is state |
| `shard` | `ShardId`: a part of a store, such as what stands in one cell. `ShardMap` gives a hash of each and takes some out as a `ShardSnapshot`. `Sharding` says how one store is cut |
| `command` | `CommandEnvelope` with its `CommandSource`; `Inbox`, which takes every command once and gives one `CommandBatch` per tick in one fixed order; `Gate`, which every command passes; and one `Answer` for each: applied, with the tick and the form it made, refused with the reason, or dropped over the limit of the gate |
| `permission` | `Permission`: a capability and a level, written `world.write`. A command says with `Guarded` which one it needs. `Grants` says what each source has, and is the `Gate` of a game: a source without an entry may do nothing |
| `event` | `EventLog`: one list for all domains with a number that never repeats. Every reader keeps its own position. `Origin` says who caused an event, and `began_with` follows the causes back to the first |
| `project` | `Projection`: a kind of row that belongs to one store, and what may stand beside it. A reader holds a `Subscription` and gets a `ProjectionDelta`: everything at first, and then only what was added, changed or removed |
| `state` | `WorldState`: the stores, the event log and the tick of a world. A clone of it is a copy that follows: `changes` says what the last tick wrote, as `TickChanges`, and `follow` puts that into a copy, on any thread |
| `world` | `SimWorld`: a `WorldState` and the systems. It can be read from outside and changed only by a step. `Apply` is what the crate that joins the domains implements to apply its commands |
| `sim_loop` | `SimLoop`: a world, its `Inbox` and its `TickClock`. It is the only caller of the step and of a repair |
| `clock` | `TickClock`: turns wall time into a whole number of ticks and a fraction for drawing between two |

The same commands in the same tick give the same batch on every machine, whatever order they arrived in. That is what co-op and replay build on.

## A copy that follows

Whoever draws a world while it makes a tick reads a copy: a clone of its `WorldState`. After every tick the world gives its `TickChanges` and each copy takes them in.

- **The copy is the same in every answer**: the hash, what changed since any tick, the shards, the events and what a subscription is told. So a reader can go from the world to a copy, or from one copy to another, without being told everything again.
- **The changes of one tick are small.** They hold the values that were written in it and those that went, never a whole store. Forms made in play are shared and not copied.
- **Every tick counts.** `follow` takes only the tick after its own, of the same world. Anything else is a fault in the caller and panics.
- **A repair comes with the next tick**, because its values are marked with that one. **A load needs a new clone**: for every reader it gives another world.

## Forms

`FormTable::build` takes the record table of `nvdata-records`, the layouts of the game and a function that opens the file of a plugin; this crate opens none itself. It reads the version in play of every record that has a form kind, so a record that is marked deleted gives no form.

A form kind is one file in the crate of its domain, for example `src/forms/chest.rs` for records of the made-up type `CHST`:

```rust
pub struct Chest {
    pub key: Option<FormId>,
}

impl Form for Chest {
    const KIND: FormKind = FormKind::new(*b"CHST");

    fn from_record(record: &FormRecord<'_>) -> Result<Self, FormError> {
        let key = record.need(*b"KEYF")?;
        Ok(Self { key: record.form_id(*b"KEYF", &key)? })
    }
}

pub fn register(kinds: &mut FormKinds) {
    kinds.add::<Chest>();
}
```

The build script of the crate calls `nvbase_discover::modules` on the folder with `register` and `nvsim_core::FormKinds`, as `nvsim-script` does for its functions, so a new kind edits no other file.

- **Each domain has its own form of a record.** A container has a model for one domain and a list of things for another. Both add a form for the same type of record, the record is read once, and each asks for its own with `Forms::get` and `Forms::ids_of`. A type of record without a form is skipped and is no problem.
- Refused before anything is read, with the names: the same form twice, and two forms for one type of record that play can change, because a change is kept once for each id.
- A converter names a subrecord and gets its value by the layout. An id in it becomes a `FormId` through the masters of the plugin that holds the record. An id of 0 names no form. `[documented]` for the texture lists of land in Oblivion (claim C18 of [cell-world-land-oblivion](../../specs/records/cell-world-land-oblivion.md)), `[hypothesis]` for every other field.
- `FormRecord::cell` and `FormRecord::world` name the cell and the worldspace in which the plugin has the record. A persistent reference of a worldspace names the one cell that stands for the whole worldspace, so where it is comes from its position. `FormRecord::topic` names the topic of a line of dialogue.
- A record that cannot be converted is left out, and the version of an earlier plugin does not take its place. When one form refuses it, the others are made all the same, and the problem says "in part". The `FormProblem` names the plugin, the record and the subrecord, and what several forms say alike is told once. After 100 such records of one plugin the rest is counted.
- The ids of a form come in the order of the ids, so a system that goes through them does the same on every machine.

### Forms made in play

`Change::make` makes a form that no plugin has, such as a reference that a command places. Whoever asks `Forms` finds it like any other. Its id has the place 255 in the load order, which no plugin has, and a number.

- **It is one form**, for the domain that made it. Another domain that has a form for the same type of record gets nothing for this id.
- **The number is settled when the command is applied**, never when it is sent. Commands apply in one order on every machine, so every machine gives the same number, and the `Answer` names the form.
- **No number comes twice in a session.** The next form gets the lowest number that is not used up. When none is left, the command is refused and nothing is changed.
- **Only a load frees numbers**, and only those that no section of the save names. `SaveFile::get_noting` collects the names while the sections are read, and `CoreSection::free_all_but` frees the rest. When a section that nobody here can read is in the save, nothing is freed.
- **They are state.** The forms, the numbers and who made each form (`Creator`) are part of the hash. The domain of a kind saves its forms and gives them back with `Stores::put_back`; the section `core` holds the numbers and the makers.
- **A system that makes a form has to state that it runs scripts**, so it runs alone. The number depends on what was made before it.

`Forms::made_ids_of` gives these forms alone, in the order of their ids. A system that asks for `Forms::ids_of` in every tick goes through everything that the plugins place, which is hundreds of thousands of references in a real game. For the test of such a system the feature `counted` counts how many forms this thread has looked at: `forms_looked_at`.

### Forms changed in play

`Change::change_form` gives a form another value, also one of a plugin. It is there for a script function that changes an object itself and not one reference to it. From then on every `Forms` gives the new value, for every reference of that object. The `FormTable` stays as it is, and so do the forms of other domains for that record.

- **The kind says that it can change.** It implements `ChangeableForm`, which writes a whole form and reads it, and is added with `FormKinds::add_changeable`. A change of any other kind is a fault in the code, because no save could hold it.
- **Only what differs is held**, always as a whole form and never as a difference. A form that gets the value of its plugin again is unchanged.
- **The changes are state.** They are part of the hash when there are some. A game without a change has the hash and the save that it had before this store existed.
- **The section `overrides` holds them**, each with the value that its plugin had. After an update of the plugin the change stays in force, and `RestoredOverrides::outdated` names the form. A change sleeps when its form is gone, when it names a form of a plugin that is missing, or when this program does not know its kind. Hand what sleeps to `OverridesSection::of` with every save.
- **Restore them first.** `Start::with_overrides` fills the stores from the changed forms, as they were when the domains saved what differs from them.
- **A system that changes a form has to state that it runs scripts**, because no system states which forms it reads.
- **A reader is not told.** Its rows are made again when a store changes, and a form is in none. The first kind that can change and has an effect on a row needs that.

## One tick

`SimLoop::advance` takes the wall time of a frame and makes the ticks that are due; `SimLoop::run` makes a number of ticks without the clock, for a replay or a machine that catches up. In every tick:

1. The `Inbox` gives the commands of the tick in their order.
2. Each command passes the `Gate` and is applied. A command that is refused changes nothing, and those after it still apply. Each gets one `Answer`.
3. Every system runs once, in the order of the `Schedule`.
4. The function that the caller handed in gets the world and the answers. What it queues applies in the next tick, also within the same frame, so two ticks in one frame give the same as two frames of one tick.

The step itself is not public, so nothing but the loop can make one. `SimWorld::hash` is one digest of the tick and all state. A new clock makes 60 ticks a second and at most 5 in one frame. Those numbers are a choice of this engine and no fact about a game. The rate belongs to the save: `SimLoop::set_rate_from_next_load` puts another one into every save from then on, and the game that runs keeps its own. The most ticks in one frame belong to the machine, and `SimLoop::set_most_ticks_at_once` changes them at once.

## Permissions

The gate looks at every command in its tick, whoever sent it. A command that is refused changes nothing, and its sender gets the permission that is missing in the `Answer`. The refusal is not in the event log, where other mods could read it. This crate writes no log: whoever runs the loop writes the refusals that a `StepReport` holds to the run log.

All machines of a session need the same `Grants`, because the gate decides what a tick does. A peer is a player and may do what `CommandSource::Input` may do.

## A save

`SimLoop::core` gives what a save holds of the loop: the last tick, the rate, the number of the next event, the highest number that was taken from each source, the commands that wait, and the numbers of the forms made in play. `SimLoop::load` takes that and new stores with the state of the domains, and goes on from there. It cannot fail, so whoever loads reads every section first and calls it last. The mods, the systems and the gate stay those of the program.

A form that a waiting command names is not checked, neither when it is saved nor when it is loaded. When its plugin is gone, the command is refused in its tick, as it would be for any other form that is not there, and its sender gets the answer.

## Readers

A reader outside the simulation never holds a reference into it. `SimWorld::subscribe` gives the first delivery at once, with a row for every form. `SimWorld::project` then gives what changed since the reader was last told. A row is made from the value in one store and from the forms, only for a form that changed, and only for a kind that somebody asked for. The marks of the store say what changed, so nobody keeps a second list, and the reader keeps its own place.

**A row belongs to one store**, its `Projection::STORE`. A form that has a value there has a row, and no other form has one. When the value goes, so does the row. A kind can name more stores in `BESIDE`, and then writes `row_beside`, which sees them:

- **They are for what is said of the same form in another store**, such as whether it is switched off, when a domain keeps that apart from the value that every form has. A mark in one of them makes the row of that form again, once, however many of its stores changed.
- **They make no row and take none away.** A value beside a form without a row is told to nobody until that form has one.
- **They are not for the value of another form.** The row would be old as soon as that one changes, because only the marks of the form itself count. Whoever decides for several forms writes the value of each of them.
- **A store that is not named is not asked.** Nothing checks that, and a row that holds something of one is old without a sign.
- **Not a way to join domains.** Two domains have two kinds of row, and the reader puts them side by side by their ids.

A kind that names none costs what it did before there was `BESIDE`.

Every delivery names its tick and its position in the event log. A reader that starts with a full delivery reads events from that position, so it misses none and sees none twice. A reader that was not told for longer than the world remembers gets a full delivery again, and so does a reader that hands its `Subscription` to another world, such as the one that a load made. A reader of the event log gets `Expired` in the same cases. Both then start from the present state.

**A full delivery can come in parts.** A large game has a million references, and a row of each at once takes most of a second. A reader says with `Subscription::takes` how many rows it takes at a time, and gets the next part from `SimWorld::project_more`. The parts go by the ids. Of a form whose part has not come the reader is told nothing, and when it comes, its row is that of this moment. So ticks can be made meanwhile, and the reader never hears of a change of something that it does not have.

## The order of systems

The order follows from what the systems state and from their names, never from the order in which they were added:

1. A system runs after those it names with `Access::after`.
2. A system that reads a store runs after the systems that write to it, unless an order between the two is stated.
3. Two systems that write to one store need an order between them, stated or by way of other systems. Without one the schedule is refused, and so is a circle. A system that runs scripts counts as a writer of every store.
4. Where that leaves a choice, the name decides.

A system gets only the stores it stated; touching another one is a fault that stops the program at once, in every build. `Schedule::stages` cuts the order into groups whose systems do not touch what another of the group writes. A system that runs scripts is a group of its own. Today the groups run one after another.

## State and its hash

State lives in stores and nowhere else. A store visits its forms in the order of their ids, so its digest does not depend on the order in which values were put in, nor on when they changed. The digest of all state is made from the name and the digest of every store, in the order of the names.

- Numbers are hashed as little-endian bytes, and a list or a text has its length first.
- A value that may differ in its last bit between two machines is given with `StateHash::rounded`, and its step stands next to the field. `Precision::Rounded` then counts it in whole steps; `Precision::Exact` counts every bit. Co-op compares the first, a replay the second.
- The rounding uses division, a cast and a comparison only. Every value that is not a number counts as the same one.
- A type never walks a hash map in `HashState`, because the order of a hash map differs between machines.
- A rule that works with floats uses addition, subtraction, multiplication, division and the square root, which give the same bits on every machine. Functions such as the sine or a power come from the system's library and may differ in the last bit, so they have to come from one maths library of the engine instead.

## Shards and repair

Two machines of a session compare their state in shards, so that a difference costs the part that differs and not everything. A shard is one store for one cell, a whole store for things without a place, or a store for one player.

- **A domain does not know that its state is cut.** Whoever joins machines implements `Sharding` for a store: where a value belongs, and how it is written bit for bit. Where it belongs follows from the form and its value alone.
- **Everything is compared.** `ShardMap::hashes` has every store, also one that nobody has cut, and `ShardId::FORMS` for the forms made in play, the numbers left for more, and the forms that play changed. What cannot be taken alone (`ShardMap::can_take`) is repaired with a copy of the whole state.
- **The hashes round, the values do not.** They use `Precision::Rounded`, and a snapshot holds every bit.
- **`SimLoop::repair` is one step without a tick.** It takes a snapshot of the tick that was made last, reads all of it, and then writes what is not as it should be. No command is applied, no system runs and no event is sent. The change is marked as one of the next tick, so a reader that was told of this one learns of it too.
- **A snapshot is a save with a section for each store**, so its bytes are checked like those of a save. A form that does not belong into the shard in which it stands, or that stands in two, is refused.

## Numbers

`cargo bench -p nvsim-core --bench store`, on a desktop with an 8-core x86-64 processor. One store holds 100,000 forms; a value is a form id, three rounded floats, a number and a flag. A tick at 60 per second is 16,667 µs.

| What | Middle | Best |
| --- | --- | --- |
| Change 1,000 of the 100,000 forms in one tick | 104 µs | 96 µs |
| Ask what changed since the last tick | 83 µs | 80 µs |
| Forget the ticks that are too old | under 1 µs | under 1 µs |
| Hash all 100,000 forms, exact | 2,873 µs | 2,814 µs |
| Hash all 100,000 forms, rounded | 4,094 µs | 4,027 µs |

Changing and asking cost about 1 per cent of a tick together. Hashing a store of this size takes a sixth of a tick, and a quarter with rounding, so it is not something to do in every tick: co-op hashes every few ticks, and a shard per cell keeps each hash small. While other builds ran on the same machine, every number was up to twice as high.
