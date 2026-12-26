# Catalogue format

A repository keeps its catalogue in `catalogue/` (another directory with `--catalogue`; nv-rs uses
`.fork/catalogue`). Paths in the files are relative to the repository root unless said otherwise.

```text
catalogue/
  tally.toml              settings (optional)
  sources.toml            pinned reference lists (optional)
  ref/<name>.tsv          the reference lists
  tally_ids_gen.rs        the generator copy build.rs includes (tally ids --generator)
  <area>/<group>.toml     one file per group; deeper groups: <area>/<sub>/<group>.toml
```

## Ids

Every id is dotted lower-case segments: a letter, then letters, digits or `_`, and no Rust keyword. A group id has
at least two segments and names its file: group `metadata.plugin_entry` is `catalogue/metadata/plugin_entry.toml`.
An item id is the group id plus one segment (`metadata.plugin_entry.name_exact`). The first segment is the area.

Ids are never reused. An item that goes away keeps its entry with `retired = "<why>"`; an item that is renamed lists
its old full ids in `aliases`. `tally check --base <rev>` fails when an id of that revision is gone without either.

## Group file

```toml
[group]
id = "conditions.functions"
title = "Condition functions"
origin = "original"              # original (the program this repository reimplements) or ours
reference = "libloot"            # optional: a source of sources.toml
items_from = "ref/fns.tsv"       # optional: every row of this list is an item (key = local id)
items_from_status = "missing"    # optional: the status of those rows that have no [[item]] of their own
reach = "old programs"           # optional: where the items work: "this program" (default) or "old programs"
ported_from = "loot-rs"          # optional: the source of ports/sources.toml that the code of the items came from
notes = "..."                    # optional
item_column = "Item"             # optional headings for `tally doc` tables (Feature, Status, Notes)
status_column = "Status"
notes_column = "Notes"

[[item]]
id = "file"
title = "`file(path)`"
status = "implemented"           # missing (default), partial, implemented, n/a, deferred
label = "supported, except ..."  # optional status text for `tally doc` tables
notes = "..."
reason = "..."                   # required for n/a and deferred
gated = "needs the game data"    # optional: implemented, but CI can never cover it
ref = ["libloot:conditions.file"]  # rows of reference lists this item answers
evidence = ["src/condition.rs#fn eval_file"]  # files (and text in them) that implement it
reach = "this program"           # optional: overrides the group's
aliases = ["conditions.functions.old_name"]
retired = "why"                  # optional
origin = "ours"                  # optional: overrides the group's
ported_from = "nvmod-rs"         # optional: overrides the group's
```

Write `id`, `retired`, `aliases` and `items_from` on one line each, as plain double-quoted strings: build.rs reads
those lines without a TOML parser, and `tally check` fails when the two readers disagree.

## Where the code came from

`ported_from = "<source id>"` says that the code of a feature came from another project: the id is one of
`ports/sources.toml`, the file that lists every source with its licence, next to the folder that holds the catalogues
(the one with `tracks.toml`). Set it on a group for all of its items, or on an item, which goes before its group. An item
without it, in a group without it, is the project's own work. An item cannot take a group's source away, so a group with
a `ported_from` holds only what came from there.

`tally check` refuses an id that the file does not have, and a file that cannot be read, when something names a source.
`tally report --tracks` and `tally site` stop for the same in a catalogue of a track
([the progress site](SITE.md)). The key changes no count of the progress, no state and no typed id.

## States

| State | Meaning |
| --- | --- |
| missing | declared missing |
| implemented | declared implemented or partial, no test tags it |
| tagged | implemented and at least one test that is not ignored tags it |
| passing | a tagging test passed on at least one OS and none failed there |
| covered | a tagging test passed, and none failed, on Linux, Windows and macOS |
| gated | implemented, but needs something CI does not have; never covered, shown on its own |
| deferred | not built, put off for the stated reason; stays in the total |
| n/a | not needed; out of the total, listed with its reason |
| retired | not shown; the id stays reserved |

A skipped or ignored test never counts, and neither does a test that needed a retry (`flakyFailure`). Results come
from cargo-nextest JUnit (`[profile.ci.junit]`, `report-skipped = "all"`) or from the text `cargo test` prints
(`tally ingest --libtest <log>`) through `tally ingest`.

