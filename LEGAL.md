# Legal

rauls-toolbox is an independent, unofficial project. It is not affiliated with, endorsed by or
sponsored by Bethesda Softworks, ZeniMax Media, Obsidian Entertainment, Microsoft, Valve, GOG or
NVIDIA. Fallout and Fallout: New Vegas are trademarks of their owners. The names are used here
only to say what this software is compatible with.

**Playing needs a purchased copy of Fallout: New Vegas.** This project ships no game content.
The engine reads the player's own data files and starts only after it has confirmed, against
the player's own Steam or GOG account, that the player owns the game.

This file is not legal advice. The legal review was done on 1 January 2027, and the owner
found the project as it is set up, and its rule against direct ports, sufficient
([ADR 0063](docs/adr/0063-the-legal-review-is-done.md)).

## Licence

The project's own code is licensed under the GNU General Public License, version 3 only
(`GPL-3.0-only`, see [LICENSE](LICENSE)). Code taken from other projects keeps its own licence
and notices; every such piece is recorded under `ports/ledger/`. Files under the MPL-2.0 stay
under the MPL-2.0. The code-mod SDK and its WIT interface are GPL-3.0, so a code mod built with
them must use a GPL-3.0-compatible licence.

## The copyright rules

These rules come first. A change that breaks one is not merged, however good it is. Each rule
has a check, so no rule depends on someone remembering it. The rules below are copied word for
word from section 4 of [docs/PLAN.md](docs/PLAN.md); section and decision numbers in them refer
to that document. If the two ever differ, that is a defect: fix both in one commit, with an ADR.

| # | Rule | Enforced by |
| --- | --- | --- |
| 1 | **No game content anywhere we publish.** No `.esm`, `.esp`, `.bsa`, `.nif`, `.kf`, `.dds`, `.ogg`, `.wav`, `.lip`, `.bik`, `.fos`, executables, or extracted or converted assets (textures, meshes, sounds, movies). This covers the repository, releases, CI logs and artifacts, issues, and every tool result sent to a remote model. No screenshots or frames rendered from game data either: not in the repository, docs, issues, pull requests, progress pages, releases or CI artifacts. Goldens, captures, recordings and reference screenshots are made by each developer from their own copy and stay private, in a folder outside the repository. One exception, for development only: the owner may put pictures that this project's engine draws from their own copy on a private page that only the owner can open, and a local development session may look at them to find faults ([ADR 0062](docs/adr/0062-private-pictures-of-the-real-games.md)). Such a picture is on that page, in that session and in the private folder, and nowhere else: apart from the host of the page and the provider of that session no service or model gets it, and nothing public links to it. Who updates the page first checks that it is still private, and puts nothing there when it is not or when that cannot be found out; from a page that is no longer private these pictures are taken down at once. The exception holds for no capture of the original program and for no file of a game. | `game-data-guard` CI job and pre-commit hook: file types, magic bytes, size limits, every image refused unless its path is on the allow-list of `guard.toml`: the project's own images and those of a named public source with its notice. Lab output canary test (section 14.5). The private page of ADR 0062 is checked by hand by whoever updates it, because no tool sees it. |
| 2 | **No code from the game, its editor or the Gamebryo engine.** That includes decompiled, disassembled or translated code, and leaked source or debug symbols from any platform. | Build agents cannot reach such material. A clone check compares changed files with fingerprints of known translated code. Review. |
| 3 | **No mirrors, and no translated code from nv-rs or projects built on it.** Upstream code is read from clones in a cache outside the repository and is never committed as a mirror. From nv-rs, the owner's fork and fnv-coop, only original code may be ported. Nothing comes from the translation crates (`engine-fallout-*`, `engine-bs`, `engine-gamebryo`, `engine-havok`, `engine-core`, `engine-typed`, `research/engine-map`), and no file that contains a translation marker (`Translated from`, `Typed from`, `Xbox PDB`, `fnv_decomp`). Their built-in extender crates may be ported only if the extender they were translated from has a compatible licence. fnv\_decomp is never ported. | `ports/sources.toml` and the upstream scan of every pull request diff: excluded crates, marker strings, licence headers. The clone check. |
| 4 | **Copy only licensed, compatible code, and record it.** Every copied piece has a ledger entry (source, path, commit, licence, notices) and keeps its notices. Tier B pieces need a reviewer's note that the piece holds nothing derived from the game. | `cargo xtask ledger check` in CI; SPDX headers; cargo-deny for dependencies. |
| 5 | **Unlicensed code is never copied.** Repositories with no licence (for example FO4-Remix) are read-only references at most. | Source allow-list; review. |
| 6 | **Facts, not expression.** Format layouts, record and field meanings, opcode numbers and file names are facts and may be used, with a source tag. Text and data embedded in the game's program are not taken from the program. On-screen text comes from the player's data files at run time. A fact enters from the highest rung of the source ladder that can give it (rule 7). Evidence from observation is values, orderings, state changes and timings; never game text, script source, code or asset bytes. | Spec tags: `[documented]` with source, `[observed]` with method, `[analysed]` with the id of an approved analysis request, or `[hypothesis]`. An untagged claim is not accepted. Reference lists in the tally catalogues (`ref/*.tsv`) come only from public sources: the GECK wiki, documented NVSE and extender interfaces, and the owner's own observation of behaviour. Never names from decompiled code or PDB symbols. Each list is pinned with its source in `sources.toml`. |
| 7 | **Documentation first, observation second, analysis last.** Behaviour research follows the source ladder, in order: (1) public documentation, including the extenders' documented interfaces; (2) the player's own data files, read as data; (3) observation of the running original game from the outside; (4) upstream code the scan marked clear, as a lead only; (5) static analysis. A step down a rung is taken only when the rung above cannot answer the question, and the claim says so. The build side works on rungs 1 to 4 and never uses a decompiler, a disassembler or a debugger on the game. Rung 5 is off by default. It opens for one named question at a time, after a written request shows that rungs 1 to 3 cannot answer it and the owner approves the request in writing. It then happens only in a separate private workspace, with Zword or other decompilers, in sessions that never write to this repository. Its output reaches `specs/` only as plain-language behaviour, after a person reviews it, tagged `[analysed]` with the id of the request. Leaked source and leaked debug symbols are used on no rung. Every request, approved or refused, stays in the register under `specs/analysis-requests/`, so the count is public and can go to zero. | Separate agent profiles, hooks and MCP configs; no profile in this repository has a decompiler. The private workspace is a different repository. The analysis register. The method in `docs/research-method.md`. |
| 8 | **No DRM circumvention.** Players' copies are never modified. The engine never unpacks or bypasses DRM. Observation runs the game as its owner runs it: no debugger is attached to it and its program is never changed on disk. Static analysis, where rule 7 allows it at all, uses the GOG executable of the same version, which carries no DRM. The Steam executable (decision 16) is used only when the approved request says why the GOG executable cannot answer, and never when anything would have to be unpacked or decrypted: if its code section is encrypted, unpacking it is circumvention, and the legal exceptions for interoperability are narrow. | Review. Analysis tooling lives only in the private workspace. Each analysis request names the executable. Legal review before release. |
| 9 | **Mods are never redistributed.** Raul downloads mods from their own sites with the player's account. Behaviour from a mod is reimplemented only with its author's written permission, credited. | Review; one permissions file per reimplemented mod. |
| 10 | **Trademarks describe compatibility only.** No Fallout logos or art. Names and descriptions say the project is unaffiliated. | README and LEGAL template; review. |
| 11 | **Contributors confirm the rules.** Every commit carries a DCO sign-off. People who have worked from decompiled or translated game code, including in nv-rs, or who took part in an analysis request, write specs or Raul code, not engine code for the same systems. Agents start fresh, so they qualify for the build side as long as their profile is clean and their session holds no such material. Whoever finds that they have read something they should not have stops, reports the path only, and hands the task over. | DCO check; CODEOWNERS on engine areas; the clean-room question in the pull request template. |

