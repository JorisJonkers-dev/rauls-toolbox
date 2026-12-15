# 0057: Progress is shown by track, capability and feature, in four stages, one picture per question

- Status: Accepted. Partly supersedes [0016](0016-progress-with-tally-rendered-to-pages.md): the bars in its Decision and the history form in its Consequences. The rest of 0016 stands.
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
3. **Catalogue names.** A catalogue names its track and its reader name in its `tally.toml`. `catalogue/tracks.toml` lists the tracks, their titles and their order.
4. **Raul capabilities are player jobs:** Find the game, Set up, Manage mods, Sort load order, Keep the game folder safe, Build LOD, Install TTW, Play, Diagnose, Benchmark and Update Raul. The features of loot, lodwright, ttwright, nvmod and nvdiag appear under these jobs. Tool names are not a reader level.
5. **Engine capabilities** are the sixteen of the engine feature map, Co-op included.
6. **Foundations** is `nvdata`, split by kind of data: Plugins and records, Archives, Meshes, Textures, Collision data, Animations, Saves, Scripts and Data loading.
7. **Feature titles** start with a verb and say what a player can do. An id is a short, stable noun. `tally check` refuses a title that is only the id, or that names a file, crate or function.
8. **Four reader stages**, from tally's computed states:

   | Reader stage | tally state |
   | --- | --- |
   | Not built | missing. Works another way is counted here, with a footnote count. |
   | Built | implemented |
   | Tested | tagged, or passing on some systems |
   | Proven on Linux, Windows and macOS | covered |

9. **The total** is every feature known when the picture is drawn, without those not needed and those retired. Deferred and needs-the-game features stay in the total as not proven. n/a and retired features leave the total. Pictures show "n of m".
10. **One picture answers one question.** A picture has at most two dimensions and no ids inside it.
    - README: one bar per track.
    - Track page: one bar per capability.
    - Capability page: one bar per feature set, then a table of the features, those not built first.
11. **History** stores counts per stage, never percentages. The trend picture divides every past point by the total of the day it is drawn. It is a picture of its own and appears on the site only.
12. **Look.** Pictures are neutral and come in a light and a dark variant.
13. **Source projects.** Bars per source project move to a later page of their own.

## Consequences

- tally's six-segment combined picture is replaced by the four stages and the pictures of point 10.
- Features that are deferred now count in the total as not proven. Today tally leaves them out of the count, so the numbers on the site will change.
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

1. **Tracks file and areas.** `catalogue/tracks.toml` and `catalogue/nvengine/` belong to no area in `areas.toml` yet. Not solved here.
2. **Catalogue areas to Capabilities.** Point 4 says the features of loot, lodwright, ttwright, nvmod and nvdiag show under Raul's jobs. How a tool catalogue's own areas (its first id segment) map to those jobs is not decided.
3. **Stage of deferred features.** They stay in the total as not proven. Which of Not built, Built or Tested they show in is not decided.
4. **Needs-the-game features.** Whether this is the same set as tally's `gated` state is not confirmed. If it is, the stage of an implemented gated feature follows the mapping in point 8 (Built, or Tested when tagged), and Proven is never reached. The owner has not confirmed that.
5. **Names of the sixteen engine capabilities.** This record does not list them. They come from the engine feature map. Their titles and order are not decided here.
6. **Reader names and titles per catalogue.** The reader name each catalogue gives in its `tally.toml` is not decided.
7. **Order.** The order of capabilities on a track page, of feature sets on a capability page, and of features in a table is not decided. The order of tracks is set by `catalogue/tracks.toml`, which does not exist yet.
8. **Enforcement of the verb rule.** Point 7 requires a verb. `tally check` is described as refusing only ids and file, crate or function names. Whether it also checks the verb is not decided.
9. **Existing titles.** Whether existing feature titles in the catalogues pass the rule of point 7 is not checked here.
10. **History storage.** Where the history is kept and in what file form is not decided. 0016 named a JSON series kept with the Pages deployment; this record changes what it stores, not where.
11. **Footnote for works another way.** Its wording and place in a picture are not decided.
12. **Look and pages.** The palette, the page layout and the page addresses are not decided.
