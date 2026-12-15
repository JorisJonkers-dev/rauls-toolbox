# Shared modules: what is done twice, and where it should live once

Date: 2026-12-14. Branch `docs/shared-modules-survey`. Status: survey, with the first extractions listed under "Extractions done".

The rule is in [testing.md](../testing.md), section "The pyramid": logic that two crates need lives once, in the lowest family that
may hold it, and is tested fully there with unit tests; the crates that use it test only their own use of it. This note finds the
clusters, compares the copies, and ranks the moves.

## How the survey was made

- Every crate of the root workspace except `nvdata-bsa` (another branch owns it) was searched for the same job done in more than one
  place, or done once inside a product crate that other families need.
- Each site below was found by search, then read. The start line of every function named here was checked with a search on the
  current tree; ranges are start lines. "Tests" counts `#[test]` functions in the crate, unit in `src/` and integration in `tests/`.
- Roles are the `[package.metadata.raul] role` of the crate. A `domain` crate does no file access; a `service` does it only in its
  edge files ([ADR 0044](../adr/0044-every-crate-has-a-role.md)). `seeded` crates are outside the rules until sorted.
- Home rule: the lowest family the dependency rules allow ([PLAN](../PLAN.md) 8.2): `nvbase` may depend on no internal crate, and
  every family above may use it.

## Clusters

### 1. Walking folders and listing files

| Crate (role) | File | Function | Line | Link rule | Errors | Order |
| --- | --- | --- | --- | --- | --- | --- |
| nvmod-install (service) | src/lib.rs | `walk` | 252 | follows (`is_dir`) | skipped | disk order |
| lodwright-gen (service) | src/verify.rs | `files_below` (inner `walk`) | 52 | follows | skipped | sorted by name |
| lodwright-gen (service) | src/assets.rs | `walk` | 179 | follows | skipped | sorted by name |
| nvmod-backup (service) | src/files.rs | `walk_saves`, `collect` | 79, 46 | never follows; a link is skipped (saves), refused (tracked files) | skipped (saves) | sorted after |
| raul-core (seeded) | src/selfupdate/extract.rs | `walk` | 337 | never follows; a link or special file is an error | propagated | disk order |
| raul-core (seeded) | src/versions.rs | `snapshot_bytes` (inner `walk`) | 604 | counts a link's own size | skipped | none (sum) |
| raul-ui-service (seeded) | src/mod_facts.rs | `walk` | 170 | never follows; links skipped | skipped | disk order |
| tally (app) | src/idsgen.rs | `walk` | 85 | follows | propagated | sorted |
| lodwright-api (service) | src/staging.rs | `walk` (prune) | 143 | never follows | skipped | disk order |

Tests: most walkers have no direct unit test; they are covered by the crate's integration tests. The copies differ in three ways
that matter: whether a link is followed, whether an unreadable folder stops the walk, and whether the order is stable. The unsorted
copies feed plans and listings, so their output order depended on the disk. The differences look accidental except where a copy
guards something: raul-core's self-update inventory must refuse a link and fail on an unreadable entry (a skipped entry would hide
a file), and nvmod-backup must never follow a link out of a profile folder.

Home: `nvbase-files` (done, see below). Size M. Risk low. Rank 1.
`tally` stays outside: it is meant to leave the monorepo as its own tool.

### 2. Case-insensitive lookup of a name in a folder

| Crate (role) | File | Function | Line | Match | Tie rule |
| --- | --- | --- | --- | --- | --- |
| nvmod-instance (service) | src/storefront.rs | `find_ci` (public, used in 14 crates) | 11 | ASCII | first in disk order |
| nvmod-doctor (service) | src/game.rs | `find_file` | 20 | ASCII | disk order (twin of `find_ci`) |
| nvmod-cli (app) | src/nvse_usage.rs | `find_plugin` | 204 | ASCII | the lower-cased name first, then disk order; files only |
| lodwright-api (service) | src/load.rs | `find_plugin` | 38 | ASCII | exact case wins; refuses a name with a separator |
| lodwright-api (service) | src/generate.rs | inline in `default_land_texture` | 72 | ASCII | disk order |
| raul-modlist (service) | src/export.rs | `ci_child`, `folder_names` | 205, 218 | ASCII, `to_lowercase` for the map | exact path first |
| nvplay-install (service) | src/locate.rs | `data_folder_of` | 45 | ASCII, folders only | sorted first |
| nvmod-mo2 (service) | src/lib.rs | `holds_plugin` | 86 | ASCII | any |
| nvmod-install (service) | src/lib.rs | `resolve_ci` | 267 | per part, via `find_ci` | as `find_ci` |
| ttwright-api (service) | src/services/runtime/file_lookup.rs | `find_file_case_insensitive` | 7 | Unicode, whole path | exact path first |
| loot-api (service) | src/env.rs | `child` and a cached listing | ~257 | Unicode, records collisions | exact, then folded, then `.ghost` |