## Notes on scope

- The DCO sign-off is a contributor statement. It is not an attribution check. Agent trailers such as `Co-authored-by` are allowed and optional (decision 24), and no check reads them.
- The two-sided process is the classic clean-room method. It lowers the copyright risk and does not remove it, especially for specs derived from decompilation. That is why static analysis is the last rung of the ladder, and why every use of it is recorded.
- The source ladder is about where knowledge of behaviour comes from. It does not change what may be copied: rules 2 to 5 decide that.
- NVForever will not accept code from a project whose analysis side used decompilation. Fixes can still go back to nv-rs, fnv-coop, ByroRedux and Kim2091's projects.
- Licences are not the obstacle: GPL-3.0, MIT, Apache-2.0, Zlib, CC0 and MPL-2.0 all fit into a GPL-3.0 project. Keep each source's notices, and keep MPL-2.0 files (cairn) under MPL.

## How behaviour is researched

Rule 7 in short: public documentation first, the player's own data files second, observation
of the running game from the outside third, clear upstream code as a lead fourth. Static
analysis of the game's program is the last resort. It is off by default, needs the owner's
written approval for each single question, happens outside this repository, and every request
is listed in [specs/analysis-requests/](specs/analysis-requests/README.md). The method, what an
observation may record, and its honest limits are in
[docs/research-method.md](docs/research-method.md).

## What the ownership check can and cannot do

The check stops casual piracy and shows clear intent. It cannot stop a determined person. The
engine is GPL-3.0 software, so anyone may remove the check from their own build, and the GPL
forbids adding terms that prohibit that. Official releases, the project's downloads and Raul
always include the check.

## Reporting a problem

If you believe something in this repository breaks one of these rules or infringes your rights,
open an issue, or use GitHub's private vulnerability reporting on this repository if the report
should not be public. The material is removed first and discussed second.
