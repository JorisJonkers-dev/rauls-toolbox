# Third-party work and how it may be used

Every third party whose work the engine or Raul has to stand in for or work with, apart from
the game itself. The rule is [ADR 0048](adr/0048-third-party-code.md). The tier and the
address of each are in `ports/sources.toml` under the id given here; this page adds the path.
A pull request that ports from a new third party, or changes a path, updates this table.

Paths:

- **port**: published source under a licence that fits; taken piece by piece with a ledger
  entry, the notice and the `Port of` mark.
- **port, reviewed**: the same, and each piece needs a reviewer's note that it holds nothing
  derived from the game's program.
- **rebuild**: clean-room, from public documentation, dependent mods' files and observation.
- **reference**: nothing is taken.

The `Status` column says whether code has been taken: `none yet`, `taken`, or ``taken via `<ledger
entry>` `` for code that arrived with a seed from another repository of the owner. A row that is
`taken` has a `Port of` mark in code or a ledger entry of its source;
`cargo xtask lint` compares the marks with this table and with `ports/sources.toml`.
A mark reads `Port of <name> <version> (<40-character commit>), <file>: <function>`, in a comment,
with the name as this table or its source id writes it.

| Third party | Source id | Licence | Path | Status | Note |
| --- | --- | --- | --- | --- | --- |
| xNVSE | `xnvse` | none stated | rebuild | none yet | Its documented interface: commands, opcodes, plugin interface, co-save format |
| JIP LN NVSE | `jip-ln-nvse` | GPL-3.0 | port, reviewed | none yet | Function bodies that are the author's own logic; the rest is rebuilt |
| JohnnyGuitar NVSE | `johnnyguitar-nvse` | LGPL-2.1 | port, reviewed | none yet | As JIP LN |
| AnhNVSE | `anh-nvse` | GPL-3.0 (recorded from the nv-rs register on 2026-12-14, not yet read here) | port, reviewed | none yet | As JIP LN |
| UI Organizer | `ui-organizer` | MIT (recorded from the nv-rs register on 2026-12-14, not yet read here) | port, reviewed | none yet | Menu XML merging |
| ShowOff xNVSE | `showoff-nvse` | none stated | rebuild | none yet | |
| kNVSE | `knvse` | none stated | rebuild | none yet | Animation interface that mods rely on |
| lStewieAl's Tweaks | none: no public repository | none known (a source archive circulates, with no licence; it is not a source here) | rebuild | none yet | Identity, settings and script commands that mods check for; fixes for the original program are not needed |
| Mod Configuration Menu plugin | none: DLL only | none | rebuild | none yet | The commands its menu scripts call |
| Psycho, VATS Lag Fix, ActorCause Save Bloat Fix | `psycho`; the others DLL only | none | reference | none yet | Fixes for faults of the original program; a fault the engine shares is fixed from observation |
| Tale of Two Wastelands plugin | none: DLL only | none | rebuild | none yet | From its public command list and its own scripts |
| D3DX 9 (Microsoft) | `wine` | proprietary; Wine is LGPL-2.1-or-later | port from an open implementation | none yet | Texture loading and conversion behaviour, checked against recorded output |
| DirectSound (Microsoft) | `wine` | proprietary; Wine is LGPL-2.1-or-later | port from an open implementation | none yet | Mixing behaviour, where the engine must match it |
| Bink (RAD Game Tools) | `byroredux`, `ffmpeg` | proprietary; ByroRedux MIT, FFmpeg LGPL-2.1-or-later | port, reviewed | none yet | The game's own movies |
| Depth Resolve (pr0bability/fnv-depth-resolve) | `depth-resolve` | GPL-3.0 (recorded from the nv-rs register on 2026-12-14, not yet read here) | port, reviewed | none yet | A graphics plugin whose source is public; ported from that source, never from its DLL or compiled shaders. It hooks the game's rendering, so each piece needs the reviewer's note |
| libvorbis, libogg (Xiph.Org) | `libvorbis` | BSD (recorded from the nv-rs register on 2026-12-14, not yet read here; the nv-rs fork names BSD-3-Clause, libvorbis 1.2.0 and libogg 1.1.3) | port, reviewed | none yet | The audio decoder the game links; ported from the published source at a recorded commit |
| NVForever | `nvforever` | GPL-3.0-or-later | port | taken | Format crates, headless simulation, code-mod host; piece by piece with a ledger entry (docs/port-map.md). Taken so far: the zlib helper (`nvdata-inflate`), the plugin container (`nvdata-esm`) the script bytecode decoder (`nvdata-script`, `nvdata-esm`), without the function table data, and the record schemas with typed decode and encode (`nvdata-records`) |
| NVRE | `nvre` | GPL-3.0-or-later | port | taken | Schemas with confidence per field; the editor and the script compiler later. Taken so far: the record layouts of `schemas/` (Fallout 3 and New Vegas), merged with those of NVForever in `nvdata-records`; only its `schemas/` folder was read |
| xEdit | `xedit` | MPL-2.0 | port, reviewed | taken via `ports/ledger/lodwright-rs/lodwright-gen.toml` | Already in `lodwright-gen` (tree LOD lists), through the lodwright-rs seed |

