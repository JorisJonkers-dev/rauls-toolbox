# Checking generated LOD

Summary: check a generated LOD folder against the game's formats and inspect single files with `raul lod verify`, `probe`, `landmarks`, `bands` and `heightmap`.

These commands read; they never change the Data folder or the LOD folder. Their output is numbers and file
names only. They serve a mod author who wants to know whether generated LOD is well formed and whether two runs agree.

## State

Built. The commands on this page are in the new `raul`. The program `lodwright` has the same ones, and goes later.
Judging how the LOD looks in the game is not done by any command (see Limits).

## How to use it

```sh
raul lod verify                                      # the LOD of the active Profile: every file read again and checked
raul lod verify lod-out                              # the same for a folder
raul lod verify lod-out --reference lod-other --water-iou 0.9 --height-tolerance 2 --json
raul lod probe nif lod-out/some-block.nif            # structure and numbers of one file (nif, dds, settings, dtl)
raul lod heightmap --world MadeUpWorld --out height.pgm
raul lod landmarks marks.tsv --json > base.json      # which named landmarks are in the LOD
raul lod landmarks marks.tsv --baseline base.json    # exit 1 when one of them is gone
raul lod bands run1.json run2.json run3.json         # the smallest and largest value of each number in several checks
```

`landmarks` and `heightmap` take the plugins of a Profile (`--instance`, `--profile`), or `--data` with `--plugins`, with
`--plugin` for single plugins, or with both.

## What happens

- `verify <folder>` re-reads every NIF and writes it back byte for byte, and checks indices, bounds, UVs, texture formats
  and mips, names and settings. It prints a count line, for example `4 terrain blocks, ... 0 errors, 0 differences`.
  Exit 0 clean, 1 findings, 2 the folder cannot be read or holds no LOD, 5 a wrong command line.
- `verify` reads the archives (`.bsa`) directly in the folder too, so the packed LOD of a Profile is checked like loose
  files. It unpacks nothing on the disk: it takes one file at a time out of the archive. Of a loose and a packed file with
  the same name the loose one is checked. An archive that cannot be read is an error of the check. A file larger than
  256 MiB, loose or packed, is not read and is an error.
- A folder with no LOD in it, neither loose nor packed, is refused (exit 2): nothing was checked, so it is no success.
- With `--reference <folder>` it also compares names and block types, measures the water overlap per terrain block
  (`--water-iou X` marks a block under X as a difference), compares terrain height (`--height-tolerance U` marks a block
  whose largest difference is over U), and checks that each object block is exact. `--known-differences FILE` names
  differences to accept.
- `landmarks` looks named landmarks (a tab separated file) up in a generated output: written or not, block, shape and cell
  segment. With `--baseline` it compares with an answer that `--json` saved earlier, and exits 1 when a landmark that was
  written is gone. For a Profile it goes by the LOD settings: a landmark that a setting leaves out is `excluded` and says
  so, and one that a rule of yours takes in is looked up although no plugin marks it. The run may make a far shape for a
  landmark without a far model; that shape is not looked up, and the answer says it. For files it goes by the defaults, so it
  does not know the `--include` rules and the `--far-shapes` of a run.
- `bands` reads several `verify --json` reports of the same inputs and prints the minimum and maximum of each statistic,
  the tolerance bands of an A/B comparison.
- `probe` prints only structure and numbers (NIF header and shapes, DDS header and channel statistics, settings or `.dtl`
  size and leading integers). A file of another kind exits 3. `heightmap` writes the height raster of a world as a 16-bit
  PGM, north up, to a new file; it refuses one that is there already, and one inside the data folder.
- A folder inside a git working tree is refused unless `--allow-in-repo` is given for that run.
- `lodwright schema <verify|...>` prints the JSON Schema of a document; `lodwright contracts --json` lists the contract
  versions this build speaks.

## Limits and known faults

- A pass of `verify` says the files are well formed, not that the game loads them or that they look right; in-game
  acceptance is owner only ([gap list](../components/lodwright/gap-list.md)).
- `landmarks` reads the blocks of objects as loose files. It does not find them in LOD that is packed into an archive.
- Water overlap and height differences need a reference folder. The statements about the game in
  [lodwright's spec](../components/lodwright/spec/README.md) are all marked unverified.

## Where it lives

- Component pages: [lodwright](../components/lodwright.md); see also [lod-generation.md](lod-generation.md).
- Crates: [`raul-jobs`](../../crates/raul-jobs/src/lod.rs), [`lodwright-api`](../../crates/lodwright-api/) (`verify.rs`,
  `probe.rs`, `landmarks.rs`, `heightmap.rs`), [`lodwright-cli`](../../crates/lodwright-cli/),
  [`lodwright-core`](../../crates/lodwright-core/), [`lodwright-contract`](../../crates/lodwright-contract/).
- Tests: `crates/raul-jobs/src/lod/tests.rs`, `crates/lodwright-api/tests/inspect.rs`, `crates/lodwright-cli/tests/` (`cli.rs`, `probe.rs`, `landmarks.rs`, `bands.rs`, ...); the regression notes are in [`docs/components/lodwright/regressions/`](../components/lodwright/regressions/).
