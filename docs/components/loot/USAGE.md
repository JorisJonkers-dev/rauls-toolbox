<!-- Ported-From: loot-rs@52dfb392bbfcb3f9b8eaa935bf38c47687e2c0b4 docs/USAGE.md -->
# Using loot-rs

The [README](README.md) is the short version. This page has how the old Toolbox used loot-rs, the library and the
commands, what it does not do, executable versions, and the downloads of the old repository.

This page came with the code from the repository `loot-rs`. Here the library is the crate `loot-api`, and
nothing is published yet. The program `loot-rs` is gone: `raul sort` does this now.

## Used from the old Toolbox

The **Load order** page of the old Toolbox sorts the plugins of the active profile with loot-rs (through
`nvmod-sort`, which links it). It shows every move, each plugin's group and the masterlist's messages before
anything changes; **Apply** writes the order, and the change can be undone.

<p align="center">
  <em>Picture, not carried into this repository: raul's Load order page: a preview of three moves with their groups and the masterlist's messages</em>
  <em>Picture, not carried into this repository: raul's Load order page when the plugins are already in the masterlist's order</em>
</p>

The same from the command line of this repository: `raul sort` shows the moves and asks before it writes them. See
[load order sorting](../../features/load-order-sorting.md).

## On its own

As a library, `loot_api::api::sort(load_order, masterlist, data_dir, options)` returns the sorted order, the messages
and Bash Tags that apply, the findings, and the cleaning data that matches the installed files. See
[API.md](API.md) for the contract and the sorting algorithm (a port of libloot's plugin graph, see
[COMPATIBILITY.md](COMPATIBILITY.md)).

From the command line, without an Instance:

```text
raul sort files --masterlist <masterlist.yaml> --plugins <plugins.txt> --data <Data dir> [--json]
raul sort check --masterlist <masterlist.yaml> --plugins <plugins.txt> --data <Data dir> [--strict-groups]
```

`sort files` prints the load order sorted with LOOT's algorithm and what applies to it; `sort check` reports which rules a given
order breaks. Neither writes anything. The details of both are below.

## Use (command line)

`raul sort files` takes the same arguments as `raul sort check` and prints the load order sorted with LOOT's algorithm (see
[API.md](API.md)), with what applies to it; `--json` prints it for tools. It writes nothing. `--mode minimal` moves only
the plugins that a hard rule forces, and says why. The rest of this section describes `check`.

```text
raul sort check --masterlist <masterlist.yaml> --plugins <plugins.txt> --data <Data dir> [--strict-groups]
```