## Documentation sites and the licence of their text

What is known of the text of each site, and the row of the table below that applies. A licence
that was not read here is marked: it is recorded from the nv-rs register of 2026-12-14 and stays
so until someone reads the site's own statement. Saved copies of pages are in the private archive
([source-archive.md](source-archive.md)).

| Site or source | Licence of its text | Class below | Recorded |
| --- | --- | --- | --- |
| UESP wiki (`en.uesp.net`, `geck.uesp.net`) | CC BY-SA 2.5, stated on its pages | CC BY-SA | Recorded from the nv-rs register on 2026-12-14, not yet read here |
| GECK Wiki (`geckwiki.com`, `geck.bethsoft.com`) | Its own terms allow copying for non-commercial purposes only (stated on its policy, about and disclaimer pages) | Non-commercial | Recorded from the nv-rs register on 2026-12-14, not yet read here |
| Nexus Mods pages (description, documentation, changelog, forums) | All rights reserved by the site; a mod's own permissions may say more | Not stated, or all rights reserved | Recorded from the nv-rs register on 2026-12-14, not yet read here |
| Viva New Vegas and The Best of Times guides (ModdingLinked) | Not stated on the saved pages | Not stated, or all rights reserved | Recorded from the nv-rs register on 2026-12-14; the saved pages state none |
| ModdingLinked settings packs for lStewieAl's Tweaks (`stewie-tweaks-inis`) | MIT | MIT, BSD, GPL, LGPL; the comments in the files are the plugin author's own text and are not taken | Recorded from the nv-rs register on 2026-12-14, not yet read here |
| READMEs and wikis of projects on GitHub | The repository's licence; none stated for xNVSE, kNVSE, ShowOff and Psycho | By the repository's licence; none stated means reword and cite | Recorded from the nv-rs register on 2026-12-14, not yet read here |
| Portmod package pages | Not stated on the saved pages | Not stated, or all rights reserved | Recorded from the saved pages |

## Where the text of documentation may go

| Licence of the text | In a spec or other documentation file | In code, comments, test data, build inputs |
| --- | --- | --- |
| MIT, BSD, GPL, LGPL | Quoted, with the notice | Quoted, with the notice |
| CC BY-SA (UESP) | Quoted, with attribution and the licence | Never |
| Non-commercial (the GECK Wiki) | Never: reword and cite | Never |
| Not stated, or all rights reserved (mod pages, most guides) | Never: reword and cite | Never |

Interface facts (names, opcodes, syntax, parameter and return types, setting keys) are not
text of a source and may be stated anywhere. Saved copies of pages are kept in the owner's
private archive, never here.

## Differences from the nv-rs fork

The owner's nv-rs fork wrote the same rule first. This repository is stricter in four places, so
a habit from the fork does not carry over.

1. **Non-commercial text is never copied.** The fork allows marked excerpts of the GECK Wiki in
   its clean-room files. Here a spec rewords and cites, and the file holds no excerpt, marked or
   not.
2. **The game's program is not a source.** The fork translates it. Here the ladder is
   documentation, the player's data files, then observation; static analysis is the last
   resort that only the owner approves, one question at a time
   ([research-method.md](research-method.md)).
3. **The translation marker is refused.** The scan refuses the words that label code translated
   from the game, in every file but the few the register of sources exempts. A port here carries
   `Port of <name> <version> (<commit>), <file>: <function>` and `Ported-From:` instead
   (ADR 0048, point 8). Work from the fork that carries the old marker is stopped and reviewed.
4. **Licensed extender source is "port, reviewed".** A licence does not make a piece safe: each
   piece needs a reviewer's note that it holds nothing derived from the game's program, as the
   `Path` column says. What does not pass is rebuilt from the documented interface.
