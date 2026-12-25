---
topic: noticing
system: actors
status: draft
---

# Noticing: sight, sound, light and sneaking

## Scope

Before a person can fight, flee or tell of a crime he has to notice somebody. This file says which number the game keeps for that, what goes into it, which settings touch it, and what a person does who has noticed somebody and lost him again. What he then does to the other is in [factions](factions.md). The numbers on the screen of the player are not described here.

## Sources

Pages read for this file. Each is cited by its live address; the saved copies are in the private archive
([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetDetectionValue | https://geckwiki.com/index.php?title=GetDetectionValue&oldid=29213 | 2026-11-21 |
| GECK Wiki, GetDetectedActors | https://geckwiki.com/index.php?title=GetDetectedActors&oldid=20860 | 2026-11-21 |
| GECK Wiki, GetDetectingActors | https://geckwiki.com/index.php?title=GetDetectingActors&oldid=21618 | 2026-11-21 |
| Nexus Mods, JIP LN NVSE Plugin, change log | https://www.nexusmods.com/newvegas/mods/58277?tab=logs | 2026-11-21 |
| GECK Wiki, GetPCDetectionState | https://geckwiki.com/index.php?title=GetPCDetectionState&oldid=35001 | 2026-11-21 |
| Fallout: New Vegas, manual of the publisher (PDF) | https://store.steampowered.com/manual/22380 | read 2026-12-25 |
| GECK Wiki, ForceActorDetectionValue | https://geckwiki.com/index.php?title=ForceActorDetectionValue&oldid=19476 | 2026-11-21 |
| GECK Wiki, GetThresholdedActorValue | https://geckwiki.com/index.php?title=GetThresholdedActorValue&oldid=30352 | 2026-11-21 |
| GECK Wiki, GetTargetDetectedLocation | https://geckwiki.com/index.php?title=GetTargetDetectedLocation&oldid=40077 | 2026-11-21 |
| GECK Wiki, GetActorLightAmount | https://geckwiki.com/index.php?title=GetActorLightAmount&oldid=31772 | 2026-11-21 |
| GECK Wiki, GetLightAmountAtPoint | https://geckwiki.com/index.php?title=GetLightAmountAtPoint&oldid=31879 | 2026-11-21 |
| Nexus Mods, lStewieAl's Tweaks, documentation tab | https://www.nexusmods.com/newvegas/mods/66347?tab=docs | 2026-11-21 |
| GECK Wiki, GetNthPerkEntryFunction | https://geckwiki.com/index.php?title=GetNthPerkEntryFunction&oldid=29914 | 2026-11-21 |
| GECK Wiki, Settings | https://geckwiki.com/index.php?title=Settings&oldid=34339 | 2026-11-21 |
| GECK Wiki, GetCreatureFootWeight | https://geckwiki.com/index.php?title=GetCreatureFootWeight&oldid=29583 | 2026-11-21 |
| GECK Wiki, GetWeaponDetectionSoundLevel | https://geckwiki.com/index.php?title=GetWeaponDetectionSoundLevel&oldid=20791 | 2026-11-21 |
| GECK Wiki, GetProjectileTraitNumeric | https://geckwiki.com/index.php?title=GetProjectileTraitNumeric&oldid=33513 | 2026-11-21 |
| GECK Wiki, Weapons | https://geckwiki.com/index.php?title=Weapons&oldid=41177 | 2026-11-21 |
| fopdoc, WEAP | https://tes5edit.github.io/fopdoc/FalloutNV/Records/WEAP.html | read 2026-12-25 |
| fopdoc, CREA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/CREA.html | read 2026-12-25 |
| GECK Wiki, IsActorInvisibleToPlayer | https://geckwiki.com/index.php?title=IsActorInvisibleToPlayer&oldid=34629 | 2026-11-21 |
| GECK Wiki, OnHit | https://geckwiki.com/index.php?title=OnHit&oldid=32832 | 2026-11-21 |
| GECK Wiki, GetHitExtendedFlag | https://geckwiki.com/index.php?title=GetHitExtendedFlag&oldid=36572 | 2026-11-21 |
| GECK Wiki, CreateDetectionSoundAt | https://geckwiki.com/index.php?title=CreateDetectionSoundAt&oldid=40909 | 2026-11-21 |
| GECK Wiki, CreateAnonymousDetectionSoundAt | https://geckwiki.com/index.php?title=CreateAnonymousDetectionSoundAt&oldid=40908 | 2026-11-21 |
| GECK Wiki, GetTargetInitialLocation | https://geckwiki.com/index.php?title=GetTargetInitialLocation&oldid=40078 | 2026-11-21 |
| GECK Wiki, GetTargetLastSeenLocation | https://geckwiki.com/index.php?title=GetTargetLastSeenLocation&oldid=40080 | 2026-11-21 |
| GECK Wiki, GetTargetLastFullyVisibleLocation | https://geckwiki.com/index.php?title=GetTargetLastFullyVisibleLocation&oldid=40079 | 2026-11-21 |
| GECK Wiki, ITR:OnCombatProcedure | https://geckwiki.com/index.php?title=ITR:OnCombatProcedure&oldid=40084 | 2026-11-21 |
| GECK Wiki, ITR:OnWitnessed | https://geckwiki.com/index.php?title=ITR:OnWitnessed&oldid=40977 | 2026-11-21 |

## What a first version needs

A first version in which people notice each other needs these claims, in this order:

| Step | Claims | Still a hypothesis in it |
| --- | --- | --- |
| Keep one value for each pair | C1, C6 | C6 |
| Work it out | C9, C11, C7, C8, C17, C18 | C17, C18 |
| Act on it | C19, C22, C24 | C24 |

C17 is only a shape. Until its request is answered, a first version can take sight in front of a person and a hearing distance for walking and running as two numbers of its own, marked as such, and keep them in one place. What can wait: light (C10), clothes (C12), sleep (C14), invisible people (C15), the state of the player on the screen (C3), and witnesses (C25). People who only stand, travel, patrol and wander need nothing of this file.

## Claims

**What the game keeps**

### C1

- claim: For a person who may notice and a person who may be noticed the game works out one whole number. Above 0 he has noticed the other, below 0 he has not, and the farther from 0 the clearer it is. The number goes one way: each of two people has a value of his own for the other. The page does not say what exactly 0 means.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDetectionValue&oldid=29213
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetDetectedActors&oldid=20860 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetDetectingActors&oldid=21618 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person with a value above 0 for another who is not in the list of those he has noticed.

### C2

- claim: Besides the value there is a level from 0 to 3, which can be asked for on its own. Tests by the authors of a script extender found that between two people only 0, not noticed, and 3, noticed, come up. The value is not cut to these two.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/58277?tab=logs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A level of 1 or 2 read for a person who looks at another person.

### C3

- claim: For the player there is one state for all who are around him: 0 hidden, when nobody has noticed him; 1 caution, when somebody searches for him; 2 noticed; 3 danger, when an enemy has noticed him. It holds also when he stands upright. After a shot it can lag behind by some frames.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPCDetectionState&oldid=35001
- method: read; page saved 2026-11-21; also read https://store.steampowered.com/manual/22380 (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The state 0 while an enemy shoots at the player.

### C4

- claim: When the one who may notice dies, his values stand still. When his cell is left behind they become -100.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDetectionValue&oldid=29213
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A dead person whose value for the player changes while the player walks by.

### C5

- claim: A script can set one number that all others get for a person, or a number that is added each time the value is worked out. So the value is worked out again and again, and the sum of its parts can be moved by a fixed amount.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForceActorDetectionValue&oldid=19476
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person set to -100 whom somebody notices.

### C6

- claim: The value of a pair is worked out several times a second for people in the loaded cells, spread over the frames, and only for pairs who are not too far apart. A value counts at once: there is no time during which somebody is about to notice.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-notice-timing](../observations/actor-notice-timing.md)
- tried: rung 1: no page gives an interval. The page Category:Detection is not saved.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person who notices the player only after the player has been in plain sight for two seconds.

**What counts for the value**

### C7

- claim: The Sneak skill of the one who may be noticed counts only while he crouches. The higher it is, the harder he is to notice. It counts at most at its limit, as other actor values do in this place ([actor-values](actor-values.md)).
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=GetThresholdedActorValue&oldid=30352 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A standing player with Sneak 100 who is noticed later than one with Sneak 0.

### C8

- claim: The Perception of the one who may notice counts: who has little of it notices less.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two people who differ in Perception alone and have the same value for the same player.

### C9

- claim: Who has no line of sight to the other is much less likely to notice him. He still can, by what he hears.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=GetTargetDetectedLocation&oldid=40077 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A running player behind a wall who is never noticed at any distance.

### C10

- claim: Who stands in the dark is harder to notice. The light on a person is a number from 0 for darkness to 100 for very bright light. For people it is worked out anew every 3 seconds.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=GetActorLightAmount&oldid=31772 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetLightAmountAtPoint&oldid=31879 (saved 2026-11-21), https://www.nexusmods.com/newvegas/mods/66347?tab=docs (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A player who steps out of the light of a lamp and whose light changes in the next frame.

### C11

- claim: Who does not move is hardest to notice, who runs easiest. A perk can take the running out of the sum.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=GetNthPerkEntryFunction&oldid=29914 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The same value for a person who runs and for one who stands, all else being the same.

### C12

- claim: Heavy clothes and armour make noise while one moves. The settings name the weight of the boots; a creature has a weight of its feet in its record instead.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=Settings&oldid=34339 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCreatureFootWeight&oldid=29583 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A player in heavy armour whose value stays the same when he takes it off while walking.

### C13

- claim: A weapon, a projectile and a creature each have a sound level: 0 loud, 1 normal, 2 silent. A silencer on the weapon makes it silent, a suppressor makes it normal.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponDetectionSoundLevel&oldid=20791
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetProjectileTraitNumeric&oldid=33513 (saved 2026-11-21), https://geckwiki.com/index.php?title=Weapons&oldid=41177 (saved 2026-11-21), https://tes5edit.github.io/fopdoc/FalloutNV/Records/WEAP.html (read 2026-12-25), https://tes5edit.github.io/fopdoc/FalloutNV/Records/CREA.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person who notices a shot from a silent weapon as far off as one from a loud weapon.

### C14

- claim: Somebody who sleeps notices less: the one who sneaks gets a bonus of fSneakSleepBonus.
- tag: documented
- source: https://geckwiki.com/index.php?title=Settings&oldid=34339
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A sleeping person with the same value for the player as when he is awake.

### C15

- claim: A person counts as invisible when Invisibility or Chameleon is above 0. The page says it of the compass of the player, where a perk can see through it, and not of how people notice each other.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsActorInvisibleToPlayer&oldid=34629
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An invisible person on the compass of a player without that perk.

### C16

- claim: These settings are known by name: a base value, factors for the skill, for light, for running and for sound without a line of sight, a greatest distance, the angle of view, a base and a factor for the weight of the boots, a number for the level, and the distance at which the explosion of a projectile is noticed. Their values stand on no saved page.
- tag: documented
- source: https://geckwiki.com/index.php?title=Settings&oldid=34339
- method: read; page saved 2026-11-21; the level is the setting iSneakLevelBonus, which [engine-bugs-open](../original-faults/engine-bugs-open.md) C10 says works the wrong way for a player of a higher level
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A setting among them that changes nothing when it is set to 0 and to 1,000.

### C17

- claim: The value is a sum round a base: a part for sight, from light, distance and movement, and 0 without a line of sight or outside of the angle of view; a part for sound, from movement, weight and the weapon; plus the Perception of the one, less the Sneak skill of the other if he crouches. Both parts fall with the distance. Beyond the greatest distance, which is longer outdoors, nobody is noticed whatever the rest of the sum gives.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-notice-parts](../observations/actor-notice-parts.md)
- tried: rung 1: the names of the settings and the list of the manual give the parts. No page gives the formula. [settings-hud-1](../tweaks/settings-hud-1.md) says that the distance has one setting and a factor for exteriors.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A value that rises when the distance grows, or a jump at the angle of view for a player who makes noise.