The copies disagree on the tie rule and on ASCII against Unicode folding. With two entries that differ only in case, the disk
order picks the result on a case-sensitive file system, so the answer changes between machines: accidental. The ASCII/Unicode
split looks accidental for the plugin names but is kept as an option, because Windows folds with its own table. Products depend on
none of the tie rules in a way a test shows; `nvse_usage` preferred the lower-cased spelling, see "Behaviour that changed".

Home: `nvbase-files` (done). Size S. Risk low. Rank 1. `loot-api` keeps its cached listing (it records collisions).

### 3. Writing a file atomically

| Crate (role) | File | Function | Line | Kind |
| --- | --- | --- | --- | --- |
| raul-core (seeded) | src/journal.rs | `write_atomic` | 637 | unique temp, `create_new`, fsync, cleanup |
| raul-core (seeded) | src/config/store.rs | `Store::save` (temp part) | ~308 | line-for-line copy of the above |
| raul-core (seeded) | src/nexus/key.rs | `FileStore::set` | in `impl KeyStore for FileStore` | mode 0600, fsync, rename |
| raul-core (seeded) | src/selfupdate/swap.rs | `write_journal`, `sync_dir` | ~159 | fsync, and the only directory fsync |
| raul-core (seeded) | src/capabilities.rs, stable_point.rs, versions.rs, engine.rs, pinned.rs | `write`, `save`, `write`, `write_pointer`, `put` | various | fixed temp name, mostly no fsync |
| nvmod-journal (service) | src/lib.rs | `write_atomic` (public) | 256 | `.nvmod-tmp`, rename |
| nvmod-backup (service) | src/restore.rs | `write_atomic` | 53 | identical to nvmod-journal's, private copy |
| nvmod-profile (service) | src/txn.rs | `atomic_write` | 97 | replaces a link at the target |
| nvmod-backup, nvmod-saves, nvmod-deploy, nvmod-instance, nvmod-tools, nvmod-downloads, nvmod-plan | pins.rs, lib.rs, lib.rs, instance.rs, trust.rs, hash.rs, lock.rs | `write`, `copy_atomic`, `write_atomic`, `write_config`, `record`, `save`, `hand_over` | various | temp then rename |
| raul-cli-legacy (app), raul-drivers (seeded), raul-modlist (service), ttwright-api (service) | loot.rs, modlist_*.rs, support_bundle.rs, lod/*.rs, store.rs, app/journal.rs | `write_record`, `save`, `write_state`, `append`, `record`, `write_json`, `flush` | various | `json.tmp` then rename |
| lodwright-gen (service) | src/output.rs | `write_output_with` | 92 | refuses linked output folders |

About 35 sites. Only four sync the file; the temp name has at least eight spellings; only two names are safe against two writers
at once; the temp is left behind on failure at about a third of the sites; only `FileStore::set` sets a mode. The fsync gap and the
leftover temp files look accidental: the files are JSON state and journals of the same kind. Two copies are byte-identical.

Home: `nvbase-files`, a writer over a `FileSystem` that can also write (temp, optional mode, fsync, rename, optional backup).
Size M. Risk medium: it touches every state file. Rank 3.

### 4. Key stores and redaction

| Crate (role) | File | Item | Line |
| --- | --- | --- | --- |
| raul-core (seeded) | src/nexus/key.rs | `Secret`, `KeyStore`, `KeyringStore`, `CachedStore`, `FileStore`, `resolve` | 434 for `resolve` |
| raul-core (seeded) | src/nexus/redact.rs | `redact`, `redact_log` | 15, 29 |
| nvdiag-log (service) | src/secret.rs, src/redact.rs | generic `Secret<T>`; `Redactor` | 14; 43 |
| nvdev-lab (support) | src/redact.rs | a third `Redactor` (home, user, emails) | 24 |
| raul-cli-legacy (app) | src/nexus.rs | `set`, `clear`, `status` | 76, 142, 175 |
| raul-ui-service (seeded) | src/nexus.rs | `save`, `clear`, `check`, `status` | 123, 144, 184 |
| raul-ui-service (seeded) | src/failure_log.rs | `hide_secrets` | 65 |
| nvmod-plan (service) | src/plan.rs | `is_secret_name` | 485 |

One real key store, with the trait already in place (`KeyStore`). Two clients repeat the set / clear / status flow over it, each
with its own in-memory fake (`Memory` in both test modules, `MemoryStore` in `key.rs`). The two `Secret` types differ (a validated
key without `Serialize`; a generic wrapper that serialises as `[redacted]`). The three redactors and four secret-word lists are
maintained separately; the log export in raul-ui-service uses only the Nexus one, so a key-like word of another service is not
masked there: accidental.

Home: the trait, the chain, `CachedStore`, `FileStore` over `FileSystem` and the in-memory fake move to a crate of `nvbase`; the
native keychain stays behind the trait in an `edge` file of the app. Size M. Risk low. Rank 4.

### 5. Relative-path safety

About 12 guards for "this path stays below its folder": `nvmod-install` `safe_relative` (src/extract.rs:168, the strictest: control
characters, `:`, Windows device names), `nvdata-vfs` (src/path.rs `parts`), `raul-core` selfupdate `clean_parts` (101),
`nvmod-backup` `unsafe_path` (src/files.rs:34) and `nvmod-saves` `unsafe_path` (src/backup.rs:82, byte-identical to it),
`nvmod-install` overwrite `checked` and lifecycle `inner_path` (lenient: `:` allowed), `ttwright-core` `safe_join`,
`ttwright-api` two lexical normalisers, `tally` two string checks, `raul-ui-service` `file_in`. `nvbase-paths` `RelPath::parse` exists for the
job and only `nvdev-lab` uses it. They disagree on `:`, `\`, control characters, device names and the answer type. Home:
`nvbase-paths` (`RelPath` with a strict mode). Size M. Risk medium (security rule; the strictest rule wins). Rank 5.

### 6. Home-relative display

| Crate (role) | File | Function | Line | Boundary rule |
| --- | --- | --- | --- | --- |
| raul-core (seeded) | src/setup.rs | `tilde` | 344 | boundary-aware, trims `/`, home shorter than 2 skipped |
| nvmod-api (service) | src/job.rs | `tilde` | 202 | boundary-aware (callers guard) |
| lodwright-api (service) | src/error.rs | `tilde`, `home` | 68, 88 | boundary-aware, `\` counts |
| loot-api (service) | src/api.rs | `tilde` | 162 | boundary-aware |
| ttwright-api (service) | src/api.rs | `replace_home` | 131 | weak left boundary |
| raul-ui-model (service) | src/copy.rs | `without_home` | 42 | none: plain replace |
| raul-cli-legacy (app) | src/support_bundle.rs | inline replace | ~180 | none: plain replace |

With a plain replace, the home `/home/al` rewrites `/home/alice/x` to `~ice/x`: a real bug in the last two. Home: `nvbase-paths`.
Size S. Risk low. Rank 2 (it is a bug).

### 7. Time and clock

The civil-date algorithm (days to year, month, day) is hand-copied about 11 times: nvmod-backup (src/clock.rs:16), nvmod-plan
(src/native.rs, src/lock.rs), nvdiag-log (src/time.rs:8), nvdev-lab (src/store.rs), raul-ui-service (failure_log.rs, direct.rs,
pictures.rs), raul-drivers (lod/mods.rs), raul-ui-model (two pages), raul-cli-legacy, xtask. The test seam `NVMOD_NOW` is written
twice (nvmod-backup, nvmod-journal); no clock trait exists. Integer types and the pre-1970 behaviour differ. Home: a new `nvbase-time`
(`Clock` trait, civil date, RFC 3339). Size M. Risk low. Rank 6.

### 8. Process running and locks

`nvmod-runner` (src/runner.rs:320) and `raul-runner` (src/runner.rs:393) are a fork: the same `run_inner`, the same retry on a busy
executable, the same drain and verify. They differ in that `raul-runner` signals the process group and `nvmod-runner` kills only the
child (a tool that starts children survives its timeout: accidental). Three "is this pid alive" checks exist (nvmod-plan
src/lock.rs:72 careful; raul-runner `owner.rs` spawns `kill -0`; raul-core selfupdate `swap.rs:230` reads `/proc` or a ten-minute
mtime rule). Home: `nvbase-process` (reserved; the PLAN already says it merges the two). Size L. Risk high (kill semantics). Rank 8.

### 9. Cancel, progress and job shapes

Four `CancelToken(Arc<AtomicBool>)` (nvmod-api src/job.rs:59, lodwright-api src/progress.rs:445, ttwright-api src/app/cancel.rs:11,
loot-core src/parallel.rs:77) plus raul-runner `StopHandle` (src/stream.rs:26); orderings differ (SeqCst and Relaxed). Four
`Progress` traits with a closure impl and `NoProgress`. Only nvmod-api bridges to the process-wide flag of `nvbase-jobs`. Home:
`nvbase-jobs` (the reserved home of the job shape). Size M. Risk medium (public types of three products). Rank 7.

### 10. Hashing

`nvbase-digest` exists; four `{:02x}` hex folds remain (raul-core versions.rs:228, raul-drivers addons.rs, raul-runner sha256.rs,
nvmod-downloads hash.rs); four CRC32 copies (loot-core src/env.rs:114, lodwright-gen trees.rs, raul-cli-legacy support_bundle.rs,
ttwright-api); three hand-written hashes (tally SHA-256, loot-core SHA-1); two md5 caches (nvmod-downloads src/hash.rs:144,
raul-modlist src/watch.rs:132 and store.rs) that differ in key. Home: `nvbase-digest`. Size S. Risk low. Rank 9.

### 11. Text encoding

`nvdata-text` `decode` (src/text.rs:17) is the canonical reader; a second Windows-1252 table lives in nvdata-esm (src/header.rs);
BOM handling is written four ways; four readers decode as lossy UTF-8 (loot-core env, raul-modlist export, nvmod-doctor ttw_ini,
lodwright-api load) so a non-ASCII plugin name differs between products; writers refuse an unrepresentable name (nvmod-sort,
nvmod-install lists) or fall back silently to UTF-8 (nvmod-profile tweaks, deactivated.rs). Home: `nvdata-text`. Size S. Risk low.
Rank 10.

### 12. Editing files in place (INI, plugins.txt, state with schema versions)

- Four INI readers (nvdata-ini, nvmod-mo2 `MetaIni`, raul-core `game_ini`, nvmod-profile tweaks, lodwright-gen diffuse). For a
  repeated key the last wins in nvdata-ini and `MetaIni`, the first in `game_ini` (whose comment says the game uses the first): a
  latent inconsistency to settle by an observation, not by this survey.
- Four `plugins.txt` / `loadorder.txt` parsers (nvdata-loadorder pluginlist.rs:9, loot-core env.rs:25, lodwright-api load.rs:24,
  nvmod-deploy `read_slots`) and three writers (nvmod-sort `list_bytes`:221, nvmod-install lists.rs, nvdata-loadorder files.rs, unused).
  They differ on `*` meaning, BOM and encoding.
- Schema checks: some state files refuse a wrong version, some silently reset (backup pins, LOD history): doubtful for pins.
- No site edits a plugin header in place; every one only reads it.

Home: `nvdata-loadorder` and `nvdata-ini` (domain, no file access), with the writers over `nvbase-files`. Size M each. Risk medium. Rank 11.

### 13. Collections with rules

Two types hold "a case-insensitive name that keeps its spelling": `PluginName` (nvdata-loadorder src/list.rs) and `PluginKey`
(nvdata-resolve src/key.rs). Everywhere else about 20 sites build `HashSet<String>` or `BTreeMap<lower, original>` by hand
(raul-modlist export.rs:218, nvmod-deploy sweep.rs, raul-ui-service mod_facts.rs, raul-drivers lod, loot-api `distinct_slots`,
nvmod-conflicts, nvmod-saves check). Duplicate rules differ (case-insensitive nearly everywhere; case-sensitive in nvmod-mo2
`Modlist::parse`, possibly on purpose as MO2 folder names are documented as case-sensitive). Priority direction differs by model
(`Profile` highest first, `ModList` lowest first). Home: one `CiName`, `CiMap` and `CiSet` in `nvbase-paths` or a new `nvbase-names`.
Size M. Risk medium. Rank 12.

### 14. Findings and severities

`Severity` is defined three times (nvmod-core src/finding.rs:12; raul-ui-model doctor.rs:10 and pages/mod.rs) with different
parse fallbacks; `Finding` has four shapes (nvmod-core, tally, loot with `kind` and `hard`, path and problem in lodwright and
xtask) and three DTO copies. Five `copy_text` helpers share an idea and not a layout. The right home depends on a decision
(see "Decisions for the owner"). Size M. Rank 13.

### 15. Extracting archives

Three extractors: `nvmod-install` (7 formats, full limits), `raul-core` selfupdate (2 formats, count and byte limits, no ratio or
time), and ttwright (BA2 container, no limits, a progress bar). The BA2 read loop is written four times (ttwright-api, ttwright-media,
raul-drivers). Zip and 7z headers are peeked twice (raul-drivers, raul-ui-service). Left for the game-data lane and the
archive-reader merge plan in `docs/components/nvdata.md`. Size L. Rank 14.

### 16. Download and cache folders

Four answers to "where are downloads" (nvmod-api `downloads_dir`, raul-modlist `download_dirs` with XDG, raul-ui-model
`default_downloads`, caller-supplied in raul-ui-service). Only raul-modlist honours `XDG_DOWNLOAD_DIR`: accidental on Linux.
Home: later, after `nvbase-files`; small. Rank 15.

## Extractions done

Each is a commit series: the shared module with its unit tests, then the products switched over.

1. **`nvbase-files`** (family nvbase, role service, one edge file `src/os.rs`). `FileSystem` (list, stat, lstat, read,
   create_dir_all, create_new, rename, remove_file, sync_dir, unique), `OsFs`, `MemFs` (in memory; can fail any call on
   demand), `Walk`, `find_ci`, `resolve_ci`, `find_path_ci`, `Atomic` (the writer). 78 unit tests, 3 property
   groups (walk order independence, filter and cap prefix, write round trip and idempotence); unit-only line coverage 1,421
   of 1,422 lines. `MemFs` lives in the crate, not in a testkit: a testkit that links the crate under test hands its
   unit tests a second copy of the trait. Switched: nvmod-install, nvmod-instance, nvmod-doctor, nvmod-mo2, nvmod-backup,
   nvmod-cli, nvmod-journal, lodwright-gen, lodwright-api, raul-core, raul-ui-service, raul-modlist, nvplay-install,
   ttwright-api (about 20 sites; the walkers and lookups of clusters 1 and 2, and four of the identical or near-identical
   writers of cluster 3). Not switched: the other ~30 writers of cluster 3, `lodwright-api` `prune`, the loot-api cached
   listing, the `nvbase-files` consumers outside the survey sites.
2. **`nvbase-paths::tilde`** (cluster 6). 10 unit tests in total in the crate. Seven crates switched (raul-core, nvmod-api,
   lodwright-api, loot-api, ttwright-api, raul-ui-model, raul-cli-legacy); about 275 lines removed from them with the duplicated
   tests (loot-api kept its catalogue test).
3. **`nvbase-keys`** (cluster 4; family nvbase, role service, no edge file). `Secret`, `KeyError`, `KeyStore`,
   `EnvStore`, `CachedStore`, `FileStore` (over any `FileSystem`), `MemoryStore` (the fake), `Chain`. 29 unit tests, two
   property tests; unit-only line coverage 473 of 473 lines. raul-core keeps the OS key chain (`KeyringStore`) behind
   the trait in the same file, the stdin hand-over and the lookup order; about 340 lines left raul-core and two fake stores
   left raul-cli-legacy and raul-ui-service. `deny.toml` is untouched; no dependency was added.

Mutation twin: `cargo mutants` is not installed on this machine, so no mutation run was made for `nvbase-files`, `nvbase-keys`
or `tilde`. Their unit-only line coverage is 100 percent (one line of `nvbase-files` is counted missed by llvm-cov and has no zero-hit line in
the lcov data); the mutation run is the open item.

## Behaviour that changed

Each change is the same rule in every product and is named in the commit that makes it.

- Walk results are sorted by name (the copies that did not sort listed in disk order): nvmod-install, raul-core
  self-update inventory, raul-ui-service mod facts, nvmod-backup saves.
- A walk stops at 64 folders deep unless the caller raises it (`Walk::max_depth`); it was unbounded.
- A name matched without regard to case: an exact-case entry wins, then the first by name (it was the first in disk
  order, or in raul-modlist and ttwright the exact path first). `nvmod-cli` `find_plugin` no longer prefers the
  lower-cased spelling (no test or caller relied on it). `nvplay-install` `data_folder_of`: `Data` wins over `DATA`
  (it was the other way round, by sort order).
- The home folder is written as `~` only where it is a whole path in raul-ui-model and raul-cli-legacy (it was a plain
  replace: `/home/al` was rewritten inside `/home/alice`) and in ttwright-api (the left edge was not checked); a home
  preceded by a backslash is no longer replaced in raul-core, nvmod-api and loot-api (it is part of a longer path).
- State files are written through a unique temporary file and flushed before the rename: nvmod-journal, nvmod-backup
  restore and raul-modlist (they used a fixed name and did not flush); the temporary file is removed on failure in
  raul-modlist.
- The key file's temporary name is unique per write (it was `<file>.tmp`).

## Ranked list

1. `nvbase-files`: walker and case-insensitive lookup (done; the remaining sites are listed above).
2. Home display into `nvbase-paths`, fixing the boundary bug (done).
3. Atomic writer in `nvbase-files` (done for four sites; about 30 remain, each a one-line switch).
4. Key store: trait, chain, cache, file store and fake into `nvbase-keys` (done).
5. Relative-path safety into `nvbase-paths`.
6. `nvbase-time`.
7. Cancel and progress into `nvbase-jobs`.
8. `nvbase-process`, merging the two runners and the pid check.
9. Hashing helpers into `nvbase-digest`.
10. Text encoding into `nvdata-text`.
11. Editors: `plugins.txt`, INI.
12. Case-insensitive collections.
13. Findings and severities.
14. Archive extraction.
15. Download folders.

## Decisions for the owner

- Which of the three `Severity` shapes is the estate's, and whether `kind`-and-`hard` findings of loot map onto it.
- Whether a repeated INI key takes the first or the last value (an observation question for the game, not a refactor).
- Whether a state file with a newer schema version is refused or reset; today both exist.

## Pyramid numbers per family

Unit tests are `#[test]` functions in `src/`; integration tests are in `tests/` of a crate that is not a program;
system or black-box tests are `tests/` of a program crate (role `app`) plus `nvdev-systest`. Counted on this branch. Coverage
is the command's own total of lines, `cargo llvm-cov nextest --workspace --locked --lib --bins`, one run, which
passed (3,429 unit tests run, 3,429 passed, 2 skipped); the total over all crates is 109,902 of 156,095 lines, 70.41 percent.

| Family | Unit | Crate integration | System or black-box | Unit-only line coverage |
| --- | ---: | ---: | ---: | ---: |
| nvbase | 142 | 0 | 0 | 98.3 % (2,475 of 2,517) |
| nvdata | 313 | 221 | 0 | 86.2 % (10,595 of 12,288) |
| nvplay | 32 | 12 | 0 | 85.5 % (704 of 823) |
| nvsim | 10 | 3 | 0 | 90.4 % (264 of 292) |
| nvmod | 273 | 310 | 392 | 42.4 % (11,251 of 26,536) |
| nvdiag | 45 | 20 | 0 | 91.1 % (1,078 of 1,183) |
| loot | 400 | 142 | 57 | 89.9 % (11,135 of 12,391) |
| lodwright | 518 | 146 | 85 | 78.2 % (17,831 of 22,812) |
| ttwright | 109 | 43 | 19 | 42.9 % (3,659 of 8,539) |
| raul | 1,349 | 333 | 228 | 76.3 % (41,741 of 54,717) |
| tally | 77 | 0 | 188 | 34.8 % (1,512 of 4,351) |
| nvdev | 46 | 9 | 5 | 87.1 % (1,142 of 1,311) |
| xtask | (inside the unit counts of its own crate: 235) | 0 | 0 | 78.3 % (6,511 of 8,314) |

Reading: `nvmod` is an inverted pyramid (273 unit tests under 310 integration and 392 black-box tests, 42 percent unit-only
coverage), and so are `tally` (77 under 188) and, by coverage, `ttwright` (43 percent). `nvbase` is the model: unit tests
only, 98 percent. These are the crates to extract from and write unit tests for next; the clusters above that sit in
them are 1, 3, 5, 7, 8 and 12.

