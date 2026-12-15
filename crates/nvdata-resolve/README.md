# nvdata-resolve

The form id types of the engine, and the load order that connects them. Role: `domain` (no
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
| `MasterMap` | One plugin's master list (at most 255) resolved to slots; `resolve(RawFormId) -> FormId` |
| `PluginKey` | A plugin name folded by one rule: base name (`\` and `/` both separate), Unicode lower case |
| `Error` | One enum; messages name the plugin and the value |

## Decisions

- `PluginSlot::RUN_TIME` is slot 255, the original's prefix, so a run-time form's `FormId`
  equals the original's 32-bit value. No plugin holds it: `PluginSlot::from_position` maps the
  n-th plugin (0-based) to slot n below 255 and to slot n + 1 from there on, and
  `PluginSlot::position` maps back. `LoadOrder::MAX_PLUGINS` is the number of slots minus one.
- `FormId::legacy_u32` is the value itself for slots 0 to 255 and `None` above.
- Text of a `FormId`: upper-case hex, eight digits within the original's range (slot below 256),
  more beyond it, never fewer than eight. Reading accepts any length, either case, with or
  without `0x`.