### C18

- claim: The angle of view is measured from the direction of the head or of the body, half to each side, and only sight depends on it.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-notice-parts](../observations/actor-notice-parts.md)
- tried: rung 1: the setting fDetectionViewCone is known by name; its page is not saved.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A silent player close behind the back of a person who is noticed as fast as in front of him.

**What follows**

### C19

- claim: A hit makes the one who is hit notice the attacker at once, whatever the value was before.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnHit&oldid=32832
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person hit from hiding who has not noticed the attacker when the block for the hit runs.

### C20

- claim: Who attacks somebody who has not noticed him does a sneak attack, which is always a critical hit. The numbers are in [hit-damage](../combat/hit-damage.md).
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=GetHitExtendedFlag&oldid=36572 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A hit on somebody who has not noticed the player, without the mark for a sneak attack.

### C21

- claim: A sound can be made at a place in two ways: as the sound of a person, and as one of nobody, which gives those within a radius in the loaded cells a place to search.
- tag: documented
- source: https://geckwiki.com/index.php?title=CreateDetectionSoundAt&oldid=40909
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=CreateAnonymousDetectionSoundAt&oldid=40908 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: People within the radius who do not turn to the place of such a sound.

### C22

- claim: For each target in a fight a person keeps four places: where he first noticed it, where he last saw any part of it, where he last saw all of it, and where he last heard it. The place last seen follows the target in every frame while it can be seen and stays when it is out of sight.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTargetInitialLocation&oldid=40078
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetTargetLastSeenLocation&oldid=40080 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetTargetLastFullyVisibleLocation&oldid=40079 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetTargetDetectedLocation&oldid=40077 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A place last seen that moves on with a target behind a wall.

