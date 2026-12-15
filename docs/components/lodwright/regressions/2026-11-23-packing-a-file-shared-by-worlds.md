<!-- Ported-From: lodwright-rs@683044e217d8567779cf0bde7bb0c8a86f0a6468 docs/regressions/2026-11-23-packing-a-file-shared-by-worlds.md -->
# A tree texture shared by several worlds made a packed run fail

- Issue: #395. Present since packing was added in #274 (first released in 0.15.0).
- Cause: a run's file list names a tree billboard texture once per world that uses it, and the archive writer refuses
  a path it is given twice.
- Noticed by: generating a 133-plugin load order through the Toolbox, which packs by default.
- Tests: `pack::tests::a_file_that_several_worlds_list_is_packed_once` (lodwright-api).
