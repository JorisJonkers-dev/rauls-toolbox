# One simulation for New Vegas and Fallout 3

Status: a proposal of 2026-12-26, Task #550 of epic #203. Three points are
[provisional](#open-points). Every type name here is a proposal unless it is marked `today`. The rules that
come from settings are built (#570): `GameRules` with `ValueRules` and `TimeRules`, and the table for each game.

The engine has to play New Vegas and Fallout 3 completely, from the player's own files of each. This page
says for each system of the simulation what is different in Fallout 3, whether the difference comes right
by itself because it stands in the plugins, and if not, where our code chooses. The facts are in the specs
under [specs/fallout3](../../specs/fallout3/), counted in [their list](../../specs/coverage/fallout3.md);
here they are only named, with the claim behind them. The table of what the engine must know before it reads
a plugin (executable, folders, main files, first day) is made in #539 and stays there. The menus are in
[menus-like-the-original.md](menus-like-the-original.md).

**In short:** most of the difference is data. Five things need a choice in our code, because no field of a plugin
says which way to go: which value five of the numbers stand for, how wear lowers damage and protection,
whether Agility makes a weapon faster to reload, how far a repair goes, and what a level gives. They are small,
and each sits in the crate that owns the rule. Two more may join them when a measurement asks for it: how a companion takes orders, and the chance of an answer with Speech. More rules
than these live in the program, but a field or a record says when they work, so they need no choice:
[the list](#what-the-program-decides) names all of them. Nothing needs a second simulation.

## The rule

1. **A value from the plugins never gets a second copy in code.** If a record or a setting (`GMST`,
   `GLOB`) holds it, the crate reads it, for both games in the same way. A constant that equals the value
   of one game is a fault, also when a test passes with it. The only exception is a setting that no file of
   the game holds: its value has one place, with the observation it comes from ([open point 1](#open-points)).
2. **First look for a field that decides.** What New Vegas added is mostly a record, a field or a setting
   that Fallout 3 lacks. So the step that needs it does nothing without it, in one code for both games: no
   recipe, no list of recipes; no setting for the lowest damage, no lowest damage.
3. **No rule asks which game is played.** The word `Game` `today` lives in the table of #539 and `nvsim` may
   not link that crate. Only where no field decides, the crate that owns the rule has an enum with one word for
   each **rule**, not for each game: `RepairLimit::BySkill` and `RepairLimit::Full`, never
   `RepairLimit::Fallout3`. So a test of the rule needs no game.
4. **The rules are made once.** `GameRules` `today` is one value in `nvsim-game`, with a member for each domain
   that has such rules. It is made when a simulation starts, from two things: the settings of the plugins, which
   `nvsim-game` reads for all domains, and a `GameTable` for what no plugin holds. The loop of the engine, which
   knows `Played`, fills that table from `crates/nvplay-contract/src/game.rs`, as it does with the first day. A
   domain gets its member handed in and reads no setting itself. The choices of rule 3 join as members of the
   same value when their systems are built, and the row of a game names their words. The name is not `Rules`,
   because `nvsim-net` has that `today` for the rules of a session.
5. **The rules are not saved and not sent.** They follow from what is played and from the version of the engine,
   so a copy in a save would be a second copy of the same fact. It would also do harm: it would keep a rule
   that a measurement has corrected since, it would refuse a good save as soon as a choice leaves the struct,
   and it could not tell Tale of Two Wastelands from New Vegas, which have the same rules. So a game that is
   loaded gets the rules of the installation, like every other correction of the engine.
   **Which game** a save or a peer belongs to is another question, and `games` of the launch plan (#539)
   answers it. The head of a save has the plugins in their order `today`, and the main files among them say
   which row of `PLAYED` it is: with `TaleOfTwoWastelands.esm` it is both, whatever else is there; without it
   `FalloutNV.esm` or `Fallout3.esm` decides. A save of another row is refused with both named (#549). A peer
   that joins has to show the same plugins in the same order, and so the same row, and both sides run the same
   version (P13), so the rules are the same without a word about them. They compare one digest of
   what is played `today`: the game, and the plugins in their order with the digest of each file
   ([co-op.md](co-op.md#what-is-compared-before-anybody-plays)). A change of a value in the table of a game
   therefore raises the version of the co-op protocol.
   A mod changes a rule in one way: its plugin has the setting. Then every machine of the session has it, and a
   save that goes on without the mod has the rule of the plugins that are left. A choice of rule 3 is in no
   plugin, so a mod changes that one through a hook (D9).

```mermaid
classDiagram
  class Played {
    <<today, nvplay-contract>>
    games
    first_day
  }
  class OwnValues {
    <<today, nvplay-contract>>
    settings: the number of each, or none
    values: how many, and their own names
  }
  class GameTable {
    <<today, nvsim-game>>
    first_day
    value_names
    settings
  }
  class GameRules {
    <<today, nvsim-game>>
    values: ValueRules
    time: TimeRules
  }
  class ValueRules {
    <<today, nvsim-actors>>
    names: ValueNames
    base and factor of four values
  }
  class TimeRules {
    <<today, nvsim-time>>
    hours_to_respawn
  }
  class Wear {
    <<nvsim-combat>>
    BySettings
    FixedCurve
  }
  class ReloadSpeed {
    <<nvsim-combat>>
    Plain
    ByAgility
  }
  class RepairLimit {
    <<nvsim-items>>
    BySkill
    Full
  }
  class Growth {
    <<nvsim-actors>>
    points for each Intelligence
    points of a book
  }
  Played --> OwnValues : of the game that runs
  OwnValues ..> GameTable : the engine loop copies it
  GameTable ..> GameRules : what no plugin holds
  GameRules *-- ValueRules
  GameRules *-- TimeRules
  GameRules *-- Wear : later
  GameRules *-- ReloadSpeed : later
  GameRules *-- RepairLimit : later
  GameRules *-- Growth : later
```

A choice leaves `GameRules` when the request on settings finds that a file holds it: `ReloadSpeed` and the
numbers of `Growth` are the likely ones.

### What the program decides

Everything on this page whose rule is in the program of the original, and what our code does about it. What is
not here is data. `[h]` marks what is a hypothesis in the spec.

| What | When it works | A choice in `GameRules` |
| --- | --- | --- |
| The meaning of the values 33, 41, 44, 51 and 72 | Always | `ValueNames` |
| The lines by which wear lowers damage and protection `[h]` | Always | `Wear` |
| Agility and reloading | Always | `ReloadSpeed` |
| How far a repair goes | Always | `RepairLimit` |
| Skill points of a level and of a book, unless they are settings `[h]` | Always | `Growth` |
| How a companion takes orders: by the wheel or in a conversation | Not known: for every companion, or only for one with lines for the wheel `[h]` | `Orders`, if no line or record decides |
| The chance of an answer with Speech `[h]` | When the line has the mark for it | None, unless a line of New Vegas has the mark too: then `SpeechChance` |
| The factors of V.A.T.S. and of difficulty | Always, with numbers from settings of the same name; five numbers of difficulty have no known name | None. A number that no file holds goes where [open point 1](#open-points) says |
| Damage Threshold and the lowest damage | When a record or a setting has a number for it | None |
| The hard mode | When the plugins have records of the types DEHY, HUNG and SLPD | None |
| The key that changes the kind of ammunition | When the weapon names a list of kinds; in Fallout 3 no weapon does `[h]`, and the original has no key | None |
| Four script functions with another answer | When a script asks | None |
| The first day | Always | None: the row of `PLAYED` in #539, or the plugins (see `nvsim-time` below) |

**Settings that no file holds.** The program has a value for every setting, and a plugin only changes it. So
"it stands in the plugins" is true for a setting only when a file of the game really holds it. For Fallout 3
nobody has looked yet; the request `fallout3-setting-records` lists the settings that this page rests on. What
the engine does for one that no file holds is [the first open point](#open-points): `today` it takes the number
from the table of the game in `crates/nvplay-contract/src/game.rs`, where each has its page or its request. Where no
page gives a number the table has none, and the crate says that it does not know, as `nvsim-actors` does with
`NoSetting`. A setting that a game does not have at all, such as the lowest damage in Fallout 3, is another case:
there the step falls away. So the table names for each game every setting that a rule uses, also one without a
number, and a test compares it with what the simulation asks for. None of those of `today` is missing in one game.

## Tale of Two Wastelands

It is New Vegas that runs, with the plugins of Fallout 3 converted for it
([its answers](https://thebestoftimes.moddinglinked.com/faq.html), read 2026-12-26). So its `GameRules` are those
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
| `nvsim-actors` | Values 0 to 72 at the same numbers; 33, 41, 44, 51 and 72 have another meaning, 73 to 76 do not exist. Skills and attributes stand at the same bytes of NPC_ ([actor-values](../../specs/fallout3/actor-values.md) C1 to C8). 2 action points for each Agility and not 3 (C13). Agility does not change how fast a weapon is reloaded (C17). | Numbers and factors: data, if the settings are in the files. Meaning of the numbers: program. | `ValueNames` `today`, used where a value gets a name for a player. It also says how many there are, so a value that the game does not have cannot be changed. Storage and arithmetic stay on numbers and need no choice. | `cut` gives a Damage Threshold for a game that has none, which does no harm. No formula for health and skills of others yet. | NV. The code for Big Guns is still there and nothing uses it (C4), so a weapon that names skill 33 follows value 33 in every game `[h]`. |
| `nvsim-ai` | The kinds of tasks are nearly the same. Tasks to lock doors look at who owns them only in Fallout 3 ([open faults](../../specs/original-faults/engine-bugs-open.md)). | Data, and one fault of the later program | None. The engine follows the rule that works, in both games. | The layout of PACK differs and exists `today`. | NV |
| `nvsim-almanac` | Another place on Earth. | Program: neither game has a real sky | The table of #539 (`sky_place` `today`). | #549 | Both places in one game; the place belongs to the worldspace. |
| `nvsim-conditions` | 236 functions instead of 250, all with the same number ([script-functions](../../specs/fallout3/script-functions.md) C1, C2). | Data | None. A function that no file of Fallout 3 names does no harm. | Nothing for Fallout 3 alone. | NV |
| `nvsim-coop` | Nothing. | - | None. The plugins that both compare tell the games apart. | Nothing. It compares what is played, and a refusal names both games `today`. | The same |
| `nvsim-core` | Nothing. It knows no rule of a game (S1). | - | None, and it stays so. | - | NV |
| `nvsim-dialogue` | An answer with Speech is a chance, which the program works out from the skill, Charisma and the step of difficulty in the line `[h]`. One page speaks against a chance and for a plain limit ([open contradictions](../../specs/coverage/fallout3.md#open-contradictions)), so the draw waits for the measurement. In New Vegas the conditions of the line decide ([speech-challenge](../../specs/fallout3/speech-challenge.md) C1 to C7). Each can be tried once, and a failure makes the next harder. | Data says which line is one; the formula is in the program | None: the mark and the step of the line decide. A line with the mark is answered by the chance, one without it by its conditions alone, in every game. The answer to `Talking::challenge` `today`, which nobody gives yet. [How the draw is made](#the-draw-of-an-answer-with-speech) is below. The skill is that of the player who leads (P17). | The formula (request `fallout3-speech-challenge`), and a store of failures for each person. That no line of New Vegas has the mark is `[h]` (C4, request `fallout3-record-fields`); if one has it, this too becomes a choice in `GameRules`. | Works line by line: its converted lines have conditions, and one that kept its mark still gets its chance. |
| `nvsim-game` | It joins the domains. | - | `GameRules` lives here `today`. It is made at the start and is not in the save. | The choices of rule 3, each with its system. | Gets the table of New Vegas, and its own plugins win over it. |
| `nvsim-items` | Ammunition weighs nothing, and no key changes its kind; weapons have no parts; things are made by scripts and not by recipes ([weapons-and-repair](../../specs/fallout3/weapons-and-repair.md) C1, C7 to C9, C14). A repair goes only up to the skill (C11). | Data, but for the repair: program | `RepairLimit` in this crate. The change of ammunition works for a weapon that names a list. No weapon of Fallout 3 does `[h]` (C17), so nothing shows there that the original has no key for it (C9). A mod for Fallout 3 with such a weapon gets the key, which the original does not have, and we take that on purpose. | Repair and wear are not built. A record without the later fields has to read as "no weight", not as a fault. | NV. A weapon with a list can change its kind there. A setting of a script extender's plugin can bring the limit of repair back; that is a mod. |
| `nvsim-link` | Nothing. | - | None | - | NV |
| `nvsim-moddata` | Nothing. | - | None | - | NV |
| `nvsim-net` | Nothing. | - | None | - | NV |
| `nvsim-physics` | The shapes come from the models of each game. A thing bounces in Fallout 3 and hardly in New Vegas ([open faults](../../specs/original-faults/engine-bugs-open.md)). | Data, and one fault of the later program | None. The bounce of the shape counts in both. | Loose things are not built. | NV |
| `nvsim-quests` | The same records. The main quest ends the game unless an add-on changes it ([end-of-main-quest](../../specs/fallout3/end-of-main-quest.md) C1 to C3). | Data: scripts and add-ons | None. The function that ends a game is a row of the script table. Quests and the world are shared (D38), so an end, or the two weeks after it, comes for all players at once. | Which quest starts a new game: the settings file names it `[h]` (C8). | Its own beginning. The first end only in the hard mode, by its own scripts. |
| `nvsim-save` | Nothing; the format is ours. | - | None. Its head has the plugins `today`, and they say which game it is. | The check with both games named (#549). | The same; its own main file tells it from New Vegas. |
| `nvsim-script` | The extender of Fallout 3 has 207 functions, all of them also in that of New Vegas; two plugins of it add 297, which New Vegas has too. Four functions give another answer ([script-functions](../../specs/fallout3/script-functions.md) C5, C7, C8, C10 to C13). | The call: data. The answer: program | None. The four answer rightly by themselves: a menu, a marker or a kind of weapon that does not exist is never the answer, and a name of a count that only one game has can be known in both. Only the three functions for the version of the extender are rows of their own. | Bodies for the functions that the scripts of Fallout 3 call: 291, of which New Vegas calls 255 too and by the same numbers (`fallout3-function-list`, counted). Rows for the 297, which only mods use. | NV. Scripts were compiled again for it. |
| `nvsim-testkit` | Made-up plugins have the layouts of New Vegas. | - | One function that makes them for Fallout 3, when the first rule reads a record that differs. | That function. | - |
| `nvsim-time` | Another first day. The speed of time and the hour of the start are in the plugins. The player leaves the shelter in 2277 ([end-of-main-quest](../../specs/fallout3/end-of-main-quest.md) C9), but the game begins with scenes of up to nineteen years before, and what the calendar shows there is not known; scripts set the year to 2268 and 2274 too (C11, counted), so it hardly says 2277 in all of them `[h]`. A cell is reset after a setting, `iHoursToRespawnCell`. | Data, but perhaps for the first day | The table of #539 for the day (#549), until the request says whether `GameYear`, `GameMonth` and `GameDay` of the main file hold it. If they do, the plugin wins and the table is only for a game without them (rule 1). | Scripts set the three variables between the scenes (`fallout3-function-list`, counted), so the clock has to follow when one does. What the calendar shows in each scene is asked by `fallout3-end-and-add-ons`. | The first day of Fallout 3. |
| `nvsim-world` | The same records for places. Fields for sound and maps are fewer. | Data | None | - | NV. Maps of both. |

### The draw of an answer with Speech

The number is drawn from what the simulation already has: its seed, the person, the line and the tick of the
answer. A choice in a conversation is a command and needs a tick, also while the world rests, so ticks go on
while the player reads.

- The same save, answered at the same tick, gives the same answer, every time. A replay and every peer get it too.
- The same save, answered at another tick, can give another answer. A player who loads the game again and
  chooses by hand will nearly always hit another tick.
- **The original differs** in the first point: one page says that loading again can change the answer (C6), and
  names no moment for which it would stay. We give that up on purpose, because two machines and a replay must
  agree. So a test of ours never asks that loading changes an answer; it asks for the share over many ticks.

## The systems that are still to build

| System, and its crate | What Fallout 3 does otherwise | Data or program | Where the choice belongs | What is missing | Tale of Two Wastelands |
| --- | --- | --- | --- | --- | --- |
| Damage and armour, `nvsim-combat` | Resistance only, up to 85 percent; no threshold and no lowest damage `[h]` ([damage-and-condition](../../specs/fallout3/damage-and-condition.md) C1 to C7). The condition takes part in the critical chance `[h]` (C11), and wear follows other lines `[h]` (C5). Agility does not change reloading ([actor-values](../../specs/fallout3/actor-values.md) C17). | Data: no threshold is a threshold of 0, and a setting that does not exist takes its step with it. Program: the lines of wear and the reloading | `Wear` and `ReloadSpeed` in this crate. | The order of the steps and the lines of wear (request `fallout3-damage`). | NV: threshold and resistance are both used, and the mod chooses the numbers. |
| V.A.T.S. and difficulty, `nvsim-combat` | The player takes 10 percent of the damage meanwhile; 15 percent more critical chance `[h]` and not 5 ([damage-and-condition](../../specs/fallout3/damage-and-condition.md) C16, C17). Difficulty changes damage and experience (C18). | The rule: program, the same in both. The numbers: data, if the settings are in the files; for difficulty only one setting is known by name | None. A number that no file holds goes where [open point 1](#open-points) says. | The names of the settings for difficulty (request `fallout3-setting-records`). | NV |
| Wear and repair, `nvsim-items` | See above. | Program | `RepairLimit` | What two worn things make together (request `fallout3-repair-limit`). | NV |
| Making things, `nvsim-items` | No recipes: a bench is a script with a question. | Data | None: a file without recipes offers none | The box with a question for scripts. | Benches are recipes. |
| Levels and perks, `nvsim-actors` at first | A perk at each level; 10 points and 1 for each Intelligence; a book gives 1 point ([levels-and-perks](../../specs/fallout3/levels-and-perks.md) C5, C8, C13). Highest level 20, and 30 with an add-on. | Highest level, experience and `iLevelsPerPerk`: data `[h]`. Points and books: not known | `Growth`, with the numbers that no file holds. | Which of them are settings (request `fallout3-setting-records`). | Its own plugins set the level and the perks. |
| Karma and reputation, `nvsim-actors` | Karma only. Its ranks are four globals of the plugins ([karma-and-reputation](../../specs/fallout3/karma-and-reputation.md) C1 to C4). | Data | None: without a record REPU there is no reputation to show | What a theft or a death costs (request `fallout3-karma-steps`). | Both |
| Crime, `nvsim-ai` with `nvsim-actors` | The same crimes. Some towns forget after days, and the anger is not in a reputation ([crime-and-owners](../../specs/fallout3/crime-and-owners.md) C2, C3). | Not known | An enum only if the measurement finds two rules | Request `fallout3-town-forgets`. | NV |
| Companions, `nvsim-ai` | They can die for good unless their record has the mark for one who cannot, take orders in a conversation, and give no perk ([companions](../../specs/fallout3/companions.md) C1 to C3, C8). | Data, but for the wheel: a menu of the program of New Vegas | Not known. The page on converting mods says that the wheel needs lines in the quest of a companion, and that a further function keeps it away from some. If the lines decide, no choice; if the program opens it for every companion, `Orders` becomes one with the words `Wheel` and `Talk`. | What opens the wheel, and how many can come along (request `fallout3-companions`). | Companions of Fallout 3 have the wheel and perks. |
| Rest, radiation, healing, drugs, `nvsim-actors` | The same steps of radiation; no hard mode; food follows no skill ([rest-radiation-healing](../../specs/fallout3/rest-radiation-healing.md) C1, C4, C8). | Data. The hard mode: program of New Vegas | None. The hard mode is offered when the plugins have records of the types DEHY, HUNG and SLPD, which hold the steps of thirst, hunger and lack of sleep. They are record types, not only the values 73 to 75, and the format of Fallout 3 has none of the three, so no file made for it has one. | What an hour in bed heals (request `fallout3-rest-and-healing`). | Offered; the mode also decides about perks there. |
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
| G1. The rules of a game | `GameRules` in `nvsim-game`, and the choice in the loop of the engine. A save of the other game is refused by #549. `ValueNames` in `nvsim-actors` as its first member. Built `today` (#570), and each choice joins with its system. | nvsim, then one small change in engine-app | #539 |
| G2. Settings from the plugins | One reader of GMST for every domain of `nvsim`, and no constant that copies a setting: `iHoursToRespawnCell` first, then the highest level and experience. Built `today` (#570) for the hours and the worked-out values; levels and experience come with G5. | nvsim | [Open point 1](#open-points) for settings that no file holds |
| G3. Layouts of Fallout 3 | WEAP, NPC_, CLAS, BOOK, ARMO, ARMA, AMMO, each with a made-up record of both games in its test. | nvdata | #539 |
| G4. Persuading | The answer for a marked line, the store of failures, the draw with the tick, the number for the menu. | nvsim | request `fallout3-speech-challenge` |
| G5. Levels and perks | Experience, the points, books, `Growth`, the entry points 0 to 36, which both games share. | nvsim | G1, G2 |
| G6. Damage and armour | `nvsim-combat` with one order of steps for both games, `Wear` and `ReloadSpeed`. New Vegas alone can start now; its spec is there. | nvsim | G1 for the choices, request `fallout3-damage` |
| G7. Wear, repair and benches | Condition, `RepairLimit`, the box with a question. | nvsim | G1, request `fallout3-repair-limit` |
| G8. Radiation, rest and healing | The steps from RADS, beds, waiting, drugs, and the hard mode as something that needs its records. | nvsim | G2 |
| G9. Karma, crime and companions | Karma with its globals, the anger of a town, orders to a companion. | nvsim | requests `fallout3-karma-steps`, `fallout3-town-forgets`, `fallout3-companions` |
| G10. Functions of both games | The rows that differ, and the names of the extender of Fallout 3. What is called is counted (`fallout3-function-list`). | nvsim, nvdata | - |
| G11. Beginning and end | The first quest from the settings file, the function that ends a game, going on after it with the add-on. | nvsim, engine-app | G10, request `fallout3-end-and-add-ons` |
| G12. The files of Fallout 3, read as numbers | The two requests of rung 2 that are left: `fallout3-setting-records` and `fallout3-record-fields`. They need the files and no running game. | specs | the owner, or a machine that has the files |

G12 comes first in effect: it turns "data `[h]`" in the tables above into yes or no, and with that decides how
large `Growth` is. G1, G2 and G3 and the New Vegas half of G6 can start without it.

```mermaid
flowchart LR
  T[#539 which game] --> G1[G1 rules]
  T --> G3[G3 layouts]
  G1 --> G5[G5 levels]
  G1 --> G6[G6 damage]
  G1 --> G7[G7 repair]
  G2[G2 settings] --> G5
  G2 --> G8[G8 rest]
  G12[G12 files as numbers] -.-> G2
  G12 -.-> G10[G10 functions] --> G11[G11 beginning and end]
  M[Measurements in the game] -.-> G4[G4 persuading]
  M -.-> G6
  M -.-> G7
  M -.-> G9[G9 karma, crime, companions]
```

## Open points

For the owner. The first choice of each row is recommended and holds until he says otherwise.

| # | Question | Provisional | The other good answer |
| --- | --- | --- | --- |
| 1 | What the engine takes for a setting that no plugin holds | One small table of data for each game: the settings that exist there, and for those that no file holds the value from an observation with its request beside it. A plugin always wins over it. It is no second copy: it holds only what no file holds, and the observation that gives the value also says so. Built like that `today`. Until the request `fallout3-setting-records` is answered nobody knows what the files hold, so the table has every setting that a rule uses, with the number of a page. | Say that it is not known, and leave that rule out, until the value is known. That is the way of `today`; it is stricter, and stops a whole rule for one number. |
| 2 | Whether a player can choose the rule of the other game, for example the repair of New Vegas in Fallout 3 | Not in the settings. A game plays by its own rules, and a mod can change a rule through a hook (D9). | A page of settings with the five choices. `GameRules` would allow it at once, but each combination needs tests, and the choice would have to be saved and sent after all (rule 5). |
| 3 | What happens to an answer with Speech in a session with several players | The skill of the player who leads the conversation counts (P9, P17), and one failure counts for all. | The best skill of those who are there, which makes a group stronger than the original intends. |

## Pages to save

The list with addresses is in [the coverage page](../../specs/coverage/fallout3.md#pages-the-owner-is-asked-to-save).
The copy of the editor's wiki of Fallout 3 would answer most: its formulas for damage, repair, critical hits
and persuading, and its lists of settings and functions.
