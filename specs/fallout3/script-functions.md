---
topic: script-functions
system: fallout3
status: draft
---

# What a script of Fallout 3 can call

## Scope

Which functions the scripts and conditions of Fallout 3 can use, counted and compared with New Vegas: those only one game has, and those with the same name that answer something else. What a function takes and gives is in the specs under [script](../script/). The count of the pages is of the pages saved on 2026-11-21, so a function without a saved page is not in it.

## Sources

| Page | Address | Read or saved |
| --- | --- | --- |
| GECK wiki, TTW Mod Conversion Package and Guidelines | https://geckwiki.com/index.php?title=TTW_Mod_Conversion_Package_and_Guidelines&oldid=38484 | saved 2026-11-21 |
| fopdoc for New Vegas, REFR | https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html | read 2026-12-26 |
| fopdoc for Fallout 3, CTDA | https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/CTDA.html | read 2026-12-26 |
| fopdoc for New Vegas, CTDA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html | read 2026-12-26 |
| FOSE, documentation of its commands | https://fose.silverlock.org/fose_command_doc.html | read 2026-12-26 |
| GECK wiki, Function | https://geckwiki.com/index.php?title=Function&oldid=35672 | saved 2026-11-21 |
| GECK wiki, GetWeaponType | https://geckwiki.com/index.php?title=GetWeaponType&oldid=30061 | saved 2026-11-21 |
| GECK wiki, GetWeaponAnimType | https://geckwiki.com/index.php?title=GetWeaponAnimType&oldid=30028 | saved 2026-11-21 |
| GECK wiki, MenuMode (Function) | https://geckwiki.com/index.php?title=MenuMode_(Function)&oldid=39341 | saved 2026-11-21 |
| GECK wiki, GetPCMiscStat | https://geckwiki.com/index.php?title=GetPCMiscStat&oldid=33681 | saved 2026-11-21 |
| GECK wiki, PlayMusic | https://geckwiki.com/index.php?title=PlayMusic&oldid=28903 | saved 2026-11-21 |
| GECK wiki, ExitGame | https://geckwiki.com/index.php?title=ExitGame&oldid=28975 | saved 2026-11-21 |

## Claims

**Conditions**

### C1

- claim: A condition of Fallout 3 can name 236 functions, and one of New Vegas 250. All 236 have the same number in New Vegas.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/CTDA.html
- method: read 2026-12-26; counted, and compared by number and name with the page of New Vegas
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition in the files of Fallout 3 names a function that has another number, or another meaning, in New Vegas.

### C2

- claim: The 14 functions that only a condition of New Vegas can name: GetPlayerControlsDisabled (98), GetObjectiveCompleted (420), GetObjectiveDisplayed (421), IsPlayerTagSkill (462), GetReputation (573), GetReputationPct (574), GetReputationThreshold (575), IsHardcore (586), GetForceHitReaction (601), ChallengeLocked (607), GetCasinoWinningStage (610), PlayerInRegion (612), GetChallengeCompleted (614), IsAlwaysHardcore (619).
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html
- method: read 2026-12-26; the functions of this page that are not on the page of Fallout 3
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition in the files of Fallout 3 names one of these numbers.

### C3

- claim: A condition that asks how something happened in a fight has the values 0 to 15 in Fallout 3. New Vegas adds 16 to 19.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/Fallout3/Records/Subrecords/CTDA.html
- method: read 2026-12-26; the list of events; compared with the page of New Vegas
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition of Fallout 3 asks for the event 17.

**Functions of the two extenders**

### C4

- claim: The script extender of Fallout 3 (FOSE) adds 188 functions by its own documentation.
- tag: documented
- source: https://fose.silverlock.org/fose_command_doc.html
- method: read 2026-12-26; counted in its short list, without the lines that are no function
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The short list names another number of functions.

### C5

- claim: The saved pages of the wiki label 207 functions as added by FOSE, and all 207 as in the script extender of New Vegas (NVSE) as well. The three functions of FOSE that tell its version are not among them. So the labels and the list of C4 do not agree: the wiki has at least 22 more.
- tag: documented
- source: https://geckwiki.com/index.php?title=Function&oldid=35672
- method: read; page saved 2026-11-21; counted over the labels of the saved pages of the same wiki; the page of the claim links the lists
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A saved page is labelled with FOSE and not with NVSE.

### C6

- claim: NVSE has 394 more functions by the same labels, which a script of Fallout 3 cannot call with FOSE alone.
- tag: documented
- source: https://geckwiki.com/index.php?title=Function&oldid=35672
- method: read; page saved 2026-11-21; 601 saved pages with the label NVSE, less the 207
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A function with the label NVSE and without FOSE works in Fallout 3 with FOSE alone.

### C7

- claim: Two more plugins of the extender of Fallout 3 add 132 and 167 functions (ButcherPete FOSE and Command Extender), 297 different ones together, because two are in both. New Vegas has each of these too, from its extender or from one of its plugins.
- tag: documented
- source: https://geckwiki.com/index.php?title=Function&oldid=35672
- method: read; page saved 2026-11-21; counted over the labels of the saved pages of the same wiki
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A saved page with one of these two labels has no label of an extender or a plugin for New Vegas.

**The same name with another answer**

### C8

