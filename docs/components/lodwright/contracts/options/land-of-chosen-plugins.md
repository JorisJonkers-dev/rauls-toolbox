<!-- Request option note: one file per option, part of docs/components/lodwright/contracts.md (Request and manifest). -->

### The land of chosen plugins

`terrain.exclude_plugins` and `terrain.only_plugins` (lists of plugin file names; empty by default, written only when set;
tier 3, introduced in 0.24.0) say whose land the far land shows. They are the words that `inclusion` has for objects, and
they mean the same: a plugin in the first list does not count, a second list that is not empty leaves only its own plugins,
and the first list wins.

```json
{ "terrain": { "exclude_plugins": ["Winter Land.esp"] } }
```

- The land of a cell is its heights, its textures and its water. A cell that a left out plugin changes looks as the last
  plugin before it that counts left it. When no such plugin has the cell, the cell has no land, as at the edge of a world.
- `objects.drop_under_terrain` and `objects.drop_under_water` ask that land and that water too.
- Objects, trees and the plugin's texture records stay. `inclusion` is for objects.
- The grid of the blocks stays where it is, because the plugin's cells stay known.
- The near land in the game still comes from the plugin. A rule that leaves out land that the game loads makes a step where
  the near land ends. It is for a plugin whose land the far view should not show, or that another tool has already dealt
  with.

A name is compared without regard to case. One that is not in `plugins` is refused as `request_invalid` before anything is
read. Both lists are in the request digest. A block digest covers the land itself, so a changed rule builds only the
blocks whose land it changes. Own design, catalogue row `objects.selection.terrain_cell_rules`.
