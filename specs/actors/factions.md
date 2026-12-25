---
topic: factions
system: actors
status: draft
---

# Factions: who is an enemy, who helps, and the reputation of the player

## Scope

Whom a person fights is decided by the factions of both, by what he is like, and by what was done to him. This file says how membership, ranks and relations are kept, which traits of a person count, what makes somebody hostile and how the reputation of the player is made up. Whether he has noticed the other at all is in [noticing](noticing.md), what a hit does is in [hit-damage](../combat/hit-damage.md), and owners of things are in [time-and-cell-reset](../world/time-and-cell-reset.md). How somebody fights is not described here.

## Sources

Pages read for this file. Each is cited by its live address; the saved copies are in the private archive
([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| fopdoc, FACT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html | read 2026-12-25 |
| fopdoc, NPC_ | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html | read 2026-12-25 |
| fopdoc, SNAM (CREA, NPC_) | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/SNAM%20(CREA,%20NPC_).html | read 2026-12-25 |
| fopdoc, ACBS | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html | read 2026-12-25 |
| GECK Wiki, GetBaseFactionRank | https://geckwiki.com/index.php?title=GetBaseFactionRank&oldid=21895 | 2026-11-21 |
| GECK Wiki, GetBaseRanks | https://geckwiki.com/index.php?title=GetBaseRanks&oldid=34305 | 2026-11-21 |
| GECK Wiki, GetFactionRankNames | https://geckwiki.com/index.php?title=GetFactionRankNames&oldid=34309 | 2026-11-21 |
| GECK Wiki, GetFactions | https://geckwiki.com/index.php?title=GetFactions&oldid=21878 | 2026-11-21 |
| GECK Wiki, GetBaseFactions | https://geckwiki.com/index.php?title=GetBaseFactions&oldid=28434 | 2026-11-21 |
| GECK Wiki, GetFactionFlags | https://geckwiki.com/index.php?title=GetFactionFlags&oldid=31850 | 2026-11-21 |
| fopdoc, CTDA | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html | read 2026-12-25 |
| fopdoc, XNAM (FACT, RACE) | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/XNAM%20(FACT,%20RACE).html | read 2026-12-25 |
| fopdoc, RACE | https://tes5edit.github.io/fopdoc/FalloutNV/Records/RACE.html | read 2026-12-25 |
| GECK Wiki, SetEnemyTemp | https://geckwiki.com/index.php?title=SetEnemyTemp&oldid=35316 | 2026-11-21 |
| GECK Wiki, SetAllyTemp | https://geckwiki.com/index.php?title=SetAllyTemp&oldid=31408 | 2026-11-21 |
| GECK Wiki, ShowOff:OnDispositionChange | https://geckwiki.com/index.php?title=ShowOff:OnDispositionChange&oldid=33104 | 2026-11-21 |
| GECK Wiki, GetNthPerkEntryFunction | https://geckwiki.com/index.php?title=GetNthPerkEntryFunction&oldid=29914 | 2026-11-21 |
| fopdoc, AIDT | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/AIDT.html | read 2026-12-25 |
| GECK Wiki, Stats List | https://geckwiki.com/index.php?title=Stats_List&oldid=35783 | 2026-11-21 |
| GECK Wiki, Settings | https://geckwiki.com/index.php?title=Settings&oldid=34339 | 2026-11-21 |
| fopdoc, PACK | https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html | read 2026-12-25 |
| Fallout: New Vegas, manual of the publisher (PDF) | https://store.steampowered.com/manual/22380 | read 2026-12-25 |
| GECK Wiki, ITR:OnWitnessed | https://geckwiki.com/index.php?title=ITR:OnWitnessed&oldid=40977 | 2026-11-21 |
| GECK Wiki, SendTrespassAlarmAlt | https://geckwiki.com/index.php?title=SendTrespassAlarmAlt&oldid=40608 | 2026-11-21 |
| GECK Wiki, ITR:OnSteal | https://geckwiki.com/index.php?title=ITR:OnSteal&oldid=40103 | 2026-11-21 |
| GECK Wiki, OnStartCombat | https://geckwiki.com/index.php?title=OnStartCombat&oldid=32841 | 2026-11-21 |
| GECK Wiki, OnCombatEnd | https://geckwiki.com/index.php?title=OnCombatEnd&oldid=32840 | 2026-11-21 |
| GECK Wiki, GetCombatTargets | https://geckwiki.com/index.php?title=GetCombatTargets&oldid=21038 | 2026-11-21 |
| GECK Wiki, GetCombatAllies | https://geckwiki.com/index.php?title=GetCombatAllies&oldid=20855 | 2026-11-21 |
| GECK Wiki, SetCombatDisabled | https://geckwiki.com/index.php?title=SetCombatDisabled&oldid=35487 | 2026-11-21 |
| fopdoc, REPU | https://tes5edit.github.io/fopdoc/FalloutNV/Records/REPU.html | read 2026-12-25 |
| GECK Wiki, GetFactionReputationType | https://geckwiki.com/index.php?title=GetFactionReputationType&oldid=31383 | 2026-11-21 |
| GECK Wiki, GetMapMarkerRep | https://geckwiki.com/index.php?title=GetMapMarkerRep&oldid=32184 | 2026-11-21 |
| Nexus Mods, lStewieAl's Tweaks, documentation tab | https://www.nexusmods.com/newvegas/mods/66347?tab=docs | 2026-11-21 |
| GECK Wiki, SetCustomReputationChangeIcon | https://geckwiki.com/index.php?title=SetCustomReputationChangeIcon&oldid=32337 | 2026-11-21 |

## What a first version needs

A first version in which people know friend from foe needs these claims, in this order:

| Step | Claims | Still a hypothesis in it |
| --- | --- | --- |
| Know the factions of a person | C1, C2, C4 | none |
| Judge one person by another | C7, C8, C9, C10 | C9, C10 |
| Begin a fight | C12, C13, C22 | C13 |
| Help somebody | C14, C15 | C15 |

A hypothesis here is also the choice for a first version: build it as it is written, in one place, until its request is answered. What can wait: crimes and witnesses (C18, C19, C20, C21), which need [noticing](noticing.md); the reputation (C25 to C29); running away (C16); disposition (C11), the aggro radius (C17) and uniforms (C30). A person who is not attacked and has the aggression 0 never fights, so a peaceful cell works with C2 alone.

## Claims

**Who belongs to what**

### C1

- claim: A faction is a record FACT with its relations to others, its marks, its ranks and at most one reputation.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A FACT record in the data files with two reputations.

### C2

- claim: The base record of a person or a creature lists any number of factions, each with a rank. A person made from a template takes the list of the template when the bit 0x4 of its template flags is set.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NPC_.html
- method: read 2026-12-25; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/SNAM%20(CREA,%20NPC_).html (read 2026-12-25), https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person with the bit who is in the factions of his own record.

### C3

- claim: A rank is a number with a title for men and one for women. Who is not a member has the rank -1. In New Vegas nearly all ranks are 0 and most factions name none. Ownership asks for a rank ([time-and-cell-reset](../world/time-and-cell-reset.md)).
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=GetBaseFactionRank&oldid=21895 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetBaseRanks&oldid=34305 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetFactionRankNames&oldid=34309 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person outside of a faction whose rank in it reads as 0.

### C4

- claim: The factions a person is in now are kept for each copy, apart from the list of the base record. Both can be read, and they can differ.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFactions&oldid=21878
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetBaseFactions&oldid=28434 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A copy that was taken out of a faction and takes all other copies of its base record with it.

### C5

- claim: The marks of a faction: hidden from the player (0x1), evil (0x2), special combat (0x4), and in a second byte crime is tracked (0x1) and its goods may be sold (0x2). No page says what evil and special combat do.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=GetFactionFlags&oldid=31850 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A faction with another bit set in the data files.

### C6

- claim: A faction also keeps what the player did to it, in the running game and not in the record: he was thrown out, he is an enemy, he attacked a member, he killed a member. Conditions can ask for each.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetFactionFlags&oldid=31850
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A killed member without a witness after which the mark for killing is still 0, or one after which it is set: the page does not say whether a witness is needed.

**How two factions stand to each other**

### C7

- claim: A relation names another faction, a number that the page calls a modifier, and how members react when there is a fight: 0 neutral, 1 enemy, 2 ally, 3 friend. A race has a list of the same kind.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/XNAM%20(FACT,%20RACE).html
- method: read 2026-12-25; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html (read 2026-12-25), https://tes5edit.github.io/fopdoc/FalloutNV/Records/RACE.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A relation in the data files with a reaction above 3.

### C8

- claim: A relation goes one way. The first faction can take the second for an enemy while the second is neutral, and one can be an ally where the other is only a friend. A script changes each way on its own.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetEnemyTemp&oldid=35316
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetAllyTemp&oldid=31408 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A relation written in one record that shows up in both directions.

### C9

- claim: Two factions without a relation are neutral to each other. Members of one faction are neutral too, unless the faction has a relation to itself.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-faction-several](../observations/actor-faction-several.md)
- tried: rung 1: no page says what holds when no relation is given. The page Faction is not saved.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two members of a faction without a relation to itself who help each other in a fight.

### C10

- claim: When two people are in several factions, all pairs are looked at, from the one who judges to the one who is judged. One enemy among them makes an enemy; else an ally makes an ally; else a friend a friend.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-faction-several](../observations/actor-faction-several.md)
- tried: rung 1: no page says it. The pages GetFactionRelation and GetFactionCombatReaction are not saved.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two people with an ally pair and an enemy pair between them who do not fight.

