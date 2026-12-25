---
topic: conditions-and-topics
system: dialogue
status: draft
---

# Conditions, and how a line of dialogue is chosen

## Scope

Two rules that belong together. The first is how a list of conditions is read; it holds for every list in the game: lines of dialogue, quests, items of quest stages, targets of objectives, packages, perks, effects, messages, terminals, recipes and idle animations. The second is how the topics of a conversation are offered and which line is said. What each condition function returns is not here, and neither is the speech of an actor in combat. Quests and their stages are in [stages-and-objectives](../quests/stages-and-objectives.md).

A topic is what the player can choose. It holds lines: each line is one answer with its own conditions, and may consist of several responses that are said one after the other.

## Sources

Pages read for this file. Each is cited by its live address; the saved copies of the wiki pages are in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| fopdoc, CTDA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html | read 2026-12-24 |
| GECK Wiki, Quest and Dialogue Tutorial | https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 | 2026-11-21 |
| GECK Wiki, GetConditionFormOneInt | https://geckwiki.com/index.php?title=GetConditionFormOneInt&oldid=39699 | 2026-11-21 |
| GECK Wiki, GetPerkModifier | https://geckwiki.com/index.php?title=GetPerkModifier&oldid=29952 | 2026-11-21 |
| GECK Wiki, GetConditionFormThreeCount | https://geckwiki.com/index.php?title=GetConditionFormThreeCount&oldid=39723 | 2026-11-21 |
| GECK Wiki, EvalConditionListFormOne | https://geckwiki.com/index.php?title=EvalConditionListFormOne&oldid=39708 | 2026-11-21 |
| GECK Wiki, ConditionPrint | https://geckwiki.com/index.php?title=ConditionPrint&oldid=27217 | 2026-11-21 |
| GECK Wiki, CallFunctionCond | https://geckwiki.com/index.php?title=CallFunctionCond&oldid=29587 | 2026-11-21 |
| GECK Wiki, How to conditionalize dialogue based on multiple variables | https://geckwiki.com/index.php?title=How_to_conditionalize_dialogue_based_on_multiple_variables&oldid=4186 | 2026-11-21 |
| GECK Wiki, Using Complex Conditions | https://geckwiki.com/index.php?title=Using_Complex_Conditions&oldid=34449 | 2026-11-21 |
| GECK Wiki, GetConditionFormOneCount | https://geckwiki.com/index.php?title=GetConditionFormOneCount&oldid=39698 | 2026-11-21 |
| GECK Wiki, GetConditionFormTwoCount | https://geckwiki.com/index.php?title=GetConditionFormTwoCount&oldid=39709 | 2026-11-21 |
| fopdoc, QUST | https://tes5edit.github.io/fopdoc/FalloutNV/Records/QUST.html | read 2026-12-24 |
| fopdoc, DIAL | https://tes5edit.github.io/fopdoc/FalloutNV/Records/DIAL.html | read 2026-12-24 |
| GECK Wiki, TopicGetType | https://geckwiki.com/index.php?title=TopicGetType&oldid=31673 | 2026-11-21 |
| GECK Wiki, TopicSetPriority | https://geckwiki.com/index.php?title=TopicSetPriority&oldid=34526 | 2026-11-21 |
| fopdoc, INFO | https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html | read 2026-12-24 |
| GECK Wiki, How to script conversation between two or more NPCs | https://geckwiki.com/index.php?title=How_to_script_conversation_between_two_or_more_NPCs&oldid=34378 | 2026-11-21 |
| GECK Wiki, TopicInfoSetSaidOnce | https://geckwiki.com/index.php?title=TopicInfoSetSaidOnce&oldid=40349 | 2026-11-21 |
| GECK Wiki, GetDialogueInfoFlags | https://geckwiki.com/index.php?title=GetDialogueInfoFlags&oldid=40065 | 2026-11-21 |
| GECK Wiki, GetTopicPrompt | https://geckwiki.com/index.php?title=GetTopicPrompt&oldid=37559 | 2026-11-21 |
| GECK Wiki, SetDialogueTopicOrder | https://geckwiki.com/index.php?title=SetDialogueTopicOrder&oldid=40968 | 2026-11-21 |
| GECK Wiki, GetQuestFlag | https://geckwiki.com/index.php?title=GetQuestFlag&oldid=38689 | 2026-11-21 |
| GECK Wiki, SayToDone | https://geckwiki.com/index.php?title=SayToDone&oldid=32860 | 2026-11-21 |
| GECK Wiki, Three Way Conversation Tutorial | https://geckwiki.com/index.php?title=Three_Way_Conversation_Tutorial&oldid=35641 | 2026-11-21 |

