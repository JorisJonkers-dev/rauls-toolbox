# One simulation for New Vegas and Fallout 3

Status: a proposal of 2026-12-26, Task #550 of epic #203. Three points are
[provisional](#open-points). Every type name here is a proposal unless it is marked `today`.

The engine has to play New Vegas and Fallout 3 completely, from the player's own files of each. This page
says for each system of the simulation what is different in Fallout 3, whether the difference comes right
by itself because it stands in the plugins, and if not, where our code chooses. The facts are in the specs
under [specs/fallout3](../../specs/fallout3/), counted in [their list](../../specs/coverage/fallout3.md);
here they are only named, with the claim behind them. The table of what the engine must know before it reads
a plugin (executable, folders, main files, first day) is made in #539 and stays there. The menus are in
[menus-like-the-original.md](menus-like-the-original.md).

**In short:** most of the difference is data. Five things are not, as far as the public pages show: how much a
hit does, how an answer with Speech is decided, how far a repair goes, what a level gives, and which value five
of the numbers stand for. Those are small choices in the crates that own the rule. Nothing needs a second
simulation.

## The rule

1. **A value from the plugins never gets a second copy in code.** If a record or a setting (`GMST`,
   `GLOB`) holds it, the crate reads it, for both games in the same way. A constant that equals the value
   of one game is a fault, also when a test passes with it.
2. **No rule asks which game is played.** The word `Game` `today` lives in the table of #539 and `nvsim` may
   not link that crate. A crate that has two rules has an enum of its own with one word for each **rule**, not
   for each game: `Persuasion::Chance` and `Persuasion::Needed`, never `Persuasion::Fallout3`. So a test of
   the rule needs no game, and a third combination, as in Tale of Two Wastelands, needs no third branch.
3. **The choice is made once.** `nvsim-game` gets a struct `Rules` with one such value for each domain that
   has a choice, and two constants, `Rules::NEW_VEGAS` and `Rules::FALLOUT3`. The loop of the engine, which
   knows `Played` `today`, picks one and hands it over when a simulation starts, as it does with the first day
   (#549).
4. **The rules are part of the game that is saved.** `nvsim-game` keeps `Rules` in its section of the save,
   and a peer that joins gets them with the snapshot (D37). A save that was made with other rules than the
   installation gives is refused with both named.

```mermaid
classDiagram
  class Played {
    <<today, nvplay-contract>>
    games
    first_day
  }
  class Rules {
    <<nvsim-game>>
    values: ValueNames
    armour: Armour
    persuasion: Persuasion
    repair: RepairLimit
    growth: Growth
  }
  class ValueNames {
    <<nvsim-actors>>
    which name 33, 41, 44, 51, 72 have
    how many values exist
  }
  class Armour {
    <<nvsim-combat>>
    ResistanceOnly
    ThresholdFirst
  }
  class Persuasion {
    <<nvsim-dialogue>>
    Chance
    Needed
  }
  class RepairLimit {
    <<nvsim-items>>
    BySkill
    Full
  }
  class Growth {
    <<nvsim-actors>>
    points for each Intelligence
    halves are carried over
  }
  Played ..> Rules : the engine loop picks one
  Rules *-- ValueNames
  Rules *-- Armour
  Rules *-- Persuasion
  Rules *-- RepairLimit
  Rules *-- Growth
```

**Settings that no file holds.** The program has a value for every setting, and a plugin only changes it. So
"it stands in the plugins" is true for a setting only when a file of the game really holds it. For Fallout 3
nobody has looked yet; the request `fallout3-setting-records` lists the settings that this page rests on. What
the engine does for one that no file holds is [the first open point](#open-points). Until it is decided, a crate says
that it does not know, as `nvsim-actors` does `today` with `NoSetting`.

## Tale of Two Wastelands

It is New Vegas that runs, with the plugins of Fallout 3 converted for it
([its answers](https://thebestoftimes.moddinglinked.com/faq.html), read 2026-12-26). So its `Rules` are those
of New Vegas, and its plugins have the records of New Vegas: benches became recipes, weapons have the numbers
for grips of New Vegas, companions have the wheel. What it does otherwise (a perk at each level in the
plain mode, 60 levels, the first ending in the hard mode) its own plugins and scripts do, and partly plugins
of the script extender. We build none of that into a rule. The column in the tables below says what it means for each
row. "NV" there means: as New Vegas, with nothing to do.

## The crates of today

"Data" means that reading the plugins is enough. "Program" means that the original program decides, so our
code must. `[h]` marks what is a hypothesis in the spec.

| Crate | What Fallout 3 does otherwise | Data or program | Where the choice belongs | What is missing | Tale of Two Wastelands |
| --- | --- | --- | --- | --- | --- |
| `nvsim-actors` | Values 0 to 72 at the same numbers; 33, 41, 44, 51 and 72 have another meaning, 73 to 76 do not exist. Skills and attributes stand at the same bytes of NPC_ ([actor-values](../../specs/fallout3/actor-values.md) C1 to C8). 2 action points for each Agility and not 3 (C13). Agility does not change how fast a weapon is reloaded (C17). | Numbers and factors: data, if the settings are in the files. Meaning of the numbers: program. | `ValueNames`, used where a value gets a name (a message, a script, a log). Storage and arithmetic stay on numbers and need no choice. | `GUNS` and `SURVIVAL` of `values.rs` are names of one game. `cut` gives a Damage Threshold for a game that has none, which does no harm. No formula for health and skills of others yet. | NV. Big Guns works there and nothing uses it. |
| `nvsim-ai` | The kinds of tasks are nearly the same. Tasks to lock doors look at who owns them only in Fallout 3 ([open faults](../../specs/original-faults/engine-bugs-open.md)). | Data, and one fault of the later program | None. We follow the better rule in both, as the owner decides for faults in general. | The layout of PACK differs and exists `today`. | NV |
| `nvsim-almanac` | Another place on Earth. | Program: neither game has a real sky | The table of #539 (`sky_place` `today`). | #549 | Both places in one game; the place belongs to the worldspace. |
| `nvsim-conditions` | 236 functions instead of 250, all with the same number ([script-functions](../../specs/fallout3/script-functions.md) C1, C2). | Data | None. A function that no file of Fallout 3 names does no harm. | Nothing for Fallout 3 alone. | NV |
| `nvsim-coop` | Nothing. | - | The host's `Rules` go with the snapshot. | A peer with the other game is refused when it joins, with both games named. | The same |
| `nvsim-core` | Nothing. It knows no rule of a game (S1). | - | None, and it stays so. | - | NV |
| `nvsim-dialogue` | An answer with Speech is a chance that the program works out from the step of difficulty in the line. In New Vegas the conditions of the line decide ([speech-challenge](../../specs/fallout3/speech-challenge.md) C1 to C7). Each can be tried once, and a failure makes the next harder. | Program, on a field of the plugins | `Persuasion` in this crate. It answers `Talking::challenge` `today`, which is a question without an answer now. The draw comes from the simulation, as in `luck.rs` `today` of `nvsim-items`, so all machines agree; the skill is that of the player who leads (P17). | The formula (request `fallout3-speech-challenge`), and a store of failures for each person. | Its converted lines decide. A line with a step of difficulty still has to be answered. |
| `nvsim-game` | It joins the domains. | - | `Rules` lives here and goes into the save. | The struct, its section, the check when a save is loaded. | Picks the rules of New Vegas. |
| `nvsim-items` | Ammunition weighs nothing and has one kind for each weapon in use; weapons have no parts; things are made by scripts and not by recipes ([weapons-and-repair](../../specs/fallout3/weapons-and-repair.md) C1, C7 to C9, C14). A repair goes only up to the skill (C11). | Data, but for the repair: program | `RepairLimit` in this crate. | Repair and wear are not built. A record without the later fields has to read as "no weight", not as a fault. | NV. A setting of a script extender's plugin can bring the limit back; that is a mod. |
| `nvsim-link` | Nothing. | - | None | - | NV |
| `nvsim-moddata` | Nothing. | - | None | - | NV |
| `nvsim-net` | Nothing. | - | None | - | NV |
| `nvsim-physics` | The shapes come from the models of each game. A thing bounces in Fallout 3 and hardly in New Vegas ([open faults](../../specs/original-faults/engine-bugs-open.md)). | Data, and one fault of the later program | None. The bounce of the shape counts in both. | Loose things are not built. | NV |
| `nvsim-quests` | The same records. The main quest ends the game unless an add-on changes it ([end-of-main-quest](../../specs/fallout3/end-of-main-quest.md) C1 to C3). | Data: scripts and add-ons | None. The function that ends a game is a row of the script table. | Which quest starts a new game: the settings file names it `[h]` (C8). | Its own beginning. The first end only in the hard mode, by its own scripts. |
| `nvsim-save` | Nothing; the format is ours. | - | It carries the section of `Rules`. | - | The same |
| `nvsim-script` | The extender of Fallout 3 has 207 functions, all of them also in that of New Vegas. Four functions give another answer ([script-functions](../../specs/fallout3/script-functions.md) C5, C8, C10 to C13). | The call: data. The answer: program | A row says for which game it holds only where two rows share a name. The three functions for the version of the extender are rows of Fallout 3. | The count of functions that the scripts of Fallout 3 really call (request `fallout3-function-list`). | NV. Scripts were compiled again for it. |
| `nvsim-testkit` | Made-up plugins have the layouts of New Vegas. | - | One function that makes them for Fallout 3, when the first rule reads a record that differs. | That function. | - |
| `nvsim-time` | Another first day. The speed of time and the hour of the start are in the plugins. A cell is reset after a setting, `iHoursToRespawnCell`. | Data, but for the first day | The table of #539 for the day (#549). | `HOURS_TO_RESPAWN` `today` is a copy of a setting and breaks rule 1. `FIRST_YEAR` is one of the day (#549). | The first day of Fallout 3. |
| `nvsim-world` | The same records for places. Fields for sound and maps are fewer. | Data | None | - | NV. Maps of both. |

## The systems that are still to build

| System, and its crate | What Fallout 3 does otherwise | Data or program | Where the choice belongs | What is missing | Tale of Two Wastelands |
| --- | --- | --- | --- | --- | --- |
| Damage and armour, `nvsim-combat` | Resistance only, up to 85 percent; no threshold and no lowest damage `[h]` ([damage-and-condition](../../specs/fallout3/damage-and-condition.md) C1 to C7). The condition takes part in the critical chance (C11). | Program for the steps, data for the numbers | `Armour` in this crate. A person without a threshold gives the right answer under the steps of New Vegas only when the lowest damage is 0, so the word also says that. Whether Agility makes a weapon faster is a second small choice, if no setting holds it. | The steps and the curve of wear (request `fallout3-damage`). | NV: threshold and resistance are both used, and the mod chooses the numbers. |
| V.A.T.S. and difficulty, `nvsim-combat` | The player takes 10 percent of the damage meanwhile; 15 percent more critical chance `[h]` and not 5 (C16, C17). Difficulty changes damage and experience (C18). | Data, if the settings are in the files | None | The names of the settings for difficulty. | NV |
| Wear and repair, `nvsim-items` | See above. | Program | `RepairLimit` | What two worn things make together (request `fallout3-repair-limit`). | NV |
| Making things, `nvsim-items` | No recipes: a bench is a script with a question. | Data | None: a file without recipes offers none | The box with a question for scripts. | Benches are recipes. |
| Levels and perks, `nvsim-actors` at first | A perk at each level; 10 points and 1 for each Intelligence; a book gives 1 point ([levels-and-perks](../../specs/fallout3/levels-and-perks.md) C5, C8, C13). Highest level 20, and 30 with an add-on. | Highest level, experience and `iLevelsPerPerk`: data `[h]`. Points and books: not known | `Growth`, with the numbers that no file holds. | Which of them are settings (request `fallout3-setting-records`). | Its own plugins set the level and the perks. |
| Karma and reputation, `nvsim-actors` | Karma only. Its ranks are four globals of the plugins ([karma-and-reputation](../../specs/fallout3/karma-and-reputation.md) C1 to C4). | Data | None: without a record REPU there is no reputation to show | What a theft or a death costs (request `fallout3-karma-steps`). | Both |
| Crime, `nvsim-ai` with `nvsim-actors` | The same crimes. Some towns forget after days, and the anger is not in a reputation ([crime-and-owners](../../specs/fallout3/crime-and-owners.md) C2, C3). | Not known | An enum only if the measurement finds two rules | Request `fallout3-town-forgets`. | NV |
| Companions, `nvsim-ai` | They can die for good, take orders in a conversation, and give no perk ([companions](../../specs/fallout3/companions.md) C1 to C3, C8). | Data. The wheel is a menu of New Vegas | None. The wheel opens for a person whom the plugins give it. | How the plugins say it (request `fallout3-companions`). | Companions of Fallout 3 have the wheel and perks. |
| Rest, radiation, healing, drugs, `nvsim-actors` | The same steps of radiation; no hard mode; food follows no skill ([rest-radiation-healing](../../specs/fallout3/rest-radiation-healing.md) C1, C4, C8). | Data. The hard mode: program of New Vegas | The hard mode is a switch that needs its records (DEHY, HUNG, SLPD). Where no file has them, it is not offered. | What an hour in bed heals (request `fallout3-rest-and-healing`). | Offered; the mode also decides about perks there. |
| Trade, `nvsim-items` | Settings with the same names; other prices. | Data | None | The formula, for both games. | Its own prices |
| Games of chance and cards | Fallout 3 has none `[h]`. | Data | None: no record, no game | - | NV |

## What the readers of the files still need

The layouts of Fallout 3 in `nvdata-records` have CONT, DOBJ, PACK and REGN `today`, and every other record falls back to
that of New Vegas. File layouts are the work of #539 and not of this page; these are the records where the
fallback says something **wrong**, or leaves out what a rule needs:

| Record | What goes wrong | Claim |
| --- | --- | --- |
| WEAP | The grips 171 to 173 have no name, and neither have the attacks 97 to 133 for mines and throwing. | [weapons-and-repair](../../specs/fallout3/weapons-and-repair.md) C2, C3 |
| NPC_, CLAS, BOOK | The skills are called Guns and Survival. | [actor-values](../../specs/fallout3/actor-values.md) C7, C9 |
| ARMO, ARMA | The field with the resistance is 4 bytes long, not 12. | [damage-and-condition](../../specs/fallout3/damage-and-condition.md) C2 |
| AMMO | There is no second field, so weight and projectile are missing and not 0 by accident. | [weapons-and-repair](../../specs/fallout3/weapons-and-repair.md) C7 |

## The work, in groups

Each group can be built on its own by one worker, in one area. "First" names what has to be known or merged
before; an observation needs the player's own game and is no work for the build side.

| Group | Holds | Area | First |
| --- | --- | --- | --- |
| G1. The rules of a game | `Rules` in `nvsim-game` with its section, the check at a load and at a join, the choice in the loop of the engine. `ValueNames` in `nvsim-actors` as its first member. | nvsim, then one small change in engine-app | #539 |
| G2. Settings from the plugins | One reader of GMST for every domain of `nvsim`, and no constant that copies a setting: `iHoursToRespawnCell` first, then the highest level and experience. | nvsim | [Open point 1](#open-points) for settings that no file holds |
| G3. Layouts of Fallout 3 | WEAP, NPC_, CLAS, BOOK, ARMO, ARMA, AMMO, each with a made-up record of both games in its test. | nvdata | #539 |
| G4. Persuading | `Persuasion`, the store of failures, the drawing of the chance, the number for the menu. | nvsim | G1, request `fallout3-speech-challenge` |
| G5. Levels and perks | Experience, the points, books, `Growth`, the entry points 0 to 36, which both games share. | nvsim | G1, G2 |
| G6. Damage and armour | `nvsim-combat` with the steps of both games. New Vegas alone can start now; its spec is there. | nvsim | G1 for the second rule, request `fallout3-damage` |
| G7. Wear, repair and benches | Condition, `RepairLimit`, the box with a question. | nvsim | G1, request `fallout3-repair-limit` |
| G8. Radiation, rest and healing | The steps from RADS, beds, waiting, drugs, and the hard mode as something that needs its records. | nvsim | G2 |
| G9. Karma, crime and companions | Karma with its globals, the anger of a town, orders to a companion. | nvsim | requests `fallout3-karma-steps`, `fallout3-town-forgets`, `fallout3-companions` |
| G10. Functions of both games | The rows that differ, the names of the extender of Fallout 3, and the count of what is called. | nvsim, nvdata | request `fallout3-function-list` |
| G11. Beginning and end | The first quest from the settings file, the function that ends a game, going on after it with the add-on. | nvsim, engine-app | G10, request `fallout3-end-and-add-ons` |
| G12. The files of Fallout 3, read as numbers | The three requests of rung 2: `fallout3-setting-records`, `fallout3-record-fields`, `fallout3-function-list`. They need the files and no running game. | specs | the owner, or a machine that has the files |

G12 comes first in effect: it turns "data `[h]`" in the tables above into yes or no, and with that decides how
large `Growth` is. G1, G2, G3 and the New Vegas half of G6 can start without it.

```mermaid
flowchart LR
  T[#539 which game] --> G1[G1 rules] --> G4[G4 persuading]
  T --> G3[G3 layouts]
  G1 --> G5[G5 levels]
  G1 --> G6[G6 damage]
  G1 --> G7[G7 repair]
  G2[G2 settings] --> G5
  G2 --> G8[G8 rest]
  G12[G12 files as numbers] -.-> G2
  G12 -.-> G10[G10 functions] --> G11[G11 beginning and end]
  M[Measurements in the game] -.-> G4
  M -.-> G6
  M -.-> G7
  M -.-> G9[G9 karma, crime, companions]
```

## Open points

For the owner. The first choice of each row is recommended and holds until he says otherwise.

| # | Question | Provisional | The other good answer |
| --- | --- | --- | --- |
| 1 | What the engine takes for a setting that no plugin holds | One small table of data for each game, with the value from an observation and its request beside it. A plugin always wins over it. It is no second copy: it holds only what no file holds, and the observation that gives the value also says so. | Say that it is not known, and leave that rule out, until the value is known. That is the way of `today`; it is stricter, and stops a whole rule for one number. |
| 2 | Whether a player can choose the rule of the other game, for example the repair of New Vegas in Fallout 3 | Not in the settings. A game plays by its own rules, and a mod can change a rule through a hook (D9). | A page of settings with the five choices. `Rules` would allow it at once, but each combination needs tests, and a save would depend on it. |
| 3 | What happens to an answer with Speech in a session with several players | The skill of the player who leads the conversation counts (P9, P17), and one failure counts for all. | The best skill of those who are there, which makes a group stronger than the original intends. |

## Pages to save

The list with addresses is in [the coverage page](../../specs/coverage/fallout3.md#pages-the-owner-is-asked-to-save).
The copy of the editor's wiki of Fallout 3 would answer most: its formulas for damage, repair, critical hits
and persuading, and its lists of settings and functions.
