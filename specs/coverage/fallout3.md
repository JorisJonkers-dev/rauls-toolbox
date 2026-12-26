---
topic: fallout3
system: coverage
status: draft
---

# Specs: where Fallout 3 plays differently

## Scope

The spec files under [fallout3](../fallout3/), counted by the rule of [the map](README.md#how-the-counts-are-made): 11 spec files, 148 claims (122 documented, 0 observed, 0 analysed, 26 hypothesis, 0 refuted). Counts, names and addresses only; what a claim says is in its spec file. Every spec file ends with a table that says for each claim whether its rule lives in the plugins of the player or in the program of the game. What follows from that for the crates is in [the design page](../../docs/design/two-games.md).

The other specs hold claims on Fallout 3 too, where a page describes both games: [actors/actor-values](../actors/actor-values.md), [actors/factions](../actors/factions.md), [combat/hit-damage](../combat/hit-damage.md), [dialogue/conditions-and-topics](../dialogue/conditions-and-topics.md), [world/time-and-cell-reset](../world/time-and-cell-reset.md) and the specs of [menus](../menus/).

## Spec files

| Spec file | Claims | documented | observed | analysed | hypothesis | refuted | Open questions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [fallout3/actor-values.md](../fallout3/actor-values.md) | 19 | 17 | 0 | 0 | 2 | 0 | 4 |
| [fallout3/damage-and-condition.md](../fallout3/damage-and-condition.md) | 18 | 14 | 0 | 0 | 4 | 0 | 4 |
| [fallout3/weapons-and-repair.md](../fallout3/weapons-and-repair.md) | 17 | 16 | 0 | 0 | 1 | 0 | 4 |
| [fallout3/levels-and-perks.md](../fallout3/levels-and-perks.md) | 16 | 15 | 0 | 0 | 1 | 0 | 3 |
| [fallout3/karma-and-reputation.md](../fallout3/karma-and-reputation.md) | 10 | 7 | 0 | 0 | 3 | 0 | 3 |
| [fallout3/companions.md](../fallout3/companions.md) | 9 | 7 | 0 | 0 | 2 | 0 | 4 |
| [fallout3/rest-radiation-healing.md](../fallout3/rest-radiation-healing.md) | 13 | 10 | 0 | 0 | 3 | 0 | 2 |
| [fallout3/crime-and-owners.md](../fallout3/crime-and-owners.md) | 9 | 6 | 0 | 0 | 3 | 0 | 2 |
| [fallout3/speech-challenge.md](../fallout3/speech-challenge.md) | 10 | 8 | 0 | 0 | 2 | 0 | 3 |
| [fallout3/end-of-main-quest.md](../fallout3/end-of-main-quest.md) | 11 | 8 | 0 | 0 | 3 | 0 | 5 |
| [fallout3/script-functions.md](../fallout3/script-functions.md) | 16 | 14 | 0 | 0 | 2 | 0 | 3 |
| **Total** | 148 | 122 | 0 | 0 | 26 | 0 | 37 |

## What a script can call

The names are in [script-functions](../fallout3/script-functions.md).

| Group | Fallout 3 | New Vegas | In both |
| --- | ---: | ---: | ---: |
| Functions that a condition can name | 236 | 250 | 236, with the same numbers |
| Functions of the script extender (saved pages with its label) | 207 | 601 | 207 |
| Functions of further plugins of the extender of Fallout 3 (saved pages) | 297 | the same 297, and more that are not counted here | 297 |
| Functions of the game itself for scripts | not known: the lists are not saved | not known | not known |

## Pages cited

| Page | Address | Read or saved | Cited by |
| --- | --- | --- | --- |
| Fallout 3, the manual of the PC version | https://store.steampowered.com/manual/22300 | read 2026-12-26 | actor-values, damage-and-condition, weapons-and-repair, levels-and-perks, karma-and-reputation, companions, rest-radiation-healing, crime-and-owners, speech-challenge, end-of-main-quest |
| Fallout: New Vegas, the manual of the PC version | https://store.steampowered.com/manual/22380 | read 2026-12-26 | damage-and-condition, weapons-and-repair, levels-and-perks, companions, rest-radiation-healing, crime-and-owners, speech-challenge |
| fopdoc for Fallout 3, Actor Values | https://tes5edit.github.io/fopdoc/Fallout3/Records/Values/Actor%20Values.html | read 2026-12-26 | actor-values, karma-and-reputation |
| fopdoc for Fallout 3, AMMO | https://tes5edit.github.io/fopdoc/Fallout3/Records/AMMO.html | read 2026-12-26 | weapons-and-repair |
| fopdoc for Fallout 3, BOOK | https://tes5edit.github.io/fopdoc/Fallout3/Records/BOOK.html | read 2026-12-26 | levels-and-perks |
| fopdoc for Fallout 3, CTDA | https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/CTDA.html | read 2026-12-26 | karma-and-reputation, companions, script-functions |
| fopdoc for Fallout 3, DNAM (ARMO, ARMA) | https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/DNAM%20(ARMO,%20ARMA).html | read 2026-12-26 | damage-and-condition |
| fopdoc for Fallout 3, FACT | https://tes5edit.github.io/fopdoc/Fallout3/Records/FACT.html | read 2026-12-26 | karma-and-reputation |
| fopdoc for Fallout 3, INFO | https://tes5edit.github.io/fopdoc/Fallout3/Records/INFO.html | read 2026-12-26 | speech-challenge |
| fopdoc for Fallout 3, NPC_ | https://tes5edit.github.io/fopdoc/Fallout3/Records/NPC_.html | read 2026-12-26 | actor-values |
| fopdoc for Fallout 3, PERK | https://tes5edit.github.io/fopdoc/Fallout3/Records/PERK.html | read 2026-12-26 | levels-and-perks |
| fopdoc for Fallout 3, RADS | https://tes5edit.github.io/fopdoc/Fallout3/Records/RADS.html | read 2026-12-26 | rest-radiation-healing |
| fopdoc for Fallout 3, Records | https://tes5edit.github.io/fopdoc/Fallout3/Records.html | read 2026-12-26 | weapons-and-repair, rest-radiation-healing |
| fopdoc for Fallout 3, Skills | https://tes5edit.github.io/fopdoc/Fallout3/Records/Values/Skills.html | read 2026-12-26 | actor-values |
| fopdoc for Fallout 3, WEAP | https://tes5edit.github.io/fopdoc/Fallout3/Records/WEAP.html | read 2026-12-26 | damage-and-condition, weapons-and-repair |
| fopdoc for New Vegas, Actor Values | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Values/Actor%20Values.html | read 2026-12-26 | actor-values |
| fopdoc for New Vegas, AMMO | https://tes5edit.github.io/fopdoc/FalloutNV/Records/AMMO.html | read 2026-12-26 | weapons-and-repair |
| fopdoc for New Vegas, ARMO | https://tes5edit.github.io/fopdoc/FalloutNV/Records/ARMO.html | read 2026-12-26 | damage-and-condition |
| fopdoc for New Vegas, CTDA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html | read 2026-12-26 | karma-and-reputation, script-functions |
| fopdoc for New Vegas, FACT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html | read 2026-12-26 | karma-and-reputation |
| fopdoc for New Vegas, INFO | https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html | read 2026-12-26 | speech-challenge |
| fopdoc for New Vegas, NPC_ | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html | read 2026-12-26 | actor-values |
| fopdoc for New Vegas, PERK | https://tes5edit.github.io/fopdoc/FalloutNV/Records/PERK.html | read 2026-12-26 | levels-and-perks |
| fopdoc for New Vegas, Records | https://tes5edit.github.io/fopdoc/FalloutNV/Records.html | read 2026-12-26 | weapons-and-repair, rest-radiation-healing |
| fopdoc for New Vegas, REFR | https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html | read 2026-12-26 | script-functions |
| fopdoc for New Vegas, WEAP | https://tes5edit.github.io/fopdoc/FalloutNV/Records/WEAP.html | read 2026-12-26 | damage-and-condition, weapons-and-repair |
| FOSE, documentation of its commands | https://fose.silverlock.org/fose_command_doc.html | read 2026-12-26 | script-functions |
| GameBanshee on Fallout 3, attributes | https://www.gamebanshee.com/fallout3/attributes.php | read 2026-12-26 | actor-values |
| GameBanshee on Fallout 3, otherstatistics | https://www.gamebanshee.com/fallout3/otherstatistics.php | read 2026-12-26 | actor-values, levels-and-perks, karma-and-reputation |
| GameBanshee on New Vegas, attributes | https://www.gamebanshee.com/falloutnewvegas/attributes.php | read 2026-12-26 | actor-values, levels-and-perks, companions |
| Gamepressure, basics of combat in Fallout 3 | https://www.gamepressure.com/fallout3/basics/z91699 | read 2026-12-26 | crime-and-owners |
| Gamepressure, Escape | https://www.gamepressure.com/fallout3/escape/zf1626 | read 2026-12-26 | end-of-main-quest |
| Gamepressure, Future imperfect | https://www.gamepressure.com/fallout3/future-imperfect/ze1625 | read 2026-12-26 | end-of-main-quest |
| Gamepressure, schematics of unique weapons in Fallout 3 | https://www.gamepressure.com/fallout3/unique-weapon-schematics/z6169f | read 2026-12-26 | weapons-and-repair |
| Gamepressure, stealing in Fallout 3 | https://www.gamepressure.com/fallout3/dirty-deeds/z916a1 | read 2026-12-26 | karma-and-reputation, crime-and-owners |
| Gamepressure, storing equipment and doing repairs in Fallout 3 | https://www.gamepressure.com/fallout3/storing-equipment-and-doing-repairs/z5169e | read 2026-12-26 | weapons-and-repair, rest-radiation-healing |
| Gamepressure, the endings of Fallout 3 | https://www.gamepressure.com/fallout3/take-it-back-endings/zb16a3 | read 2026-12-26 | end-of-main-quest |
| Gamepressure, the first scenes of Fallout 3 | https://www.gamepressure.com/fallout3/baby-steps/zc1623 | read 2026-12-26 | end-of-main-quest |
| Gamepressure, threats in Fallout 3 | https://www.gamepressure.com/fallout3/threats/z81689 | read 2026-12-26 | rest-radiation-healing |
| Gamer Guides on Fallout 3, agility | https://www.gamerguides.com/fallout-3/guide/introduction/special-attributes/agility | read 2026-12-26 | actor-values |
| Gamer Guides on Fallout 3, endurance | https://www.gamerguides.com/fallout-3/guide/introduction/special-attributes/endurance | read 2026-12-26 | actor-values |
| Gamer Guides on Fallout 3, intelligence | https://www.gamerguides.com/fallout-3/guide/introduction/special-attributes/intelligence | read 2026-12-26 | levels-and-perks |
| Gamer Guides on Fallout 3, perks | https://www.gamerguides.com/fallout-3/guide/introduction/perks | read 2026-12-26 | levels-and-perks |
| Gamer Guides on Fallout 3, skills | https://www.gamerguides.com/fallout-3/guide/introduction/skills | read 2026-12-26 | actor-values, levels-and-perks |
| Gamer Guides on Fallout 3, speech | https://www.gamerguides.com/fallout-3/guide/introduction/skills/speech | read 2026-12-26 | speech-challenge |
| Gamer Guides on New Vegas, perks | https://www.gamerguides.com/fallout-new-vegas/guide/character-creation/perks | read 2026-12-26 | levels-and-perks |
| Gamer Guides on New Vegas, repair | https://www.gamerguides.com/fallout-new-vegas/guide/character-creation/skills/repair | read 2026-12-26 | weapons-and-repair |
| Gamer Guides on New Vegas, skills | https://www.gamerguides.com/fallout-new-vegas/guide/character-creation/skills | read 2026-12-26 | levels-and-perks |
| GECK wiki, ExitGame | https://geckwiki.com/index.php?title=ExitGame&oldid=28975 | saved 2026-11-21 | end-of-main-quest, script-functions |
| GECK wiki, Function | https://geckwiki.com/index.php?title=Function&oldid=35672 | saved 2026-11-21 | script-functions |
| GECK wiki, GetArmorDT | https://geckwiki.com/index.php?title=GetArmorDT&oldid=34303 | saved 2026-11-21 | damage-and-condition |
| GECK wiki, GetGameDaysPassed | https://geckwiki.com/index.php?title=GetGameDaysPassed&oldid=40378 | saved 2026-11-21 | end-of-main-quest |
| GECK wiki, GetPCMiscStat | https://geckwiki.com/index.php?title=GetPCMiscStat&oldid=33681 | saved 2026-11-21 | crime-and-owners, script-functions |
| GECK wiki, GetWeaponAnimType | https://geckwiki.com/index.php?title=GetWeaponAnimType&oldid=30028 | saved 2026-11-21 | weapons-and-repair, script-functions |
| GECK wiki, GetWeaponType | https://geckwiki.com/index.php?title=GetWeaponType&oldid=30061 | saved 2026-11-21 | script-functions |
| GECK wiki, List of Fallout 3 Global Variables | https://geckwiki.com/index.php?title=List_of_Fallout_3_Global_Variables&oldid=34415 | saved 2026-11-21 | karma-and-reputation, speech-challenge, end-of-main-quest |
| GECK wiki, MenuMode | https://geckwiki.com/index.php?title=MenuMode&oldid=34323 | saved 2026-11-21 | companions |
| GECK wiki, MenuMode (Function) | https://geckwiki.com/index.php?title=MenuMode_(Function)&oldid=39341 | saved 2026-11-21 | script-functions |
| GECK wiki, PlayMusic | https://geckwiki.com/index.php?title=PlayMusic&oldid=28903 | saved 2026-11-21 | script-functions |
| GECK wiki, SetOptionalPatch | https://geckwiki.com/index.php?title=SetOptionalPatch&oldid=29202 | saved 2026-11-21 | weapons-and-repair |
| GECK wiki, Settings | https://geckwiki.com/index.php?title=Settings&oldid=34339 | saved 2026-11-21 | actor-values, damage-and-condition, levels-and-perks, rest-radiation-healing, crime-and-owners |
| GECK wiki, ShowPerkMenu | https://geckwiki.com/index.php?title=ShowPerkMenu&oldid=35088 | saved 2026-11-21 | levels-and-perks |
| GECK wiki, Stats List | https://geckwiki.com/index.php?title=Stats_List&oldid=35783 | saved 2026-11-21 | actor-values, damage-and-condition |
| GECK wiki, TTW Mod Conversion Package and Guidelines | https://geckwiki.com/index.php?title=TTW_Mod_Conversion_Package_and_Guidelines&oldid=38484 | saved 2026-11-21 | weapons-and-repair, companions, script-functions |
| GECK wiki, Weapons | https://geckwiki.com/index.php?title=Weapons&oldid=41177 | saved 2026-11-21 | damage-and-condition |
| GQ Game Mods, combat and difficulty of Fallout 3 | https://gq-game-mods.blogspot.com/2012/03/fallout-3-combat-and-difficulty.html | read 2026-12-26 | damage-and-condition |
| Tale of Two Wastelands, questions and answers | https://thebestoftimes.moddinglinked.com/faq.html | read 2026-12-26 | end-of-main-quest |
| TheGamer, companions of Fallout 3 | https://www.thegamer.com/fallout-3-things-companions-no-sense/ | read 2026-12-26 | companions |
| W. Phons, New Vegas compared with Fallout 3 | https://wuphonsreach.github.io/blog/2010/10/23/fonv-new-vegas-vs-fallout-3.html | read 2026-12-26 | weapons-and-repair |
| Wikipedia, Fallout 3 | https://en.wikipedia.org/wiki/Fallout_3 | read 2026-12-26 | karma-and-reputation, companions |
| Wikipedia, Fallout 3 downloadable content | https://en.wikipedia.org/wiki/Fallout_3_downloadable_content | read 2026-12-26 | levels-and-perks, end-of-main-quest |
| Wikipedia, Fallout: New Vegas | https://en.wikipedia.org/wiki/Fallout:_New_Vegas | read 2026-12-26 | companions, rest-radiation-healing, end-of-main-quest |

## Open contradictions

- The experience for level 30: a page for players gives 71,250 for New Vegas, and the rule that the same site gives for both games makes it 66,700 ([levels-and-perks](../fallout3/levels-and-perks.md), first open questions).
- Whether an answer with Speech is a real chance: one page for players says that loading the game again helps, another one, seen only in the results of a search, says that the number is a limit without chance ([speech-challenge](../fallout3/speech-challenge.md), C5 and C6).
- Whether a theft costs karma when the owner sees it: a page for players on Fallout 3 says that every theft does, and [world/time-and-cell-reset](../world/time-and-cell-reset.md), C28, supposes the opposite for New Vegas.

## Observation requests

Named in the claims, written, and not run. Rung 2 reads the player's data files and needs no running game.

| Request | Rung | Named by |
| --- | ---: | --- |
| fallout3-actor-values | 3 | actor-values |
| fallout3-companions | 3 | companions |
| fallout3-damage | 3 | actor-values, damage-and-condition |
| fallout3-end-and-add-ons | 3 | end-of-main-quest |
| fallout3-function-list | 2 | companions, end-of-main-quest, script-functions |
| fallout3-karma-steps | 3 | karma-and-reputation, crime-and-owners |
| fallout3-record-fields | 2 | weapons-and-repair, levels-and-perks, rest-radiation-healing, speech-challenge |
| fallout3-repair-limit | 3 | weapons-and-repair |
| fallout3-rest-and-healing | 3 | rest-radiation-healing |
| fallout3-setting-records | 2 | actor-values, damage-and-condition, weapons-and-repair, levels-and-perks, karma-and-reputation, rest-radiation-healing, speech-challenge, end-of-main-quest |
| fallout3-speech-challenge | 3 | speech-challenge |
| fallout3-town-forgets | 3 | crime-and-owners |

## Pages the owner is asked to save

Each of these refuses automated readers, and nothing was done to get around that. With the first four rows most of the hypotheses on numbers can become documented claims.

| Page | Address | Needed for |
| --- | --- | --- |
| Copy of the wiki of the editor of Fallout 3: Weapon Damage Formula, Critical Hit Chance Formula, Gun Spread Formula | https://geck.uesp.net/wiki/Weapon_Damage_Formula | damage-and-condition |
| The same: Derived Statistics, Derived Skill Settings, Actor Value Codes | https://geck.uesp.net/wiki/Derived_Statistics | actor-values, script-functions |
| The same: Item Repair Formula, Barter System Formula, VATS Settings, Experience Settings | https://geck.uesp.net/wiki/Item_Repair_Formula | weapons-and-repair, damage-and-condition, levels-and-perks |
| The same: Speech Challenge and its settings, Category:Functions, Category:Settings | https://geck.uesp.net/wiki/Category:Functions | speech-challenge, script-functions |
| GECK wiki: Category:Functions_(FO3), Category:Functions_(GECK), Category:Functions_(Vegas) | https://geckwiki.com/index.php?title=Category:Functions_(FO3) | script-functions |
| The Fallout wiki: Fallout 3 SPECIAL, Fallout 3 skills, Karma, Broken Steel, Fallout 3 Add-ons | https://fallout.wiki/wiki/Fallout_3_skills | actor-values, karma-and-reputation, end-of-main-quest |
| Fandom, Fallout 3 skills, Fallout 3 companions, Karma, Critical Chance | https://fallout.fandom.com/wiki/Fallout_3_companions | companions, karma-and-reputation, damage-and-condition |
| StrategyWiki, Fallout 3: Karma, Skills, Resulting Statistics | https://strategywiki.org/wiki/Fallout_3/Karma | karma-and-reputation, speech-challenge |
| Super Cheats, followers of Fallout 3 | https://www.supercheats.com/guides/fallout-3/followers | companions |
| Dot Esports, all companions in Fallout 3 | https://dotesports.com/fallout/news/all-companions-in-fallout-3 | companions |
