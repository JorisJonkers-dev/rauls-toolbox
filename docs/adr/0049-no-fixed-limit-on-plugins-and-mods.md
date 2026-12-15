# 0049: No fixed limit on plugins, mods or archives

- Status: Accepted. Amended the same day: ids are 64 bits everywhere, also for scripts and
  extender functions (owner, 2026-12-14); the first version kept 32-bit ids for scripts
- Date: 2026-12-14
- Plan: sections 8.3, 8.5, 8.6 and 8.8; decision 66

## Context

The original game gives a plugin one byte in every form id, so a load order has at most 255
places, one of them kept for objects made at run time. Players hit a lower ceiling in
practice. Large mod lists work around it by merging plugins, which costs authors and players
work and breaks updates. The owner wants no such ceiling: any number of plugins, mods and
archives.

Nothing in this repository assumes the ceiling yet, so the rule is cheapest to set now.

## Decision

1. **The engine and Raul have no fixed limit** on the number of plugins in a load order, mod
   folders in a profile, or archives mounted. Limits are those of memory, disk and time, and
   they degrade gradually: no table of fixed size, no index type that can overflow in
   practice.
2. **One 64-bit form id, everywhere.** There is no 32-bit form id in the engine, the
   simulation, the script VM, the extender functions, the code-mod interface, the console,
   saves or the network protocol. Three types, all in `nvdata-resolve`:
   - `RawFormId`: the 32 bits as a plugin file stores them, whose top byte counts in that
     file's own master list. It exists only in the readers (`nvdata-esm`, `nvdata-fos`) and
     is turned into a `FormId` by the load order before anything else sees it.
   - `FormId`: the 64-bit id of a session. Its low 24 bits are the local id; the bits above
     are the plugin's place in the load order, at most 29 bits, so the whole value fits a
     script number (a double holds 53 bits exactly). One place is kept for forms made at
     run time: place 255, as in the original, so a run-time form's value is the original's
     too; plugins skip it, and the 256th plugin takes place 256. For a plugin in one of the first 255 places the value equals the original's
     32-bit id, so ids that players, wikis, console commands and old scripts already know
     stay valid as they are.
   - `FormKey`: the id that survives a change of load order: the plugin's name, folded by
     one rule, with the local id. Saves, the launch plan, co-op and logs meant for later
     reading use it.
   Nothing else builds or takes apart an id by arithmetic.
3. **The file format does not change.** A plugin still names its own masters with one byte,
   so one plugin has at most 255 masters; that is a property of the file, not of the load
   order, and old plugins load unchanged.
4. **Scripts and extender functions take and return 64-bit ids.**
   - Compiled scripts in old plugins need no change: a script names forms through its own
     reference list, which holds `RawFormId`s that the load order resolves when the plugin
     loads.
   - The function table (`nvdata-script`) types a parameter or result as a form, a mod index
     or a number, never as "an integer that happens to be an id". Extender functions are
     rows of that table, so they are wide by construction: `GetModIndex` returns the wide
     place, `BuildRef` takes it, functions that print an id print as many hex digits as it
     has (eight within the original's range).
   - The script compiler and the console accept ids longer than eight hex digits.
   - A script that builds an id by its own arithmetic keeps working, because the layout
     above is the original's, continued upward: place times 2^24 plus the local id.
     What cannot work is code that cuts an id to 32 bits or keeps the place in a byte; no
     such code runs inside the engine: extender functions are rebuilt or ported into the
     table ([ADR 0048](0048-third-party-code.md)), and a plugin DLL runs in a separate host
     that maps ids at its boundary ([ADR 0050](0050-plugin-dlls-in-a-sandboxed-host.md)).
   - The code-mod interface (WIT and Luau) has a form id type of 64 bits from its first
     version.
   - **Porting cost, accepted:** NVForever, fnv-rewritten and openfnv keep ids in 32 bits
     (`FormId(u32)` in `fnv-sim` and in the code-mod host; a `GlobalFormId(u32)`). Every
     piece ported from them is changed to these types as it comes in, and the port report
     says so. A ported extender function is changed the same way.
   - **Ideas taken, no code:** ByroRedux separates a stable identity (plugin identity and
     local id) for saves from a session id, and folds plugin names by one rule; openfnv
     keeps a file-local id and a resolved id as different types. Both are followed here. The same
     split is in ByroRedux and follows from the file format itself; openfnv was reclassed as mixed on
     2026-12-14 and nothing was taken from it.
5. **Saves, the launch plan and co-op name plugins by name**, with the local id, and never
   store a load-order index. The plan's lists are unbounded. An imported original save maps
   its own byte indices through the plugin list stored in that save.
6. **Files:** `nvdata-vfs` and `nvdata-bsa` keep a bounded pool of open files however many
   archives are mounted, and the file index Raul writes scales with the number of files, not
   with a per-start walk (plan 8.6, point 5).
7. **Engines that have the ceiling keep it, and Raul says so.** For the original game and
   for nv-rs releases, `raul doctor` and the launch check refuse a plan beyond what that
   engine takes and say which engine has no limit. Raul does not merge plugins.
8. **Proven by tests, at scale and on synthetic data:** generators in `nvdata-testkit` make
   load orders of 300, 1,000 and 5,000 plugins and profiles of thousands of mod folders and
   hundreds of archives; resolve, sort, deploy, plan, VFS and script tests run on them with a
   time and memory budget, and script tests call form-taking functions on plugins beyond the
   255th place. `cargo xtask lint` refuses `RawFormId` outside the reader crates and
   `nvdata-resolve`, and refuses a 32-bit form id type anywhere else.

## Consequences

- No merging of plugins to fit a limit, on this engine.
- Every reader converts ids once, at load. After that there is one id type, so no boundary
  inside the engine converts again.
- Ports from projects with 32-bit ids cost more: types change on the way in. That is
  accepted.
- Text that shows an id (console, logs, error messages, tools) can be longer than eight hex
  digits. Tools that parse such text accept both.
- Sorting and conflict detection must stay near linear in the number of plugins; the scale
  tests guard it. `loot-core` came from a world with the ceiling and is measured first.
- The original and nv-rs keep their ceiling; a profile can be valid for one engine and not
  for another, and the plan check says which.

## Alternatives considered

- **32-bit ids for scripts, with handles beyond the old range** (the first version of this
  record): keeps one narrow boundary, and leaves two kinds of id and a session table that
  every script-facing function must go through. Rejected by the owner: one 64-bit id for all.
- **An opaque interned id** (as ByroRedux's session id): cheap to compare, but its value
  means nothing, so known ids and script arithmetic stop working even in the old range.

- **Keep the original's ceiling**: nothing to design, and the largest complaint of big mod
  lists stays.
- **A light plugin kind with a shared index, as later games have**: needs mod authors to
  convert plugins and does not help the thousands that exist.
- **Merge plugins in Raul**: moves the ceiling instead of removing it, and breaks updates and
  scripts that look a plugin up by name.
