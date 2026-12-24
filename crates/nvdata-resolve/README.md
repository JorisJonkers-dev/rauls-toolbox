# nvdata-resolve

The form id types of the engine, the load order that connects them, and the table that says which plugin wins a record. Role: `domain` (no
file, clock, environment or process access). Decided in
[ADR 0049](../../docs/adr/0049-no-fixed-limit-on-plugins-and-mods.md): there is no fixed limit
on the number of plugins, and one 64-bit id everywhere.

## The three id types

| Type | Is | May be used in |
| --- | --- | --- |
| `RawFormId` | The 32 bits as a plugin file stores them; the top byte counts in that file's own master list | `nvdata-resolve`, and the readers `nvdata-esm` and `nvdata-fos`. `cargo xtask lint` refuses it anywhere else. |
| `FormId` | The 64-bit id of one session: `slot << 24 \| local`, at most 53 bits, so exact as a script number | Everywhere in the engine, the simulation, scripts, the code-mod interface, the console. Never stored: it is valid for one load order. |
| `FormKey` | The id that survives a change of load order: plugin name (folded by one rule) and local id | Saves, the launch plan, co-op, logs meant for later reading. Text and serde form `Plugin.esm:00ABCDEF`. |

`LocalId` (24 bits) and `PluginSlot` (29 bits) are the checked parts. No id type has an
arithmetic operator.

## Items

| Item | Purpose |
| --- | --- |
| `LoadOrder` | Plugins in order, any number up to `LoadOrder::MAX_PLUGINS`; slot and key lookups in O(1); `to_key`, `from_key` |
| `MasterMap` | One plugin's master list (at most 255) resolved to slots; `resolve(RawFormId) -> FormId`. `new` refuses a plugin whose master is not in the load order; `with_missing` takes it and refuses the ids of that master only |
| `PluginKey` | A plugin name folded by one rule: base name (`\` and `/` both separate), Unicode lower case |
| `RecordTable` | Every version of every record: `versions(id)` in load order, `winner(id)` the one that counts, `object(id)` the same unless it is marked deleted; `records`, `winners` and `objects` go through all of them |
| `RecordVersion`, `RecordKind` | One version: its record, plugin, type, deleted mark and a handle of the caller, such as an offset in a file |
| `Error` | One enum; messages name the plugin and the value |

## Which version counts

`src/rules.rs` is the one place that decides it, for the engine, Raul and the checks. It lists every rule with its claim
in `specs/records/record-winner.md` and its tag. In short: the version of the last plugin counts, as a whole; one that is
marked deleted counts too and hides the object. The same file lists the questions that wait for an observation, what is
done until then, and which function changes when the answer comes. The one that could change most: a plugin with the
master flag that changes a placed object and leaves it out of its `ONAM` list counts here like any other.

The table trusts the load order it is given. That plugins with the master flag come first is decided where the order is
made.

`nvdata-records` fills the table from plugin files (its module `table`). This crate knows nothing of files.

## Decisions

- `PluginSlot::RUN_TIME` is slot 255, the original's prefix, so a run-time form's `FormId`
  equals the original's 32-bit value. No plugin holds it: `PluginSlot::from_position` maps the
  n-th plugin (0-based) to slot n below 255 and to slot n + 1 from there on, and
  `PluginSlot::position` maps back. `LoadOrder::MAX_PLUGINS` is the number of slots minus one.
- `FormId::legacy_u32` is the value itself for slots 0 to 255 and `None` above.
- Text of a `FormId`: upper-case hex, eight digits within the original's range (slot below 256),
  more beyond it, never fewer than eight. Reading accepts any length, either case, with or
  without `0x`.