### C11

- claim: A person also has a disposition, a number that says how much he likes somebody. It starts from a number of 16 bits in his base record, changes while the game runs, and conditions and a perk can work on it.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=ShowOff:OnDispositionChange&oldid=33104 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNthPerkEntryFunction&oldid=29914 (saved 2026-11-21), https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A disposition that stays the same when the number in the base record is changed.

**What a person is like**

### C12

- claim: Each person has an aggression: 0 unaggressive, 1 aggressive, 2 very aggressive, 3 frenzied. It is an actor value, so it can change in the game. A person whose brain is at 0 becomes frenzied, and then attacks everybody without looking at factions ([actor-values](actor-values.md)).
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/AIDT.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=Stats_List&oldid=35783 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person whose aggression reads as another number than that of his record in a new game.

### C13

- claim: Who begins a fight follows from aggression and relation. With 0 nobody begins one. With 1 he attacks enemies, with 2 also those who are neutral, with 3 everybody. Allies and friends are attacked with 3 only. He must have noticed the other first ([noticing](noticing.md)).
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-faction-hostility](../observations/actor-faction-hostility.md)
- tried: rung 1: the pages give the names of the four degrees. The pages AI Data Tab and GetShouldAttack are not saved.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person with 1 who attacks somebody neutral who did nothing.