* `--masterlist`: a LOOT masterlist (for example `masterlist.yaml` from https://github.com/loot/falloutnv).
* `--plugins`: the load order, a `plugins.txt` (the active-only style MO2 writes for New Vegas, or the `*` style).
  The order of the lines is the load order.
* `--data`: the game's `Data` directory (for MO2, a directory that already shows the merged files). Paths in
  conditions are relative to it; `..` reaches the game directory. File names are matched case-insensitively.
* `--game-dir`: the game directory, when `..` of `--data` is not it (a staging folder).
* `--extra-data`: a further data directory, searched before `--data`. It can be given more than once.
* `--userlist`: a userlist merged over the masterlist.
* `--prelude`: a file that replaces the masterlist's `prelude:` section.
* `--language`: a language for the message texts, most wanted first. It can be given more than once.
* `--json`: one document for programs instead of text. `raul schema sort_check` prints its JSON Schema.

It prints, for every installed plugin of the load order that has something to report:

* the messages whose condition holds, and the Bash Tags suggested (`+Tag` add, `-Tag` remove);
* `[problem]` lines (hard): a `req` file that is missing, an `inc` file that is present, an `after` plugin
  (or a `req` plugin) that loads later than the plugin;
* `[note]` lines (soft): group-order violations, an undefined group, conditions that could not be evaluated.

Listed plugins that are not in `Data` are named too.

Group findings are soft unless `--strict-groups` is given, see [GROUPS.md](GROUPS.md).

Exit code `0`: no hard violation. `1`: at least one hard violation (with `--strict-groups`, group violations and
undefined groups count too). `2`: an input that cannot be read. `5`: a wrong command line. `check` does not sort and writes nothing.

## What it does NOT do

* The library, `raul sort files` and `raul sort check` write no `plugins.txt`, no `loadorder.txt` and nothing else; only `raul sort` writes, after it asked. `sort` (command line and library) sorts: it is a
  port of libloot's plugin graph (masters, `req`, `after`, groups, record overlap, archive (BSA) overlap, tie-breaks),
  and `dirty` / `clean` CRCs are compared with the installed files. What is ported and what is not is listed in
  [COMPATIBILITY.md](COMPATIBILITY.md).
* It does not run the game, Wine, Proton or MO2, and it does not download the masterlist or update it.
* `version` and `product_version` on executables and DLLs need the cargo feature `executable-versions`, which is on by
  default (below). An item guarded by a condition this crate cannot evaluate is not applied and is reported as unsupported (with a
  count at the end); it is never guessed.
* No Markdown rendering: message text is returned as the masterlist writes it.
* `check` looks only at the plugin list you give and does not sort. Its group findings are pairwise: it does not drop
  the group rules that `sort` drops because they clash with a master, `after` or `req` rule, so `check` can show a
  group note that `sort` (and LOOT) would not enforce. `sort` reports only the group rules it really dropped
  (`dropped_group_rules`).

Every LOOT feature is listed as supported, partial or unsupported in [COMPATIBILITY.md](COMPATIBILITY.md).

## Executable versions

The cargo feature `executable-versions` is on by default. `--no-default-features` leaves it out. With it, `version(path, ...)` and `product_version(path, ...)` on a `.exe` or `.dll` under `Data` (or `..`,
the game directory) read the file's PE version resource and compare it with LOOT's version grammar, through
[`loot-condition-interpreter`](https://github.com/loot/loot-condition-interpreter) (MIT, by the LOOT authors). The
interpreter depends on `esplugin` (GPL-3.0); this project is GPL-3.0 as well. A file that does not exist makes the condition false, as in
LOOT; a file that is not a PE image, or whose headers are out of bounds, is a condition error (the item is not
applied). The file is read once with every size checked and the interpreter is given only the validated version block, in a minimal image in a private temporary directory. `version()` on a plugin (`.esp`, `.esm`) needs no feature: it is read from the description field by this crate's own
port of libloot's rules (`crates/loot-core/src/version.rs`). Every size read from the file is checked before the interpreter sees it, see
[RESOURCE-LIMITS.md](RESOURCE-LIMITS.md).

## Systems and packages

In this repository the merge queue and the nightly run test the crates on Linux, macOS and Windows; a pull request
tests on Linux ([docs/ci.md](../../ci.md)). Nothing is published from here yet.

Everything below is about the releases of the old repository `loot-rs`. The `loot-rs` program is published for Linux x86-64 as an OCI package
(below) and for macOS as the release asset `loot-rs-universal-apple-darwin.tar.gz` (one binary for Apple silicon and
Intel, with its `.sha256`).

### Packages

The `loot-rs` program is published on each release as an OCI package on ghcr.io:

`ghcr.io/jorisjonkers-dev/loot-rs:<version>-x86_64-unknown-linux-gnu`

where `<version>` is the release tag without the leading `v`. The package is a `tar.gz` archive with the binary and
`LICENSE`. The package is an OCI artifact with one layer; the layer is that archive, and its digest equals the
"Archive SHA-256" in the release notes. `loot-rs --version` prints the version of an installed program, to match it to
a release.

Verify it with:

```sh
gh attestation verify oci://ghcr.io/jorisjonkers-dev/loot-rs:<version>-x86_64-unknown-linux-gnu --repo JorisJonkers-dev/loot-rs
```

This needs `gh` 2.49 or newer (older versions, such as the 2.46 of Debian 13, have no `attestation` command) and
a GitHub token: run `gh auth login` or set `GH_TOKEN`, even though the package and its attestation are public.

#### Pulling and verifying without a login or docker

The package is public, so an anonymous token is enough. With `curl`, `python3` and `sha256sum` (replace `<version>`):

```sh
TAG=<version>-x86_64-unknown-linux-gnu
TOKEN=$(curl -s "https://ghcr.io/token?scope=repository:jorisjonkers-dev/loot-rs:pull" | python3 -c 'import sys,json;print(json.load(sys.stdin)["token"])')
# the manifest (keep the digest header: it is the manifest digest) and the layer it names
curl -s -D headers.txt -H "Authorization: Bearer $TOKEN" -H "Accept: application/vnd.oci.image.manifest.v1+json" \
  -o manifest.json "https://ghcr.io/v2/jorisjonkers-dev/loot-rs/manifests/$TAG"
LAYER=$(python3 -c 'import json;print(json.load(open("manifest.json"))["layers"][0]["digest"])')
curl -sL -H "Authorization: Bearer $TOKEN" -o loot-rs.tar.gz "https://ghcr.io/v2/jorisjonkers-dev/loot-rs/blobs/$LAYER"
sha256sum loot-rs.tar.gz    # equals the Archive SHA-256 of the release notes and the layer digest
```

To verify the attestation without a login, fetch its bundle from the public API (the digest is the manifest digest
from `headers.txt`, `docker-content-digest`) and give it to `gh`, which then needs no token:

```sh
DIGEST=$(grep -i '^docker-content-digest:' headers.txt | tr -d '\r' | cut -d' ' -f2)
curl -s "https://api.github.com/repos/JorisJonkers-dev/loot-rs/attestations/$DIGEST" \
  | python3 -c 'import sys,json;[print(json.dumps(a["bundle"])) for a in json.load(sys.stdin)["attestations"]]' > bundle.jsonl
gh attestation verify oci://ghcr.io/jorisjonkers-dev/loot-rs:$TAG --bundle bundle.jsonl --repo JorisJonkers-dev/loot-rs
```

`gh` exits 0 when the bundle verifies. The unauthenticated GitHub API allows 60 requests an hour per address.

To republish an existing tag, for example after the package was renamed, run the release workflow by hand on `main` with the tag and `publish` set: `gh workflow run release.yml -R JorisJonkers-dev/loot-rs --ref main -f tag=vX.Y.Z -f publish=true`. The run pushes the package of that tag again and adds its reference to the release notes. Without `publish=true` it is a dry run that pushes nothing.
