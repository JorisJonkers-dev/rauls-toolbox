# Checking generated LOD

Summary: check a generated LOD folder against the game's formats and inspect single files with `lodwright verify`, `probe`, `landmarks`, `bands`, `heightmap` and `doctor`.

These `lodwright` commands read; they never change the Data folder or the LOD folder. Their output is numbers and file
names only. They serve a mod author who wants to know whether generated LOD is well formed and whether two runs agree.

## State

Built. Judging how the LOD looks in the game is not done by any command (see Limits).

## How to use it

```sh
lodwright doctor ~/data-folder                       # the folder exists; prints nothing taken from it
lodwright verify ~/lod-out                           # every file re-read and checked
lodwright verify ~/lod-out --reference ~/lod-other --water-iou 0.9 --height-tolerance 2 --json
lodwright probe nif ~/lod-out/some-block.nif         # structure and numbers of one file (nif, dds, settings, dtl)
lodwright heightmap --data ~/data-folder --load-order plugins.txt --world MadeUpWorld --out ~/height.pgm
lodwright landmarks --request req.json --landmarks marks.tsv --baseline base.json
lodwright bands run1.json run2.json run3.json        # min and max per statistic over several verify reports
```

## What happens

- `verify <folder>` re-reads every NIF and writes it back byte for byte, and checks indices, bounds, UVs, texture formats
  and mips, names and settings. It prints a count line, for example `0 terrain blocks, ... 0 errors, 0 differences`.
  Exit 0 clean, 1 findings, 2 usage error, 3 the folder cannot be read.
- With `--reference <folder>` it also compares names and block types, measures the water overlap per terrain block
  (`--water-iou X` marks a block under X as a difference), compares terrain height (`--height-tolerance U` marks a block
  whose largest difference is over U), and checks that each object block is exact. `--known-differences FILE` names
  differences to accept.
- `landmarks` looks named landmarks (a tab separated file) up in a generated output: written or not, block, shape and cell
  segment. With `--baseline` it exits 1 when a landmark that was written is gone; `--write-baseline` saves a report.
- `bands` reads several `verify --json` reports of the same inputs and prints the minimum and maximum of each statistic,
  the tolerance bands of an A/B comparison.
- `probe` prints only structure and numbers (NIF header and shapes, DDS header and channel statistics, settings or `.dtl`
  size and leading integers). `heightmap` writes the height raster of a world as a 16-bit PGM, north up.
- A folder inside a git working tree is a usage error unless `--allow-in-repo` is given for that run.
- `lodwright doctor` exits 1 when the folder does not exist or is not a folder. A file that cannot be read exits 1 for
  `probe`, naming what is wrong (for example a DDS that ends inside its header).
- `lodwright schema <verify|...>` prints the JSON Schema of a document; `lodwright contracts --json` lists the contract
  versions this build speaks.

## Limits and known faults

- A pass of `verify` says the files are well formed, not that the game loads them or that they look right; in-game
  acceptance is owner only ([gap list](../components/lodwright/gap-list.md)).
- Water overlap and height differences need a reference folder. The statements about the game in
  [lodwright's spec](../components/lodwright/spec/README.md) are all marked unverified.

## Where it lives

- Component pages: [lodwright](../components/lodwright.md); see also [lod-generation.md](lod-generation.md).
- Crates: [`lodwright-cli`](../../crates/lodwright-cli/) (`probe.rs`, `landmarks.rs`), [`lodwright-api`](../../crates/lodwright-api/),
  [`lodwright-core`](../../crates/lodwright-core/), [`lodwright-contract`](../../crates/lodwright-contract/).
- Tests: `crates/lodwright-cli/tests/` (`cli.rs`, `probe.rs`, `landmarks.rs`, `bands.rs`, ...); the regression notes are in [`docs/components/lodwright/regressions/`](../components/lodwright/regressions/).