### C14

- claim: Each person has a number for helping others: 0 nobody, 1 allies, 2 friends and allies.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/AIDT.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person with 0 who joins the fight of an ally.

### C15

- claim: A person who helps joins as soon as he notices the fight. He takes the enemy of the one he helps as his own, also when that enemy is neutral to him.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-faction-hostility](../observations/actor-faction-hostility.md)
- tried: rung 1: the record page gives the three numbers and no more.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person with 1 who sees an ally being hit by a neutral person and goes on with his task.

### C16

- claim: Each person has a confidence from 0 cowardly over 1 cautious, 2 average and 3 brave to 4 foolhardy. By their names several settings compare it with the health and the strength of both sides to decide when he runs away. The rule stands on no saved page.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/AIDT.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=Settings&oldid=34339 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person with 4 who flees.

### C17

- claim: A person can have an aggro radius: a distance and a mark that switches it on. A mark of the task he runs decides whether he behaves by it ([tasks-of-a-person](tasks-of-a-person.md)).
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/AIDT.html
- method: read 2026-12-25; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/PACK.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person without the mark who warns somebody coming near.

**What makes somebody hostile**

### C18

- claim: A theft or a trespass makes only the victim hostile. At a theft that the owner sees she first tries to get the thing back, and attacks or runs for help when the thief keeps on or runs. What those do whom she calls the manual does not say. At a trespass, which is a locked door, container or computer opened before the eyes of the owner, he attacks at once.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A friend of the owner who attacks the thief after one theft.

### C19

- claim: An attack without a reason makes the victim and his friends hostile. It is an attack too when somebody hits back after he was attacked for a theft or a trespass. A killing makes those hostile who saw it and care about the victim.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Friends of the victim who stand by and do nothing after an attack that they saw.

### C20

- claim: The game counts five crimes: 0 theft, 1 picking a pocket, 2 trespass, 3 attack, 4 murder. Each person who sees one is a witness of his own, with the value at which he had noticed the one who did it. A trespass is looked for from time to time and not at every moment.
- tag: documented
- source: https://geckwiki.com/index.php?title=ITR:OnWitnessed&oldid=40977
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A crime with two people near of whom both noticed it and only one becomes a witness.

### C21

- claim: What was taken belongs to a person or to a faction. For an alarm about a trespass the game compares factions with that owner. The page does not say what the members of his faction then do.
- tag: documented
- source: https://geckwiki.com/index.php?title=SendTrespassAlarmAlt&oldid=40608
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ITR:OnSteal&oldid=40103 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An alarm about a door of a faction that is judged by the faction of somebody else.