## Claims

**One condition**

### C1

- claim: A condition calls one function with at most two parameters and compares the result with a number. The number stands in the condition itself, or is the value of a global variable.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html
- method: read 2026-12-24; also read https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetConditionFormOneInt&oldid=39699 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition in the data files with more than two parameters.

### C2

- claim: There are six comparisons: equal (0), not equal (1), greater (2), greater or equal (3), less (4) and less or equal (5). The result of the function stands on the left.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetConditionFormOneInt&oldid=39699
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html (read 2026-12-24); the numbers are those of the script function on the first page; how the record stores them is in the next two claims
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition with the number 4 that holds when the result is greater than the value.

### C3

- claim: The description of the record prints the comparisons as 0x0000, 0x2000, 0x4000, 0x6000, 0x8000 and 0xA000, in the order of these numbers. It gives the field that holds them a size of one byte, into which such values do not fit.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html
- method: read 2026-12-24
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition in the data files whose field for the kind of comparison is longer than one byte.

### C4

- claim: The comparison stands in the top three bits of that byte: 0x00 equal, 0x20 not equal, 0x40 greater, 0x60 greater or equal, 0x80 less and 0xA0 less or equal.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [dialogue-condition-byte](../observations/dialogue-condition-byte.md)
- tried: rung 1: the values on the page do not fit into the field that it names; read this way they agree with the numbers of the script function
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A condition whose first byte is 0x40 and for which the script function returns another number than 2.

### C5

- claim: Further bits of the first byte: bit 0 joins the condition to the next one with OR, bit 1 makes it run on the target, and bit 2 says that the value is a global variable.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html
- method: read 2026-12-24; also read https://geckwiki.com/index.php?title=GetConditionFormOneInt&oldid=39699 (saved 2026-11-21); the second page names bits 0 and 2 alone
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition with bit 2 whose value is not the id of a global variable.

### C6

- claim: A condition says on whom its function runs: the subject (0), the target (1), a named reference (2), the combat target of the subject (3) or the linked reference (4).
- tag: documented
- source: https://geckwiki.com/index.php?title=GetConditionFormOneInt&oldid=39699
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition in the data files with a number above 4 in this field.

### C7

- claim: In a conversation with the player the subject is the one who speaks, and the target is the player.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition on the race of the subject that tests the player during a greeting.

### C8

- claim: In a list of conditions of a perk entry the first page runs on the owner of the perk. The meaning of the other pages depends on the entry point, for example the weapon or the target.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPerkModifier&oldid=29952
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetConditionFormThreeCount&oldid=39723 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition on the first page of an entry that tests the target of an attack.

**A list of conditions**

### C9

- claim: Conditions are joined with AND unless the first of the two carries the mark OR. A list holds when the whole holds.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html (read 2026-12-24), https://geckwiki.com/index.php?title=EvalConditionListFormOne&oldid=39708 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A list of two conditions without marks, of which one holds, and the line is said.

### C10

- claim: In a list that begins with an OR group, the group is one part and the rest is joined to it with AND. In the example of a tutorial the list A OR, B, C means that A or B has to hold, and C as well.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The list A OR, B, C, with A true and C false, that holds.

### C11

