---
topic: script-language-specs
system: coverage
status: draft
---

# Specs: Script language (script/language-*)

## Scope

The spec files of this group, counted by the rule of [the map](README.md#how-the-counts-are-made): 3 spec files, 65 claims (64 documented, 1 observed, 0 analysed, 0 hypothesis, 0 refuted). Counts, names, ids and the files' own question sentences only; what a claim says is in its spec file. Open questions are quoted from the spec files and the observation files; none is answered here.

## Spec files

| Spec file | Claims | documented | observed | analysed | hypothesis | refuted | Open questions |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| [script/language-expressions-and-calls.md](../script/language-expressions-and-calls.md) | 25 | 25 | 0 | 0 | 0 | 0 | 8 |
| [script/language-script-types-and-blocks.md](../script/language-script-types-and-blocks.md) | 21 | 21 | 0 | 0 | 0 | 0 | 6 |
| [script/language-variables-and-values.md](../script/language-variables-and-values.md) | 19 | 18 | 1 | 0 | 0 | 0 | 7 |
| **Total** | 65 | 64 | 1 | 0 | 0 | 0 | 21 |

## Pages cited

Pages the spec files of this group name in their Sources tables; the saved date is the one the spec file states. A page counts as covered in [the map](README.md) when its address is the source of a claim.

| Page | Address | Saved | Cited by |
| --- | --- | --- | --- |
| GECK Wiki, Scripting for Beginners | https://geckwiki.com/index.php?title=Scripting_for_Beginners&oldid=39631 | 2026-11-21 | language-expressions-and-calls, language-script-types-and-blocks, language-variables-and-values |
| GECK Wiki, Function syntax | https://geckwiki.com/index.php?title=Function_syntax&oldid=21547 | 2026-11-21 | language-expressions-and-calls, language-variables-and-values |
| GECK Wiki, Reference functions | https://geckwiki.com/index.php?title=Reference_functions&oldid=20613 | 2026-11-21 | language-expressions-and-calls |
| GECK Wiki, Calling reference | https://geckwiki.com/index.php?title=Calling_reference&oldid=31460 | 2026-11-21 | language-expressions-and-calls, language-variables-and-values |
| GECK Wiki, Reference scripts | https://geckwiki.com/index.php?title=Reference_scripts&oldid=20612 | 2026-11-21 | language-expressions-and-calls, language-script-types-and-blocks |
| GECK Wiki, Non-reference scripts | https://geckwiki.com/index.php?title=Non-reference_scripts&oldid=5324 | 2026-11-21 | language-expressions-and-calls, language-script-types-and-blocks |
| GECK Wiki, Encapsulation | https://geckwiki.com/index.php?title=Encapsulation&oldid=13200 | 2026-11-21 | language-expressions-and-calls |
| GECK Wiki, Using Bitmasks | https://geckwiki.com/index.php?title=Using_Bitmasks&oldid=30687 | 2026-11-21 | language-expressions-and-calls |
| GECK Wiki, Object scripts | https://geckwiki.com/index.php?title=Object_scripts&oldid=31969 | 2026-11-21 | language-script-types-and-blocks |
| GECK Wiki, Quest scripts | https://geckwiki.com/index.php?title=Quest_scripts&oldid=31536 | 2026-11-21 | language-script-types-and-blocks |
| GECK Wiki, Edit Scripts | https://geckwiki.com/index.php?title=Edit_Scripts&oldid=16881 | 2026-11-21 | language-script-types-and-blocks |
| GECK Wiki, Running an OnLoad block on a disabled item | https://geckwiki.com/index.php?title=Running_an_OnLoad_block_on_a_disabled_item&oldid=6113 | 2026-11-21 | language-script-types-and-blocks |
| GECK Wiki, Int | https://geckwiki.com/index.php?title=Int&oldid=35681 | 2026-11-21 | language-variables-and-values |
| GECK Wiki, Float | https://geckwiki.com/index.php?title=Float&oldid=35669 | 2026-11-21 | language-variables-and-values |
| GECK Wiki, Boolean | https://geckwiki.com/index.php?title=Boolean&oldid=35654 | 2026-11-21 | language-variables-and-values |
| GECK Wiki, Ref Variable | https://geckwiki.com/index.php?title=Ref_Variable&oldid=31734 | 2026-11-21 | language-variables-and-values |
| GECK Wiki, Base Form | https://geckwiki.com/index.php?title=Base_Form&oldid=21483 | 2026-11-21 | language-variables-and-values |
| GECK Wiki, Globals | https://geckwiki.com/index.php?title=Globals&oldid=37751 | 2026-11-21 | language-variables-and-values |

## Observation files

| Observation | Status | Date | Question | First sentence of the result |
| --- | --- | --- | --- | --- |
| [script-disabled-reference-unloaded-cell](../observations/script-disabled-reference-unloaded-cell.md) | open | 2026-12-24 | Does the GameMode block of an object script run on a disabled reference while the cell of the reference is not loaded? | Not run yet. |
| [script-int-variable-width](../observations/script-int-variable-width.md) | open | 2026-12-24 | Does an int variable give back exactly every whole number of up to 53 bits that is stored in it, in play and after a save and a load, and if not, from which size on does it lose something? Larger numbers are not asked: the extender hands numbers over in double precision, so nothing larger can be told apart. | Not run yet. |
| [script-reference-equality](../observations/script-reference-equality.md) | open | 2026-12-24 | Does the equal operator of the original find two ref variables equal exactly when they hold the same reference, or can it find two different references equal? | Not run yet. |

## Open contradictions

Statements of two pages that a spec file keeps side by side (the file says both are kept or that the matter is not settled). Quoted by their opening words; the file holds the full text.

| Spec file | Open question | Opening words |
| --- | --- | --- |
| [script/language-expressions-and-calls.md](../script/language-expressions-and-calls.md) | Q1 | "One page says an int is usually ..." |
| [script/language-script-types-and-blocks.md](../script/language-script-types-and-blocks.md) | Q2 | "One page says an object script runs ..." |
| [script/language-variables-and-values.md](../script/language-variables-and-values.md) | Q2 | "The page on ref variables compares references ..." |

## Questions left for the running game and for the next pages

Every bullet under "Open questions" in the spec files, by file and number, as the file asks it (a bullet that opens with a statement is shown by its question sentence, or by its opening words when it has none).

| Spec file | Q | Question |
| --- | ---: | --- |
| [script/language-expressions-and-calls.md](../script/language-expressions-and-calls.md) | 1 | "One page says an int is usually ..." |
| [script/language-expressions-and-calls.md](../script/language-expressions-and-calls.md) | 2 | "Operator precedence: no page of this group ..." |
| [script/language-expressions-and-calls.md](../script/language-expressions-and-calls.md) | 3 | Does the right side of an and or of an or run when the left side already decides the result? |
| [script/language-expressions-and-calls.md](../script/language-expressions-and-calls.md) | 4 | In which order are the arguments of a call worked out? |
| [script/language-expressions-and-calls.md](../script/language-expressions-and-calls.md) | 5 | Is there a limit on the length of a line, on the length of a script, or on how deeply ifs may be nested? |
| [script/language-expressions-and-calls.md](../script/language-expressions-and-calls.md) | 6 | Which further statements does the unextended language have (for instance a way to leave a block early)? |
| [script/language-expressions-and-calls.md](../script/language-expressions-and-calls.md) | 7 | Does division of two whole numbers give a fraction before it is stored? |
| [script/language-expressions-and-calls.md](../script/language-expressions-and-calls.md) | 8 | Are commas between arguments truly the same as spaces in every position, also after the function name? |
| [script/language-script-types-and-blocks.md](../script/language-script-types-and-blocks.md) | 1 | In which order do the scripts of different objects, quests and effects run within one frame? |
| [script/language-script-types-and-blocks.md](../script/language-script-types-and-blocks.md) | 2 | "One page says an object script runs ..." |
| [script/language-script-types-and-blocks.md](../script/language-script-types-and-blocks.md) | 3 | When exactly does the first run of a quest script fall after the quest starts, and is the delay counted in game time or in real time? |
| [script/language-script-types-and-blocks.md](../script/language-script-types-and-blocks.md) | 4 | Which block types may a quest script use: only GameMode and MenuMode? |
| [script/language-script-types-and-blocks.md](../script/language-script-types-and-blocks.md) | 5 | Does a block with a parameter run when the parameter does not match, and how many parameters can a block type take? |
| [script/language-script-types-and-blocks.md](../script/language-script-types-and-blocks.md) | 6 | What happens when two blocks of the same type stand in one script: do both run in the frame? |
| [script/language-variables-and-values.md](../script/language-variables-and-values.md) | 1 | Is a fraction rounded toward the lower number or toward zero when it is negative? |
| [script/language-variables-and-values.md](../script/language-variables-and-values.md) | 2 | "The page on ref variables compares references ..." |
| [script/language-variables-and-values.md](../script/language-variables-and-values.md) | 3 | Are float variables of a script stored in double precision like int variables? |
| [script/language-variables-and-values.md](../script/language-variables-and-values.md) | 4 | What is the largest whole number an int variable holds exactly in play and in a saved game? |
| [script/language-variables-and-values.md](../script/language-variables-and-values.md) | 5 | How long may a variable name be, and which characters may it hold? |
| [script/language-variables-and-values.md](../script/language-variables-and-values.md) | 6 | How many variables may one script declare? |
| [script/language-variables-and-values.md](../script/language-variables-and-values.md) | 7 | Does a script variable keep its value across a save and load in every kind of script, effect scripts included? |

## Still hypothesis

0 claims of this group are tagged hypothesis.

None.