`--libtest` reads each `Running <target> (<executable>)` line as the start of a test binary and each
`test <name> ... ok|FAILED|ignored` line as one of its cases, under nextest's suite names (`<package>`,
`<package>::bin/<name>`, `<package>::<test file stem>`). The package comes from the executable's path in cargo's
`target/<profile>/build/<package>/<hash>/out/` layout; in the older `deps/` layout a library's unit tests are named
by their crate, and an integration test gets no package and never counts (it could be any package's). Doc tests, benches and
a case whose result word got mixed up with other output never count.

A total is every item that is not n/a and not retired.

## Tracks, capabilities and stages

The report per area is the maintainers' view, in tally's own states; the progress pages are the reader's view, in the
levels and stages below.

The progress pages show a reader four levels: track, capability, feature set (a group) and feature (an item). They
come from two places.

`tracks.toml` sits next to the catalogue folders (`catalogue/tracks.toml` for `catalogue/loot/`). It lists the tracks
and the capabilities of each, with their titles, in the order a reader sees them. Ids are unique in their list, and no
track may have the id `tooling`. Both take an optional `summary`, one line for the progress site.

```toml
[[track]]
id = "raul"
title = "Raul"
summary = "The mod manager."   # optional

[[track.capability]]
id = "manage_mods"
title = "Manage mods"
```

Under the tracks a page can show how far something else than features is, such as the functions that a program offers
to scripts. Another program of the repository counts it and writes a file, and `tracks.toml` names that file:

```toml
[[apart]]
id = "script_functions"            # no track has the same id
title = "Script functions"
summary = "What scripts can call." # optional
file = "crates/scripts/counts.toml" # from the root of the repository
```

The file has the counts of all and those of each part. What is in several parts counts once in all, so `total` can be less
than their sum, and no part has more than all. These counts are in no total of a track, and not in the history.

```toml
total = 5
built = 2

[[bar]]
id = "game"
title = "The game"
total = 4
built = 1
```

A catalogue names its track in its own `tally.toml`:

```toml
[progress]
track = "raul"             # a track of tracks.toml
name = "Mod management"    # the name a reader sees; a warning when a catalogue with a track has none
root = "crates/app"        # optional: where the catalogue's paths start, for `report --tracks`, when that is not the
                           # root of the repository

[progress.capabilities]    # optional: id prefix = capability
cli = "manage_mods"
"cli.game" = "find_game"
```

The first segment of a feature's id is its capability. `[progress.capabilities]` overrides that by id prefix (whole
segments, up to the full id), and the longest prefix that fits wins. So no id changes, several catalogues can feed one
capability, and one group can be split over several. `tally check` fails when the tracks file is missing or wrong, the
track is unknown, a mapped prefix fits no id, or a mapped capability or the capability of a feature in the total is
not listed for the track.
A catalogue without a track loads and passes as before, whatever else `[progress]` says, and shows on no track.
A catalogue of a program that the project builds and checks itself with says `tooling = true` in place of `track`. No
track counts it; the progress site has a page of its own for such catalogues ([SITE.md](SITE.md)).

Each feature is in exactly one stage, so the four counts add up to the total:

| Stage | States | JSON |
| --- | --- | --- |
| Still to build | missing (also when it works another way), deferred, built in the old programs only | `not_built` |
| Built | implemented, gated without a test | `built` |
| Tested | tagged, passing, gated with a test | `tested` |
| Proven on Linux, Windows and macOS | covered | `proven` |

A feature is built for a reader when a player can use it in the program that the progress pages are about. A feature
that is implemented or partial and works only in the programs it replaces says `reach = "old programs"`, in its
`[[item]]` or in the `[group]` for all items that do not say it themselves, those of `items_from` too. It is then in Not
built and counted as works another way, never as needs the game, whatever its tests say. Its status, tags and evidence
stay as they are. Only `tracks` reads `reach`, for the four stages, `usable` and the two footnote counts. The states, the
report per area with `--missing` and `--origin`, and the other checks do not.