- claim: GetWeaponType gives 0 to 12 in Fallout 3 and 0 to 13 in New Vegas, where 13 is a weapon that is thrown.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponType&oldid=30061
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weapon of Fallout 3 gives 13.

### C9

- claim: GetWeaponAnimType gives 0 to 11 in both games. The 13 kinds of Fallout 3 and the 14 of New Vegas fall together into these.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponAnimType&oldid=30028
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The function gives a number above 11 in one of the games.

### C10

- claim: MenuMode knows ten menus only in New Vegas: 1061, 1074 to 1077 and 1080 to 1084 for the parts of a weapon, the testing machine, the wheel of a companion, an unused list of questions, recipes, four games of chance and traits. The numbers of the other menus are the same.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode_(Function)&oldid=39341
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A menu of Fallout 3 has one of these numbers.

### C11

- claim: The first screen of Fallout 3 has no number of its own: while it is open, MenuMode says yes for 1004, 1007 and 1013 and for no other.
- tag: documented
- source: https://geckwiki.com/index.php?title=MenuMode_(Function)&oldid=39341
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: MenuMode with another number says yes on the first screen of Fallout 3.

### C12

- claim: GetPCMiscStat takes the name of a number of the player. Five names exist only in Fallout 3: found bobbleheads, captives set free, contracts done, justice served, and persons put into a trance.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPCMiscStat&oldid=33681
- method: read; page saved 2026-11-21; the five as that only Fallout 3 has are also on the page about the conversion of mods for Tale of Two Wastelands
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: New Vegas counts found bobbleheads.

### C13

- claim: PlayMusic does not stop the music of a marker for music in New Vegas. Fallout 3 has no such markers.
- tag: documented
- source: https://geckwiki.com/index.php?title=PlayMusic&oldid=28903
- method: read; page saved 2026-11-21; the marker for music is a record and a field of the reference that only New Vegas has (fopdoc, REFR and MSET)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A reference in the files of Fallout 3 is a marker for music.

### C14

- claim: The names of values in a script differ as the values do: Small Guns is written where New Vegas writes Guns, and Survival, Turbo and the three needs do not exist as names in Fallout 3.
- tag: hypothesis
- source: none
- method: none; follows from C2 and C3 of [actor-values](actor-values.md)
- tried: rung 1: the list of names for scripts (Actor Value Codes) of the wikis of the editor is not saved and refuses automated readers. rung 2: a compiled script holds the value by number, request fallout3-function-list, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A script in the files of Fallout 3 names the value Survival.

### C15

- claim: A script function has the same number in a compiled script of both games when a condition of both games can name it.
- tag: hypothesis
- source: none
- method: none; follows from C1; the relation between the number in a condition and the number in a compiled script was not found on a page that was read
- tried: rung 1: the pages of the format describe the compiled script as bytes. rung 2: request fallout3-function-list, not run.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A compiled script of Fallout 3 uses a number for a function that stands for another function in New Vegas.

### C16

- claim: ExitGame plays the names of those who made the game and goes back to the first screen. The page files it as a function of Fallout 3.
- tag: documented
- source: https://geckwiki.com/index.php?title=ExitGame&oldid=28975
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: ExitGame closes the program at once.

## Data or program

Where the rule of each claim lives: in the plugins that the player owns (a record or a setting), or in the program of the game. Only what is in the plugins comes right by reading them. The last column says how sure the place is, not how sure the claim is.

| Claim | Kept in | How sure |
| --- | --- | --- |
| C1 | record CTDA holds the number; what a number means is in the program of each game | [documented]: the page of the format lists the field |
| C2 | record CTDA | [documented]: the page of the format lists the field |
| C3 | record CTDA | [documented]: the page of the format lists the field |
| C4 | the extender, not the game | [documented] by the page of the claim |
| C5 | the extender | [documented] by the labels of the saved pages |
| C6 | the extender | [documented] by the labels of the saved pages |
| C7 | the plugins of the extender | [documented] by the labels of the saved pages |
| C8 | record WEAP | [documented]: the page of the format lists the field |
| C9 | the program | [hypothesis]: no page that was read names a record or a setting for it |
| C10 | the program | [hypothesis]: no page that was read names a record or a setting for it |
| C11 | the program | [hypothesis]: no page that was read names a record or a setting for it |
| C12 | the list of numbers is in the program | [hypothesis]: no page that was read names a record or a setting for it |
| C13 | record REFR and MSET | [documented]: the page of the format lists the field |
| C14 | scripts (SCPT, and the scripts in quests and lines) hold numbers after compiling; which name stands for which number is in the program | [hypothesis] |
| C15 | scripts (SCPT, SCDA) hold the number, the program the meaning | [hypothesis] |
| C16 | scripts call it, the program does it | [documented]: the page of the format lists the field for the call |

## Open questions

- How many functions the program of Fallout 3 itself has, and which of New Vegas are missing there. The lists of functions of the editor for both games (the categories `Functions (FO3)`, `Functions (GECK)` and `Functions (Vegas)` of the GECK wiki) are not saved and refuse automated readers.
- Which functions the scripts of Fallout 3 really call, and how often. Request fallout3-function-list counts numbers in compiled scripts and writes down no script.
- Whether the engine has to offer the functions of FOSE under their own names. Its three functions for the version are the only ones without a like in New Vegas.