- claim: OR binds more tightly than AND in every position. The list A, B OR, C means that A has to hold, and B or C as well. An OR mark on the last condition of a list has no effect.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [dialogue-condition-groups](../observations/dialogue-condition-groups.md)
- tried: rung 1: the tutorial shows a list that begins with an OR group and none in which the group comes later
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The list A, B OR, C with A false and C true, and the line is said.

### C12

- claim: An empty list holds. A condition whose reference does not exist counts as a result of 0, and is then compared.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [dialogue-condition-groups](../observations/dialogue-condition-groups.md)
- tried: rung 1: no page speaks of an empty list; the tutorial says that a topic without conditions is shown almost always and to everyone
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: An empty list that does not hold, or a condition on a reference that does not exist, compared with 0, that does not hold.

### C13

- claim: Some conditions are evaluated again in every frame and others are not. By one of the two pages every frame is the usual case. No page says which lists are which.
- tag: documented
- source: https://geckwiki.com/index.php?title=ConditionPrint&oldid=27217
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CallFunctionCond&oldid=29587 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A count of evaluations over ten seconds that shows one evaluation in each frame for every kind of list.

### C14

- claim: A condition cannot compare two values with each other and cannot do arithmetic. A script works the result out beforehand and stores it in a variable that the condition reads.
- tag: documented
- source: https://geckwiki.com/index.php?title=How_to_conditionalize_dialogue_based_on_multiple_variables&oldid=4186
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Using_Complex_Conditions&oldid=34449 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition in the data files that reads two variables.

### C15

- claim: Script functions reach the lists of conditions in: recipes, idle animations, packages and lines of dialogue (one list each); actor effects and ingestibles (one for each effect); messages (one for each button); terminals (one for each menu entry); quests (one for the quest and one for each target of an objective); perks (one for the perk and up to three for each entry). The items of quest stages hold conditions as well, and so do more kinds of record.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetConditionFormOneCount&oldid=39698
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetConditionFormTwoCount&oldid=39709 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetConditionFormThreeCount&oldid=39723 (saved 2026-11-21), https://tes5edit.github.io/fopdoc/FalloutNV/Records/QUST.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A quest stage in the data files whose item has no place for conditions.

**Topics and lines**

### C16

- claim: A topic has a kind: topic (0), conversation (1), combat (2), persuasion (3), detection (4), service (5), miscellaneous (6) or radio (7). It has a priority, and two marks: rumors, and top level.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/DIAL.html
- method: read 2026-12-24; also read https://geckwiki.com/index.php?title=TopicGetType&oldid=31673 (saved 2026-11-21), https://geckwiki.com/index.php?title=TopicSetPriority&oldid=34526 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A topic in the data files with a kind above 7.

### C17

- claim: One topic can hold lines of several quests. Every line belongs to one quest and one topic.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html
- method: read 2026-12-24; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/DIAL.html (read 2026-12-24), https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line in the data files that names no quest.

### C18

- claim: Every actor opens a conversation with the player with the topic GREETING. Actors use HELLO among themselves. The conversation ends with a line marked Goodbye; when there is none, a line of the general topic GOODBYE is used.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=How_to_script_conversation_between_two_or_more_NPCs&oldid=34378 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A conversation with the player that opens with a line of another topic, without a script that asked for it.

### C19

- claim: A line is said only when its conditions hold.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line whose conditions do not hold and that is said.

### C20

- claim: The game keeps for a line whether it was said. A line with the mark Say Once for which this is set is not said again.
- tag: documented
- source: https://geckwiki.com/index.php?title=TopicInfoSetSaidOnce&oldid=40349
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line with this mark that the same actor says twice in one game.

### C21

- claim: This is one memory for each line, whoever says it, and it stays in the saved game.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [dialogue-line-choice](../observations/dialogue-line-choice.md)
- tried: rung 1: the page of the function names the line and no speaker; it says that a change by the function is not saved, and nothing on a change by the game itself
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A second actor who says the line after the first one has said it, or a line that is said again after a load.

### C22