`tally check` refuses an `[[item]]` that says `reach = "old programs"` itself and is missing, deferred, n/a or retired
(`reach-not-built`); a group may hold such items. It warns about an `[[item]]` whose `reach` is the one it has without
the line (`reach-no-use`).

`tally report --format json` adds `tracks` to the report of a catalogue that names one (not with `--missing` or
`--origin`, whose counts are no totals). `tally report --tracks` reads every catalogue in the catalogue directory and
writes one `tally-progress.v1` document, with the same rows over all of them:

```text
schema, tool, results
tracks[]          id, title, summary (optional), counts, catalogues[] and empty_catalogues[] (id; name, optional)
  capabilities[]  id, title, summary (optional), counts
    feature_sets[]  id, catalogue, title, counts                 (--depth 2, the default, and 3)
      features[]    id, title, stage, later, works_another_way, needs_game, reach   (--depth 3)
tooling[]         id, name (optional), counts, feature_sets[]: the catalogues with `tooling = true`
without_track[]   the catalogues that name no track and are no tooling
broken[]          those of without_track that a report of their own refuses; only when there are any
```

`counts` holds `total`, the four stages, `usable` (built or further: the n of "n of m", where m is `total`), and two
footnote counts that are part of the stages: `works_another_way` (of `not_built`) and `needs_game` (gated: of `built`
and `tested`). The three marks of a feature are there only when true; `later` means deferred. `reach` is there only for a
feature that is built in the old programs only, and is then `old programs`. A `name` is there only when the catalogue
gives one. Every track of `tracks.toml` is there: `catalogues` holds those its counts come from, `empty_catalogues`
those that name it with no feature in the total. The report of one catalogue has only its own track. A capability or
feature set without a feature is left out. A group id is unique in its catalogue only, so a feature set also names the
catalogue's folder. Feature sets and features come in catalogue order.

Two catalogues of one track may not both count a feature with the same id: `report --tracks` refuses it and names the id
and both catalogues. `tally check` and `report --catalogue` read one catalogue at a time, so they cannot find this. An
item that is n/a or retired in one of them is fine, so a feature can move to another catalogue.

A report stops when something it counts from cannot be read or parsed; everything else is found by `tally check`,
which CI runs on every catalogue. This holds in every format, with `--missing` and with `--origin`. What a report counts
from is the settings, `sources.toml`, the group files and their lists, the files with tags, the evidence files with
works states or shares and, for a catalogue with a track, `tracks.toml` with the track and the capabilities in it.
Settings that would leave tests or evidence out without a word count as not parsed: `scan.paths` that is empty or names
no folder, an unknown importer, area or group, and `works` or `share_column` for an importer other than `tsv`.

A report exits 1 for a mistake and 2 when something could not be read, also next to a mistake; a link to nothing cannot
be read. It names all it finds in one run. Only of a catalogue whose settings do not parse `report --tracks` reads no
more, because nobody knows its track.

`report --tracks` names a catalogue without a track in `without_track` and counts nothing from it, so a mistake in it
stops no report but its own. It is then in `broken` too, a key that is there only when it names one. A repository where
no catalogue names a track needs no `tracks.toml`.

## Titles

A reader sees the title of a feature, so it says what a player can do, starting with a verb. `tally check` warns about
a title that is empty or only the id, or that names a file (`plugins.txt`), a crate (a package of `crates/` or
`engine/crates/` with a `-` in its name) or a function (`name(...)`, `a::b`). `strict_titles` turns the warning into an
error. Whether a title starts with a verb is for the review.

## Tags in tests

```rust
// tests/common/mod.rs, or a #[cfg(test)] module of the library
include!(concat!(env!("OUT_DIR"), "/tally_ids.rs"));

#[test]
fn a_missing_requirement_is_a_violation() {
    covers(&[ids::metadata::plugin_entry::REQ]);
    // ...
}
```

Name each id by its full `ids::...` path (the scanner reads the call; the compiler checks the path). The call must
be inside a `#[test]` function. More than ten ids in one test needs a `// covers-table: <reason>` comment in or
just above the test.

Data-driven cases (golden directories) list their ids in a small TOML file per case, run by one test:

