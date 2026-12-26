# 0057: Progress is shown by track, capability and feature, in four stages, one picture per question

- Status: Accepted. Point 12 is superseded by [0061](0061-progress-pictures-are-cards-in-rauls-colours.md). Partly supersedes [0016](0016-progress-with-tally-rendered-to-pages.md): the bars per kind of work and per source in its Decision. The rest of 0016 stands, including its history storage.
- Date: 2026-12-15
- Plan: decision 4 (its bars per source project move to a later page); section 15. This record does not change the plan; Task #89 does.
- Related: [0016](0016-progress-with-tally-rendered-to-pages.md), [0033](0033-tally-ids-from-the-family-testkit.md), [0056](0056-one-interface-raul.md)

## Context

Progress is counted by tally from the feature catalogues in `catalogue/` ([feature catalogues](../features/feature-catalogues.md)). Its state today:

- tally draws one combined SVG per catalogue, with six stacked segments: covered, passing, tagged, implemented, works another way, and missing.
- Declared statuses are missing, partial, implemented, n/a and deferred ([FORMAT](../../crates/tally/docs/FORMAT.md)).
- tally has no notion of a track or a capability. The first segment of an id is an area, used as a table row.
- There is no history series and no index page.
- The README shows no progress.

The readers of the site are players and mod authors. They ask what Raul can do for them, not which crate or tool holds a feature. The words used here follow [GLOSSARY.md](../../GLOSSARY.md). "Area" keeps its meaning there: a set of paths with one owner, listed in `areas.toml`. A reader never sees an area, so tally's first id segment gets its own reader word, Capability.

## Decision

1. **Reader levels.** Track, then Capability, then Feature set, then Feature. A reader never sees a file, crate or function name.
2. **Three tracks:** Raul, Engine and Foundations. Project tooling (tally, nvdev and xtask) is linked from the foot of the site only and is not a track.
3. **Catalogue names.** A catalogue names its track and its reader name in its `tally.toml`. `catalogue/tracks.toml` lists the tracks, their titles and their order, and belongs to the `tally` area. `catalogue/nvengine/` gets its own area, `nvengine`, in `areas.toml`. A separate small pull request makes that change; this record does not edit `areas.toml`.
4. **Raul capabilities are player jobs:** Find the game, Set up, Manage mods, Sort load order, Keep your game and mods safe, Build LOD, Install TTW, Play, Diagnose, Benchmark and Update Raul. The features of loot, lodwright, ttwright, nvmod and nvdiag appear under these jobs. Tool names are not a reader level.
5. **Engine capabilities** are the sixteen of the engine feature map (Task #68), Co-op included, in this order with these ids: rendering, world_streaming, distant_lod, physics, animation, actors_ai, gameplay, ui_menus, audio_video, scripting, saves, input, modding, platform, tools, coop.
6. **Foundations** is `nvdata`, split by kind of data: Plugins and records, Archives, Meshes, Textures, Collision data, Animations, Saves, Scripts and Data loading.
7. **Feature titles** start with a verb and say what a player can do. An id is a short, stable noun. `tally check` refuses a title that is only the id, or that names a file, crate or function. The verb-first form is a writing rule, checked in review, not by the tool.
8. **Four reader stages**, from tally's computed states:

   | Reader stage | tally state |
   | --- | --- |
   | Not built | missing. Works another way is counted here, with a footnote count. |
   | Built | implemented |
   | Tested | tagged, or passing on some systems |
   | Proven on Linux, Windows and macOS | covered |

   Deferred features show in Not built and are marked "later" in the feature table. Features that can only be tested with the game present (tally's `gated` state) show in the highest stage they reached, Built or Tested. A bar carries a small footnote "n need the game to prove". A result recorded by the lab may lift them to Proven later. Until such a result exists, they are never Proven.

9. **The total** is every feature known when the picture is drawn, without those not needed and those retired. Deferred and needs-the-game features stay in the total. n/a and retired features leave the total. Pictures show "n of m".
10. **One picture answers one question.** A picture has at most two dimensions and no ids inside it.
    - README: one bar per track.
    - Track page: one bar per capability.
    - Capability page: one bar per feature set, then a table of the features, those not built first.
11. **History** is the JSON series kept with the site deployment and appended on each deploy, as 0016 says. It stores counts per stage, never percentages. The trend picture divides every past point by the total of the day it is drawn. It is a picture of its own and appears on the site only.
12. **Look.** Pictures are neutral and come in a light and a dark variant.
13. **Source projects.** Bars per source project move to a later page of their own.

## Consequences

- tally's six-segment combined picture is replaced by the four stages and the pictures of point 10.
- Features that are deferred now count in the total, in Not built. Today tally leaves them out of the count, so the numbers on the site will change.
- Features that need the game stay in the total and are never Proven until a lab result lifts them.
- Titles of features that name only an id, a file, a crate or a function are refused by `tally check`.
- Pictures are still drawn in CI and not committed. 0016 keeps that rule, and no pull request edits a progress picture.

## Alternatives considered

- **Tool names as the reader level.** Rejected: the readers are players, who look for jobs. Features show under the jobs instead.
- **Keep the six-segment combined picture.** Replaced by four stages that a reader can name.
- **Percentages in history.** Rejected. History keeps counts per stage; the trend picture computes the share of the day it is drawn.
- **Trend picture in the README.** Rejected. The trend is on the site only.
- **More than two dimensions in one picture, or ids inside a picture.** Rejected. One question, two dimensions at most, no ids.

## Open

These points are not decided here. None is chosen in this record.

1. **Catalogue areas to Capabilities.** Point 4 says the features of loot, lodwright, ttwright, nvmod and nvdiag show under Raul's jobs. How a tool catalogue's own areas (its first id segment) map to those jobs is not decided.
2. **Reader names and titles per catalogue.** The reader name each catalogue gives in its `tally.toml` is not decided.
3. **Order.** The order of capabilities on a track page, of feature sets on a capability page, and of features in a table is not decided. The order of tracks is set by `catalogue/tracks.toml`, which does not exist yet.
4. **Existing titles.** Whether existing feature titles in the catalogues pass the rule of point 7 is not checked here.
5. **Footnote for works another way.** Its wording and place in a picture are not decided.
6. **Look and pages.** The palette, the page layout and the page addresses are not decided.