- claim: Other marks of a line by their names: Goodbye (0x1), Random (0x2), Run Immediately (0x8), Info Refusal (0x10), Random End (0x20), Run For Rumors (0x40), Speech Challenge (0x80), Say Once A Day (0x100), Always Darken (0x200), Low Intelligence (0x1000) and High Intelligence (0x2000). Say Once is 0x4.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDialogueInfoFlags&oldid=40065
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html (read 2026-12-24); the pages give the names; only some of the marks are explained elsewhere
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line in the data files with the mark 0x1 after which the conversation goes on.

### C23

- claim: A line can name the choices that follow it. They are then what the player can answer. Without choices the player sees the list of top-level topics.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line with choices after which the player sees top-level topics as well.

### C24

- claim: A choice is shown only when one of its lines would be said, by the conditions of the line.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [dialogue-line-choice](../observations/dialogue-line-choice.md)
- tried: rung 1: a tutorial controls its own list of choices with the conditions of their lines; no page states the rule
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A choice in the list to which the actor has no answer.

### C25

- claim: The text of a choice is the prompt of the line, or the text of the topic when the prompt is empty.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetTopicPrompt&oldid=37559 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line with a prompt whose topic text is shown.

### C26

- claim: The priority of a topic orders the list of the player. In the editor a topic starts with the priority of the quest it is made in. In the record it is a 32-bit floating point number.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/DIAL.html (read 2026-12-24), https://geckwiki.com/index.php?title=SetDialogueTopicOrder&oldid=40968 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change of the priority of a topic that never changes its place in the list.

### C27

- claim: A mark Random joins a line to the lines after it, up to the one with Random End. When lines of several quests in one topic could be said, the lines of the quest with the highest priority are tested first, and within one quest the lines are tested in the order of the record. The first one that passes is said; a group of Random lines counts as one line, and one of those that pass is drawn.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [dialogue-line-choice](../observations/dialogue-line-choice.md)
- tried: rung 1: the tutorial says that the priority of a quest has to be high enough for its greeting to come up, and gives no rule; the page Quest Data Tab is not saved
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A greeting of a quest with a lower priority that is said although one with a higher priority would pass.

### C28

- claim: The conditions of a quest stand in front of every line of the quest: a line can be said only when they hold and the quest is running.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [dialogue-line-choice](../observations/dialogue-line-choice.md)
- tried: rung 1: the description of the record shows a list of conditions on the quest; no saved page says what it is used for
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A line of a quest whose conditions do not hold and that is said.

### C29

- claim: In one conversation between two actors the same topic is not used twice, unless the quest has the mark Allow Repeated Conversation Topics. For a conversation with the player the pages are silent.
- tag: documented
- source: https://geckwiki.com/index.php?title=How_to_script_conversation_between_two_or_more_NPCs&oldid=34378
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetQuestFlag&oldid=38689 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A conversation between two actors of a quest without the mark, in which a topic returns.

**Scripts and turns**

### C30

- claim: A line has two result scripts, one that runs when the line begins and one that runs when it ends. With the mark Run Immediately the script runs before the line is spoken.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html
- method: read 2026-12-24; also read https://geckwiki.com/index.php?title=How_to_script_conversation_between_two_or_more_NPCs&oldid=34378 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line without the mark whose end script has run before the line was over.

### C31

- claim: The next speaker is the target (0), the same actor (1) or either of the two (2). With the target the actors take turns.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html
- method: read 2026-12-24; also read https://geckwiki.com/index.php?title=How_to_script_conversation_between_two_or_more_NPCs&oldid=34378 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line with 0 after which the same actor goes on.

### C32

- claim: The responses of a line are said one after the other, in the order of their numbers. The editor allows 150 characters for each.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A line with three responses that are said in another order.

### C33

- claim: A line marked Speech Challenge has a difficulty from very easy (1) to very hard (5). When the challenge succeeds the actor answers with that line; when it fails, with a line of the topic SpeechChallengeFailure that is linked to it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Quest_and_Dialogue_Tutorial&oldid=34382
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/INFO.html (read 2026-12-24)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A failed challenge after which the actor says the line of the challenge.

### C34