### C22

- claim: A fight has a start and an end for each person who takes part, and a script is told of each once. While it lasts the game keeps for him a list of those he may attack and one of those on his side.
- tag: documented
- source: https://geckwiki.com/index.php?title=OnStartCombat&oldid=32841
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=OnCombatEnd&oldid=32840 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCombatTargets&oldid=21038 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCombatAllies&oldid=20855 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two starts for one person in one fight without an end between them.

### C23

- claim: Who puts his weapon away may end a fight that he did not want. It depends on how the other feels about him; the manual gives no rule.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An attacker who never stops for this, whatever he thinks of the player.

### C24

- claim: A script can take a single person out of all fights: he never begins or joins one and can still be attacked. This ends when a game is loaded.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetCombatDisabled&oldid=35487
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Such a person who hits back.

**The reputation of the player**

### C25

- claim: A reputation is a record REPU with a name, two pictures and one number. A faction names at most one, and several factions can name the same. A place on the map can name one as well.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/REPU.html
- method: read 2026-12-25; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/FACT.html (read 2026-12-25), https://geckwiki.com/index.php?title=GetFactionReputationType&oldid=31383 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetMapMarkerRep&oldid=32184 (saved 2026-11-21); that several factions name one follows from where the field is, no page says it
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A faction with two reputations.

### C26

- claim: A reputation has two parts, fame and infamy. They are kept apart and shown as a share of the highest value. Conditions can ask for the value, for the share and for the threshold.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/66347?tab=docs
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Fame that falls when infamy is added.

### C27

- claim: Help makes a reputation better and harm makes it worse. The player gets a title for how he stands with a faction. With a good one people talk and help more, and with a very bad one members may attack him on sight.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A faction whose members do nothing to a player with the worst title.

### C28

- claim: A change is shown in the corner of the screen, as a good or a bad one. When the title changes a box appears with one of four pictures.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetCustomReputationChangeIcon&oldid=32337
- method: read; page saved 2026-11-21; also read https://www.nexusmods.com/newvegas/mods/66347?tab=docs (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change of title without a box.

### C29

- claim: The number in the record is the highest value of both parts. Each part has steps at fixed shares of it, and the title is read from a table of the two steps. At the worst steps the faction gets the mark enemy of the player, and that is what makes its members attack.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-faction-reputation](../observations/actor-faction-reputation.md)
- tried: rung 1: the record page gives one number without a meaning. The pages Reputation and GetReputationThreshold are not saved.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A player with the worst title whose mark as an enemy is not set and who is attacked all the same.

### C30

- claim: Clothes of a faction on the player change how people take him: members of a faction that hates it may attack him for them. The manual gives no rule for when they do, and does not say whether the friends of that faction hold back.
- tag: documented
- source: https://store.steampowered.com/manual/22380
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Members of an opposing faction who do not react to its uniform.

## Open questions

- Who attacks whom at which aggression (C13, C15). This decides every fight. Request: [actor-faction-hostility](../observations/actor-faction-hostility.md).
- What two people are to each other who share or do not share factions (C9, C10), and whether the relations of races count as well (C7). Request: [actor-faction-several](../observations/actor-faction-several.md).
- Where the steps of fame and infamy are, and what makes a faction hostile to the player (C29). Request: [actor-faction-reputation](../observations/actor-faction-reputation.md).
- What the modifier of a relation does. Its place next to the reaction and the settings with Disp in their name let one think of the disposition. No first version needs it.
- When somebody runs away (C16), and what evil and special combat do (C5).
- What happens in a theft step by step: [theft-alarm-and-karma](../observations/theft-alarm-and-karma.md) asks for it already.
- How long a crime is remembered, and how far an alarm goes. The settings iCrimeAlarmRecDistance and fCrimeAlarmRespMult are known by name.
- What the clothes of a faction do to the relations of the player (C30), and who sees through them.
- Wanted pages of the GECK Wiki, none of them saved: Faction, Factions Tab, AI Data Tab, Reputation, GetReputationThreshold, AddReputation, SetAlly, SetEnemy, GetFactionRelation, GetFactionCombatReaction, GetShouldAttack, GetThreatRatio, SendAssaultAlarm, SendTrespassAlarm and ICrimeAlarmRecDistance. The pages of the Fallout Wiki on reputation were not read, because that site does not allow automated readers.
