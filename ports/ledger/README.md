# The ledger

One file per ported piece: `ports/ledger/<source>/<id>.toml`. One file per piece means two
ports never edit the same file.

`<source>` is the id of the source in [`../sources.toml`](../sources.toml). `<id>` is a short
name for the piece, in lower case with hyphens. An id is never reused.

## An entry

```toml
id = "launcher-steam-detect"
source = "nv-rs"
upstream_path = "crates/nv-launcher/src/steam.rs"
upstream_commit = "<the full commit id>"
home = "crates/nvplay-install/src/steam_detect.rs"
kind = "adapted"
scan = "clear"
license = "GPL-3.0-or-later AND MIT"
notices = ["LICENSE", "LEGAL.md#licence"]
reason = "Steam library discovery on all three platforms"
reviewed_by = "<a person or a reviewer agent>"
```

| Key | Holds |
| --- | --- |
| `id` | The file's name without `.toml` |
| `source` | The source's id in `sources.toml` |
| `upstream_path` | The file or folder in the source. A list when the piece spans several. |
| `upstream_commit` | The commit the piece was read at, in full |
| `home` | Where the piece lives here. Left out for the kinds `spec` and `reference`. |
| `kind` | One of the kinds below |
| `scan` | The scan result of every upstream file used: `clear` or `review`. Only an entry of kind `spec` may say `excluded`, because nothing is taken. |
| `license` | The SPDX expression of the piece, as its source states it. The key is spelled `license` in every data file, as SPDX and Cargo spell it. |
| `notices` | The notice files of the source that go with the piece |
| `reason` | Why the piece was taken, in one line |
| `reviewed_by` | Who checked the entry against the change. For a tier B source, also add `derived_note`: the reviewer's statement that the piece holds nothing derived from the game. |

## Kinds

| Kind | Meaning | What lands here |
| --- | --- | --- |
| `direct` | Taken as it is, with its notices | The file, unchanged apart from paths and names |
| `adapted` | Taken and changed to fit our crates, names and tests | The changed file. The entry keeps the upstream commit, so the difference stays visible. |
| `reimplementation` | Our own code, written after reading a clear piece | New code. The entry names what was read. |
| `spec` | Behaviour worth having, from a source that may not be read by the build side | Nothing from the source. The analysis side writes a spec; a builder implements it later. |
| `reference` | Useful to know, nothing to take | The entry only |

A piece that is not worth taking gets no entry. It is noted in the upstream digest.

## Hard limits

CI checks these. No reviewer or agent can waive them.

- Every file under a ported crate has an entry.
- Every upstream file an entry names scanned `clear` or `review` at that commit.
- No marker string of any source appears in a change.
- The licence of the piece fits the tier of its source.

## Commands

An entry of kind `direct`, `adapted` or `reimplementation` needs `upstream_path`, a full
`upstream_commit`, `home`, `scan`, `license` and `reason`. An entry of kind `spec` or
`reference` needs only `id`, `source`, `kind` and `reason`. Unknown keys are refused.

| Command | Does |
| --- | --- |
| `cargo xtask upstream fetch <source>` | Clones or updates a source in the cache outside the repository |
| `cargo xtask upstream scan <source> [<path>]` | Says for every file: clear, review or excluded |
| `cargo xtask upstream diff <source>` | Lists upstream files of ledger entries that changed since the entry's commit |
| `cargo xtask upstream scan-diff --base <rev>` | Refuses a change that holds a marker string |
| `cargo xtask ledger add --source <s> --id <id> --kind <kind>` | Writes a new entry; never overwrites one |
| `cargo xtask ledger check` | Checks the hard limits |
| `cargo xtask ledger status` | Shows how far each piece has drifted from its source |
