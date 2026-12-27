# Notice of the base mesh and the targets of MakeHuman

The bodies and the heads of the people in the made-up town are worked out from the base mesh of
[MakeHuman](https://github.com/makehumancommunity/makehuman) and from its targets. A target is a list of how far points of that mesh
move, for one trait such as age or the length of a nose.

## Terms

`LICENSE.md` of MakeHuman, read on 26 December 2026 at the tag `v1.3.0`, gives these assets under CC0 1.0, and the first lines of each
file say it again. The whole text is `CC0-1.0.txt`. CC0 asks for nothing, not even for this notice. It stands here so that everybody
sees where the people come from.

- **Not taken**: the program of MakeHuman, which is under the AGPL and was not opened. Also not its skeletons, weights, skins, hair and
  clothes, and no asset of anybody else.
- **None of the files is in this repository.** They are fetched when somebody asks for it, checked against the digest in
  `crates/nvdev-town/src/kits/people/source.toml`, and kept below `.synth/`, which Git does not see. Without them the town has round
  stand-ins.
- The people are invented. None of them is made after somebody who lives or lived.
- **Nobody of MakeHuman has anything to do with this project or supports it.**

## Files

From commit `1f508f6083b2f823dab15de924b3bde72e08d77c`, below `makehuman/data/`: 250 files with 10.0 million bytes. The path, the SHA-256
and the size of each stand in `crates/nvdev-town/src/kits/people/source.toml`.

| Folder | Files |
| --- | --- |
| `3dobjs` | 1 |
| `targets/asym` | 58 |
| `targets/cheek` | 16 |
| `targets/chin` | 14 |
| `targets/ears` | 12 |
| `targets/expression/units/caucasian` | 20 |
| `targets/eyebrows` | 6 |
| `targets/eyes` | 40 |
| `targets/forehead` | 8 |
| `targets/head` | 8 |
| `targets/macrodetails` | 25 |
| `targets/mouth` | 14 |
| `targets/neck` | 2 |
| `targets/nose` | 26 |
