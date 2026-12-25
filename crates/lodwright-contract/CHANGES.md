# Changes of the lodwright documents

One line for each place of a schema that changed within its version, newest first. `cargo xtask contracts` asks for the line.

- `lodwright-request.v1.json#/$defs/Limits/properties/memory_cap_mib`: new and optional. A limit for the memory of the whole
  run; without it nothing is counted and nothing is refused.