```toml
# catalogue/tally.toml
[[data]]
files = "tests/golden/*/covers.toml"
test = "tests/golden.rs::every_case_prints_what_its_golden_file_says"
```

```toml
# tests/golden/req_missing/covers.toml
covers = ["metadata.plugin_entry.req"]
covers_table = "..."   # needed above ten ids
```

Tests in files the repository does not edit (nv-rs: the test files upstream owns) are tagged from a covers map
instead, a TSV per topic:

```toml
# catalogue/tally.toml
[[map]]
files = ".fork/catalogue/covers.d/*.tsv"
```

```text
test	covers	table
crates/jip/src/commands/jip_fn_linked_ref_tests.rs::set_linked_reference_links	extenders.jip_ln.setlinkedreference
```

`test` is `<file>::<function>` (the file relative to the repository root), `covers` lists full dotted ids
separated by commas or spaces, and the optional `table` column is the reason a row may name more than ten ids.
The header is `test<TAB>covers` or `test<TAB>covers<TAB>table`; empty lines and lines starting with `#` are
skipped; the file is written relative to the root with `/` and no `.`, `..` or empty segment, and a row has no more
fields than the header. `tally check` reads the named file (also outside the scan paths) and fails when the function is not a
`#[test]` there; an ignored test is warned about and never counts. Rows for one test add up for the ten-id guard.

## Workspaces

A repository of many cargo packages needs nothing extra: each test file belongs to the package of the nearest
`Cargo.toml` with a `[package]` above it (`crates/jip/src/lib.rs` is package `jip`, file `src/lib.rs`); files
of the root package, or of none, belong to `[repo] package`. A package name with `-` and its crate name with `_`
are the same package.

## tally.toml

```toml
[repo]
package = "loot-rs"      # the nextest binary id; read from Cargo.toml when absent
name = "loot-rs"         # display name

[scan]
paths = ["src", "tests"] # default

[ids]
generator = "catalogue/tally_ids_gen.rs"   # default; "" turns the copy check off

[areas]
metadata = "Metadata file"   # titles for reports

[report]
total = true                       # default; false shows only the per-area rows
leave_out_of_total = ["engine"]    # areas the first row ("All areas except ...") does not count
works_label = "works another way" # default; how reports name items that work another way (evidence `works`)
share_label = "done"               # default; the second bar reads "<share_label> share", "N% <share_label> on average"

[check]
strict_titles = false    # default; true makes a title that is not fit for a reader an error

[progress]               # see "Tracks, capabilities and stages"
track = "raul"

[[evidence]]             # an importer whose rows must agree with the declared states
kind = "tsv"             # tsv, ledger, capabilities or contracts
path = "data/implemented.tsv"
key_column = "id"
status_column = "state"
implemented = ["done"]
works = ["fallback"]     # optional, tsv only: missing, but works another way
share_column = "share"   # optional, tsv only: done/works/total per item
groups = ["engine.functions"]
```

`leave_out_of_total` keeps a very large area (such as one item per engine function) from hiding every other area in
the first row. The areas left out keep their own rows, and the JSON `totals` (which `tally check --ratchet` reads)
still count every item; the first row is the JSON `headline` (`title`, `left_out`, `counts`), absent when `total`
is false. Naming an area the catalogue does not have is an error.

Each importer turns its file into rows of an item id and whether it is implemented; `tally check` fails when a row
names an id the catalogue does not have (within `groups`) and when an item in `groups` is declared implemented or
partial but the file does not say so, or the other way round.

- `tsv`: `key_column` (default `id`) holds the full item id. With `status_column`, a row is implemented when its
  value is one of `implemented`; without, every row is.
  Two optional keys add what the bar alone cannot say:
  - `works = ["fallback"]`: values of `status_column` that mean the item is not implemented but works another way
    (through a fallback, or the original program's own code). Such an item stays missing everywhere (bars, totals,
    the ratchet, the check), and reports also count it as `works`: a grey-blue segment after the implemented ones,
    a legend entry "N of them: <works_label>", a Markdown column, `counts.works` and the item's `works` in the JSON.
    It is not listed as a gap. A value in both `implemented` and `works` is an error; `works` needs `status_column`.
  - `share_column = "share"`: a column with each item's share as `done/works/total` in whole units (for example
    functions): `done` units are done, `works` more work another way, out of `total` (above 0; `done + works` at
    most `total`; an empty cell is no share). Each group and area with shares gets `share` in the JSON (`items`,
    and the averages `done` and `works` as fractions, each item counting once whatever its size), a table in the
    Markdown report, a `share:` line in the terminal report, and in the picture a second bar under the area's bar:
    the average done share, the share that works another way, and the rest.
  `report` reads these files too, so they must exist when it runs. Other importers refuse both keys.