### C23

- claim: Searching and looking at something strange are steps of a fight, as attacking, taking cover and running away are. Another page names fighting and searching side by side, so it is open whether somebody who searches counts as being in a fight.
- tag: documented
- source: https://geckwiki.com/index.php?title=ITR:OnCombatProcedure&oldid=40084
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetTargetLastSeenLocation&oldid=40080 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person who searches for the player without a step of a fight that says so.

### C24

- claim: Who loses a target goes to the place where he last saw or heard it, searches round it for some tens of seconds and gives up. Then the fight ends for him, he forgets the four places, and the choice of his task is made again.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-notice-timing](../observations/actor-notice-timing.md)
- tried: rung 1: the pages name the places and the step of searching, and no time.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person who goes back to his task at once when the player steps out of sight.

### C25

- claim: A witness of a crime comes with this value for the one who did it, at the moment of the crime ([factions](factions.md)).
- tag: documented
- source: https://geckwiki.com/index.php?title=ITR:OnWitnessed&oldid=40977
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A witness whose value for the one who did it is below 0.

## Open questions

- The formula and the values of the settings (C17, C18, C16). It is the one thing that keeps this from being built as the original has it. Request: [actor-notice-parts](../observations/actor-notice-parts.md).
- How often the value is worked out, and how long somebody searches (C6, C24). Request: [actor-notice-timing](../observations/actor-notice-timing.md).
- Whether the value of exactly 0 counts as noticed (C1). It is one of the numbers of [actor-notice-parts](../observations/actor-notice-parts.md).
- Whether an ally who has noticed somebody tells the others. [factions](factions.md) asks when somebody joins a fight.
- How a closed door, glass or a bush counts for the line of sight, and to which part of the body it is drawn. C22 shows only that a part of the body is enough to be seen. It is part of [actor-notice-parts](../observations/actor-notice-parts.md).
- How invisible people are noticed by others (C15).
- How far a sound of each of the three levels is heard (C13, C21). [settings-world-2](../tweaks/settings-world-2.md) C16 is an option that makes the explosion of a mine alert people, so in the original it seems to alert nobody.
- Two faults of the original touch this and need not be copied: people run from a player who is only searched for although no enemy is near (Nexus Mods, JohnnyGuitar NVSE, change log), and a companion who bumps into the sneaking player gives him away ([engine-bugs-tweaks-gameplay](../original-faults/engine-bugs-tweaks-gameplay.md) C31).
- Wanted pages of the GECK Wiki, none of them saved: Category:Detection, GetDetected, GetDetectionLevel, IsActorDetected, CreateDetectionEvent, FDetectionViewCone, FSneakSleepBonus and FSneakBootWeightBase. The pages of the Fallout Wiki on sneaking were not read, because that site does not allow automated readers.