- claim: A script can make an actor say a line of a topic with Say, or to somebody with SayTo. The function gives the length of the line in seconds, and the block SayToDone runs when the line is over.
- tag: documented
- source: https://geckwiki.com/index.php?title=How_to_script_conversation_between_two_or_more_NPCs&oldid=34378
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SayToDone&oldid=32860 (saved 2026-11-21), https://geckwiki.com/index.php?title=Three_Way_Conversation_Tutorial&oldid=35641 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A SayToDone block that runs while the line is still heard.

### C35

- claim: Two actors talk when one has a package that looks for the other, starting with HELLO, or when a script starts a conversation on any topic.
- tag: documented
- source: https://geckwiki.com/index.php?title=How_to_script_conversation_between_two_or_more_NPCs&oldid=34378
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-24
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A package that finds its target and never leads to a line, although a HELLO line passes.

**What no page says**

### C36

- claim: In the list of the player the topic with the highest priority comes first. Of two with one priority the one that the line names first comes first, and in the list of top-level topics the one with the lower form id.
- tag: hypothesis
- source: none
- method: not measured yet, and the request is not written yet: three choices with the priorities 10, 50 and 50, and the order in which they are shown
- tried: rung 1: the priority orders the list (C26); no page says which end comes first, nor how a tie is decided
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A choice with a lower priority that is shown above one with a higher priority.

### C37

- claim: When a line has choices and none of them can be said, the player sees the list of top-level topics, as if the line had none.
- tag: hypothesis
- source: none
- method: not measured yet, and the request is not written yet: a line with one choice whose only line has a condition that never holds, and a top-level topic beside it
- tried: rung 1: a line without choices leads to the top-level topics (C23), and a choice without a line is not shown (C24); no page puts the two together
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A conversation that ends, or an empty list, after such a line.

### C38

- claim: When no line of GREETING can be said, the conversation does not open.
- tag: hypothesis
- source: none
- method: not measured yet, and the request is not written yet: activate an actor whose every greeting has a condition that never holds
- tried: rung 1: the greeting opens every conversation (C18); no page says what happens without one
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A list of topics that is shown although nothing was said before it.

### C39

- claim: The conditions of a quest are asked for a line as those of the line are: the subject is the one who speaks, and the target is the player.
- tag: hypothesis
- source: none
- method: not measured yet, and the request is not written yet: a quest with a condition on the sex of the subject, and two actors of whom only one passes
- tried: rung 1: the conditions of the quest stand in front of every line (C28), and in a conversation the subject speaks (C7); no page says that the second holds for the first
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A line that both actors say, or neither, whatever the condition asks of the subject.

## Open questions

- Whether OR binds more tightly than AND everywhere, and what an empty list and a missing reference give (C11 and C12). Request: [dialogue-condition-groups](../observations/dialogue-condition-groups.md).
- Which bits of the first byte hold the comparison. Request: [dialogue-condition-byte](../observations/dialogue-condition-byte.md).
- Which lists are evaluated in every frame, and at which moments the others are.
- Which line of a topic is said when several could be (C27 and C28), whether a line said once is said once for everybody, and when a choice is shown (C24). Request: [dialogue-line-choice](../observations/dialogue-line-choice.md).
- Whether the conditions after the first one that fails are still evaluated. It matters for functions that change something.
- How the comparison treats two floating point numbers that are nearly equal. No saved page says it.
- What decides a speech challenge: the skill needed for each difficulty stands on no saved page.
- What the marks Low Intelligence and High Intelligence ask of the player: the pages give the names alone.
- Which end of the priorities comes first in the list of the player, how a tie is decided, and what counts for a topic with lines of several quests (C36).
- What happens when no greeting passes: whether the actor says nothing or the conversation does not open (C38).
- Whether Say Once A Day means 24 hours or the date of the calendar.
- On whom a condition runs when the bit for the target is set and the field on whom it runs names somebody else.
- What Info Refusal, Run For Rumors and Always Darken do beyond their names. The page Category:Dialogue is not saved.