- `ledger`: the per-function ledger of nv-rs (`scripts/ledger --tsv <file>`: `address`, `name`, `status`, ...).
  `groups` names exactly one group, the group of the functions; the item of the function at `00401000` is
  `<group>.f00401000` (`f` and eight lower-case hex digits). A function is implemented when its `status` is
  `translated` or `static init (table)` (override with `status_column` and `implemented`; the address column with
  `key_column`).

- `capabilities`: nv-rs `.fork/capabilities.json`, the script commands each built-in extender implements
  (`extenders[].id`, `commands.implemented_names`). `groups` lists one group per extender to compare: the group whose
  last segment is the extender id as a segment (`jip-ln` is `jip_ln`). Every listed command is an implemented item
  of that group; extenders without a group are left out, and a group without an extender is an error. A command's
  item is its name as a segment: lower case, other characters `_`, `x` in front when it does not start with a letter, `_` after a Rust
  keyword (`GetLNVersion` is `getlnversion`, `Return` is `return_`). A name listed twice counts once; two different
  names that become the same item are an error, and so is an `implemented` count that differs from the list.
  The reference lists (every command of an extender) come from the extenders' own repositories through `manual` or
  `tsv` sources.

- `contracts`: the JSON of the features that the TTW installer supports, saved to a file first. `groups` names exactly one group;
  every manifest feature a Contract lists under `supports.features[].id` is an implemented item of it, the id as a
  segment (`asset_op:3` is `asset_op_3`, `variable:%DESTINATION%` is `variable__destination_`). A document that is
  not `ttwright-contracts`, a feature without an id and two features that become one item are errors.

```toml
[[evidence]]
kind = "capabilities"
path = ".fork/capabilities.json"
groups = ["extenders.xnvse", "extenders.jip_ln"]
```

```toml
[[evidence]]
kind = "contracts"
path = "target/contracts.json"   # written before tally check
groups = ["install.features"]
```

```toml
[[evidence]]
kind = "ledger"
path = "target/ledger.tsv"   # written by CI before tally check
groups = ["engine.functions"]
```

## sources.toml

```toml
[[source]]
id = "libloot"
name = "libloot"
repo = "https://github.com/loot/libloot"
tag = "0.29.7"
commit = "<40 hex digits the tag points to>"
licence = "GPL-3.0-or-later"
read = "2026-11-24"              # the date the upstream files were read
extractor = "manual"             # manual (written by hand from the files below), tsv or ledger
list = "ref/libloot.tsv"         # relative to the catalogue directory
sha256 = "<SHA-256 of the list>"

[source.upstream]                # SHA-256 of each upstream file at that commit
"docs/metadata/conditions.rst" = "<hex>"

[source.tsv]                     # extractor = "tsv" only
from = "research/engine_map.tsv" # one of the upstream files
key_column = "addr"
title_column = "name"
where_column = "status"          # optional filter
where_value = "translated"

[source.ledger]                  # extractor = "ledger" only
from = "research/engine-map/engine_map.tsv"   # one of the upstream files, with address and name columns
```

The `ledger` extractor makes one row per function: key `f` and the address as eight lower-case hex digits, title
the function's name or, when it has none, its address (`0x00401020`); lines starting with `#` are skipped. With
`items_from` on the group, every function is an item.

A list is TSV with the header `key<TAB>title`. `tally check` fails when a list's SHA-256 is not its pin, when an
item refers to a row the list does not have, and when a row has no item (add one with status missing, n/a or
deferred). `tally refs fetch` downloads the upstream files at the commit (with `curl`), checks their hashes and,
for `tsv` and `ledger`, builds the list again (`--update` writes it and prints the new pin).
