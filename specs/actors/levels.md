---
topic: levels
system: actors
status: draft
---

# The level of a character and the experience that raises it

## Scope

What the simulation keeps of the level and the experience of a character, which settings of the plugins say how much experience a level needs and what the highest level is, and what gives experience. The numbers of Fallout 3 and of New Vegas and the perks of a level are in [levels-and-perks](../fallout3/levels-and-perks.md). What the screens show of a level is in [character](../menus/character.md) and [wrist-computer](../menus/wrist-computer.md). No page was opened for this file; every claim names what it builds on. That a command takes the level until a screen for it exists is a choice of this engine (ticket 794), not a claim about the game.

## Claims

### C1

- claim: The settings iXPBase and iXPBumpBase hold how much experience a level needs, and the setting iMaxCharacterLevel holds the highest level of a character.
- tag: documented
- source: https://geckwiki.com/index.php?title=Settings&oldid=34339
- method: read; page saved 2026-11-21, cited for these names in the table under Data or program of [levels-and-perks](../fallout3/levels-and-perks.md), at its C1 to C3; no page was opened for this file
- tried: rung 1
- date: 2027-01-02
- by: porter
- confidence: medium
- falsified-by: A plugin whose setting with one of these names changes nothing of what it names.

### C2

- claim: The experience that raises a character from a level to the next is iXPBase plus iXPBumpBase for each level already reached beyond the first, so each step is iXPBumpBase larger than the one before.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [level-experience-curve](../observations/level-experience-curve.md)
- tried: rung 1: the page on settings names the two settings and gives no numbers and no rule for how they combine, as [levels-and-perks](../fallout3/levels-and-perks.md) records. The numbers documented there for Fallout 3 at C1 (200 in all for level 2, and each step 150 larger than the one before) fit this rule with iXPBase 200 and iXPBumpBase 150. The rule that the method of C1 there records (75 times the square of the level, less 25 times the level, less 50) is the same curve: both give the step from level L as 150 L + 50. rung 2: the request fallout3-setting-records reads the numbers that the files hold.
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: The files hold other numbers for the two settings, or a character needs another amount at a level than the rule gives.

### C3

- claim: A new character begins at level 1 with no experience.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [level-experience-curve](../observations/level-experience-curve.md)
- tried: rung 1: no page that was read says the beginning in so many words; the counts of [levels-and-perks](../fallout3/levels-and-perks.md) at C1 begin at level 2 with 200 experience in all, which counts from nothing at level 1.
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: A new character of the unchanged game begins at another level or with experience already.

### C4

- claim: No page that was read says what becomes of experience given to a character that is at the highest level. The setting `iMaxCharacterLevel` alone is not that level: each add-on raises it by a built-in 5 ([levels-and-perks](../fallout3/levels-and-perks.md) C3, [settings-misc](../tweaks/settings-misc.md) C5). Until the request answers, the simulation counts the experience there and takes no level from it.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [level-experience-curve](../observations/level-experience-curve.md)
- tried: rung 1: no page that was read says it; [levels-and-perks](../fallout3/levels-and-perks.md) names the highest level and not what happens there.
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: The unchanged game throws away experience given at the highest level, or raises the level once more.

### C5

- claim: Kills, discovered locations, a reward by command, speech challenges, hacking, lockpicking and disarming mines give experience and a message.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21, as recorded in [settings-hud-1](../tweaks/settings-hud-1.md) C5, which names the sources that its keys pick, among them bRewardXPCommand for the reward by command; that the games have the script functions RewardXP, GetLevel and GetXPForNextLevel is recorded in [game-function-numbers](../observations/game-function-numbers.md), which counts the calls of each in the compiled scripts of both games; no page was opened for this file
- tried: rung 1
- date: 2027-01-02
- by: porter
- confidence: medium
- falsified-by: One of the named sources gives no experience in the unchanged game, or the reward by command gives none.

## Open questions

- How much experience a level needs in each game and what the settings hold: request level-experience-curve, and fallout3-setting-records for the numbers in the files.
- What becomes of experience given at the highest level: request level-experience-curve.
- How much a kill, a discovered location, a quest, a talk, a lock or a computer gives: no request yet; the catalogue counts them by name.
