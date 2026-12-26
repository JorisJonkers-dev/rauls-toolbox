# Changes of the lodwright documents

One line for each place of a schema that changed within its version, newest first. `cargo xtask contracts` asks for the line.

- `lodwright-request.v1.json#/$defs/TerrainRequest/properties/drop_unseen`: new and optional. How far above the ground an eye can
  be, for leaving out land that nobody sees; without it every face stays.
- `lodwright-request.v1.json#/$defs/TerrainRequest/properties/exclude_plugins`: new and optional. Plugins whose land the far
  land leaves out.
- `lodwright-request.v1.json#/$defs/TerrainRequest/properties/only_plugins`: new and optional. The only plugins whose land the
  far land shows. Without both, every plugin's land counts.
- `lodwright-request.v1.json#/$defs/Limits/properties/memory_cap_mib`: new and optional. A limit for the memory of the whole
  run; without it nothing is counted and nothing is refused.
