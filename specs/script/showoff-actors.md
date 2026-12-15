---
topic: showoff-actors
system: script
status: draft
---

# ShowOff xNVSE script functions: actors, limbs, equipment masks, condition helpers, dialogue, explosions and radiation data

## Scope

The families of the ShowOff plugin in register order from its actor functions: base flags of actors, weapon jams, carry weight, killing hostiles, actor value damage, equipped item lists and masks, crippled limbs, night time, drinking placed water, topic response strings, explosion references and radiation extra data, and the handler for corner messages. The names of the plugin that earlier files cover are not repeated. Later families are in the next file.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, ActorHasBaseFlag | https://geckwiki.com/index.php?title=ActorHasBaseFlag | 2026-11-21 |
| GECK Wiki, ForceWeaponJamAnim | https://geckwiki.com/index.php?title=ForceWeaponJamAnim | 2026-11-21 |
| GECK Wiki, GetBaseEquippedWeight | https://geckwiki.com/index.php?title=GetBaseEquippedWeight | 2026-11-21 |
| GECK Wiki, GetCalculatedMaxCarryWeight | https://geckwiki.com/index.php?title=GetCalculatedMaxCarryWeight | 2026-11-21 |
| GECK Wiki, KillAllHostiles | https://geckwiki.com/index.php?title=KillAllHostiles | 2026-11-21 |
| GECK Wiki, IsActorAlt | https://geckwiki.com/index.php?title=IsActorAlt | 2026-11-21 |
| GECK Wiki, GetActorValueDamage | https://geckwiki.com/index.php?title=GetActorValueDamage | 2026-11-21 |
| GECK Wiki, GetEquippedItemRefs | https://geckwiki.com/index.php?title=GetEquippedItemRefs | 2026-11-21 |
| GECK Wiki, GetEquippedItemsAsBitMask | https://geckwiki.com/index.php?title=GetEquippedItemsAsBitMask | 2026-11-21 |
| GECK Wiki, GetCrippledLimbsAsBitMask | https://geckwiki.com/index.php?title=GetCrippledLimbsAsBitMask | 2026-11-21 |
| GECK Wiki, GetNumCrippledLimbs | https://geckwiki.com/index.php?title=GetNumCrippledLimbs | 2026-11-21 |
| GECK Wiki, IsLimbCrippled | https://geckwiki.com/index.php?title=IsLimbCrippled | 2026-11-21 |
| GECK Wiki, IsNight | https://geckwiki.com/index.php?title=IsNight | 2026-11-21 |
| GECK Wiki, PlayerIsDrinkingPlacedWater | https://geckwiki.com/index.php?title=PlayerIsDrinkingPlacedWater | 2026-11-21 |
| GECK Wiki, GetCellEncounterZone | https://geckwiki.com/index.php?title=GetCellEncounterZone | 2026-11-21 |
| GECK Wiki, GetZoneRespawns | https://geckwiki.com/index.php?title=GetZoneRespawns | 2026-11-21 |
| GECK Wiki, SayTo GetTopic | https://geckwiki.com/index.php?title=SayTo_GetTopic | 2026-11-21 |
| GECK Wiki, SayTo GetTopicInfo | https://geckwiki.com/index.php?title=SayTo_GetTopicInfo | 2026-11-21 |
| GECK Wiki, TopicInfoGetResponseStrings | https://geckwiki.com/index.php?title=TopicInfoGetResponseStrings | 2026-11-21 |
| GECK Wiki, TopicInfoSetResponseStrings | https://geckwiki.com/index.php?title=TopicInfoSetResponseStrings | 2026-11-21 |
| GECK Wiki, TopicInfoSetNthResponseString | https://geckwiki.com/index.php?title=TopicInfoSetNthResponseString | 2026-11-21 |
| GECK Wiki, GetExplosionRefRadius | https://geckwiki.com/index.php?title=GetExplosionRefRadius | 2026-11-21 |
| GECK Wiki, SetExplosionRefRadius | https://geckwiki.com/index.php?title=SetExplosionRefRadius | 2026-11-21 |
| GECK Wiki, GetExplosionRefSource | https://geckwiki.com/index.php?title=GetExplosionRefSource | 2026-11-21 |
| GECK Wiki, SetExplosionRefSource | https://geckwiki.com/index.php?title=SetExplosionRefSource | 2026-11-21 |
| GECK Wiki, GetRadiationExtraData | https://geckwiki.com/index.php?title=GetRadiationExtraData | 2026-11-21 |
| GECK Wiki, SetRadiationExtraData | https://geckwiki.com/index.php?title=SetRadiationExtraData | 2026-11-21 |
| GECK Wiki, SetShowOffOnCornerMessageEventHandler | https://geckwiki.com/index.php?title=SetShowOffOnCornerMessageEventHandler | 2026-11-21 |

## Claims

**Base flags, weapons and weight**

### C1

- claim: `ActorHasBaseFlag`, also `GetActorHasBaseFlag`, is called on an actor reference, added in plugin version 1.15, and takes flagIndex (integer, the bit number) and actor (a base form, optional). It returns 1 when that bit is set in the actor's base form flags; called with a reference and no base form it uses the reference's base form. The meaning of a bit differs between NPCs and creatures. It works in scripts and in conditions. The page says it exists because conditions cannot do bit arithmetic.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActorHasBaseFlag
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Bit 1 is set on an NPC that is not essential, or the function takes the bit as a mask value.

### C2

- claim: The page gives these bits. Both kinds: 1 essential, 3 respawn, 7 level multiplier of the player, 9 no low-level processing, 20 no VATS melee, 26 no knockdowns, 27 not pushable, 30 no rotate to head track. NPC only: 0 female, 2 has chargen face, 4 auto-calculated stats, 11 no blood spray, 12 no blood decal, 22 can be all races, 23 auto-calculated services. Creature only: 2 weapon and shield (queried by the page), 4 swims, 5 flies, 6 walks, 15 no head, 16 no right arm, 17 no left arm, 18 no combat in water, 19 no shadow, 21 allow dialogue with the player, 22 cannot open doors, 23 immobile, 24 tilt front and back, 25 tilt left and right, 28 allow pickpocket, 29 is a ghost, 31 invulnerable. All the other bits up to 31 are marked unknown.
- tag: documented
- source: https://geckwiki.com/index.php?title=ActorHasBaseFlag
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Bit 5 of a creature that does not fly is set, or bit 23 of an NPC with auto-calculated services is clear.

### C3

- claim: `ForceWeaponJamAnim`, short form `ForceJamAnim`, was added in version 1.17. Called on an actor, it tries to make the actor play the jam animation of the weapon it has drawn, and returns 1 if that worked and 0 if not. A weapon without a jam animation, such as the .357 revolver in an unmodified game, is left alone. The call cuts off whatever the actor's hands were animating: a reload under way is dropped and the jam animation takes its place.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForceWeaponJamAnim
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call during a reload leaves the reload running.

### C4

- claim: `GetBaseEquippedWeight` is called on an actor and takes minWeight (float, optional, default 0) and flagsMask (integer, optional). It returns a float, the sum of the base weights of the worn items, so weight changes caused by effects, such as the perk entry point for light items, are not included. Only items weighing at least minWeight are added. With a mask of 0, or none, all playable worn items are added; otherwise the mask selects equip slots and adds filters. An item occupying several slots is added once. It works in conditions. The mask has one bit per equip slot (bit 0 head, 1 hair, 2 upper body, 3 left hand, 4 right hand, 5 weapon, 6 Pip-Boy, 7 backpack, 8 necklace, 9 headband, 10 hat, 11 eyeglasses, 12 nose ring, 13 earrings, 14 mask, 15 choker, 16 mouth object, 17 to 19 body add-ons 1 to 3), and three filter bits above those: bit 20 excludes unplayable items, bit 21 quest items and bit 22 items with no slot.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseEquippedWeight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A two-slot item adds its weight twice.

### C5

- claim: `GetCalculatedMaxCarryWeight` returns the actor's current maximum carry weight as a float, including the perk entry point that changes it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCalculatedMaxCarryWeight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A perk that raises carry weight does not change the result.

### C6

- claim: `KillAllHostiles` (version 1.60) takes Killer (a reference) and kills every hostile enemy in range, as a version of the plain kill-all-actors command. As with the plain kill command essential actors are only made unconscious. The page calls it a function for extreme caution.
- tag: documented
- source: https://geckwiki.com/index.php?title=KillAllHostiles
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An essential hostile actor dies for good.

**Actor state and values**

### C7

- claim: `IsActorAlt` (version 1.40) takes baseForm, which is optional, and returns 1 if that base form, or the reference it is called on when none is given, is an actor of either kind, creature or NPC. Its single difference from the plain `IsActor` is that a base form can be passed.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsActorAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 0 for the base form of an NPC.

### C8

- claim: `GetActorValueDamage`, short form `GetAVDamage` (version 1.25), takes actorValue and returns how much damage that value has suffered, as a positive float, although the game stores such damage as a negative adjustment. It works in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetActorValueDamage
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result for a damaged health value is negative.

**Equipment lists and masks**

### C9

- claim: `GetEquippedItemRefs` (version 1.25) is called on an actor and takes filterFlags (integer, optional). It returns an array of inventory references to the worn items. With no argument the array covers the worn items that are playable. The mask has the same bits as in `GetBaseEquippedWeight`, and an item that fills several slots shows up once.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedItemRefs
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A two-slot item appears twice in the array.

### C10

- claim: `GetEquippedItemsAsBitMask`, also `GetOccupiedEquipSlots`, returns a mask of the equip slots that hold something, with one bit per slot as for the lists above, 1 for the head up to 524288 for the third body add-on. An item that fills several slots sets all of them. Unplayable items are counted. When called from the console the value is printed in hexadecimal.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetEquippedItemsAsBitMask
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An unplayable Pip-Boy does not set bit 6.

**Limbs**

### C11

- claim: `GetCrippledLimbsAsBitMask`, `GetNumCrippledLimbs` and `IsLimbCrippled` are called on an actor and take an optional healthThreshold (integer). By default a limb counts as crippled when the actor value for its condition is 0 or lower; the threshold raises that bar. The page does not state the unit of the threshold; its example with 50 reads it as a percentage of health. `GetCrippledLimbsAsBitMask` returns a mask: 1 head, 2 torso, 4 left arm, 8 right arm, 16 left leg, 32 right leg, 64 brain. `GetNumCrippledLimbs` returns the count as an integer. `IsLimbCrippled` takes LimbIndex (-1, or none, for any limb; 0 head, 1 torso, 2 left arm, 3 right arm, 4 left leg, 5 right leg, 6 brain) and returns 1 if that limb, or any limb when no index is given, is crippled.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCrippledLimbsAsBitMask
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNumCrippledLimbs (saved 2026-11-21), https://geckwiki.com/index.php?title=IsLimbCrippled (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: With a head crippled, `IsLimbCrippled` with index -1 returns 0.

**Time and water**

### C12

- claim: `IsNight`, also `BloodyTears`, takes climate (a base form, optional) and returns 1 when it is night according to the day and night cycle of the climate in force, or of the climate passed in. That cycle follows the climate's sunrise and sunset begin and end times. The game also keeps a night global, but a script with fixed hours drives it, so it does not follow the climate; vanilla weather selection nevertheless leans on that global to pick between day and night weather. What `IsNight` reports is what decides whether the night-vision scope effect turns on. It works in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsNight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: In a climate with late sunrise the function reports day while the night global says night, with no contradiction in either.

### C13

- claim: `PlayerIsDrinkingPlacedWater` returns whether the player is drinking from placed water now.
- tag: documented
- source: https://geckwiki.com/index.php?title=PlayerIsDrinkingPlacedWater
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 1 while the player drinks from a bottle.

**Cells, zones, dialogue**

### C14

- claim: `GetCellEncounterZone`, short form `GetCellZone` (version 1.35), returns the encounter zone of a cell as a base form. The page is not consistent about how the cell is named: its syntax line shows no parameter, while its description speaks of a specified cell and its example passes a cell after the function name. `GetZoneRespawns` (version 1.35) takes encounterZone and returns its respawn value as a boolean.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCellEncounterZone
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetZoneRespawns (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The call with a cell as argument is refused, or it returns the zone of the worldspace instead of the cell's.

### C15

- claim: `SayTo_GetTopic` and `SayTo_GetTopicInfo` (version 1.35) are called on an actor that was given a topic to say by the plain say-to command and return the topic and the topic info it is set to say.
- tag: documented
- source: https://geckwiki.com/index.php?title=SayTo_GetTopic
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SayTo_GetTopicInfo (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: They return 0 for an actor that has been told to say a topic.

### C16

- claim: `TopicInfoGetResponseStrings` (version 1.30) takes TopicInfo and returns an array of its response strings; each element is one segment of the response, as the editor lets a response be cut into segments that each have their own emotion and voice line. `TopicInfoSetResponseStrings` (1.30) takes TopicInfo and an array of strings and overwrites the response strings, element n replacing segment n. `TopicInfoSetNthResponseString` (1.31) takes TopicInfo, responseIndex and newString and overwrites a single segment. The last two return 1 on success.
- tag: documented
- source: https://geckwiki.com/index.php?title=TopicInfoGetResponseStrings
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=TopicInfoSetResponseStrings (saved 2026-11-21), https://geckwiki.com/index.php?title=TopicInfoSetNthResponseString (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The array of the getter has one element for a response of three parts.

**Explosions**

### C17

- claim: `GetExplosionRefRadius`, `SetExplosionRefRadius` and the two source functions work on a live explosion reference, the kind `GetHitProjectile` can hand out, and were added in version 1.25. `GetExplosionRefRadius` returns the radius, which sets the area the explosion affects. A perk entry point that adjusts explosion radius feeds into it, so the value can deviate from the radius of the base explosion. `SetExplosionRefRadius` takes newRadius and returns 1 on success.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetExplosionRefRadius
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetExplosionRefRadius (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A perk that increases explosion radius does not change the value read.

### C18

- claim: `GetExplosionRefSource` returns the actor reference recorded as having set the explosion off. That record decides blame: an actor caught in the blast treats the source as the one who attacked it. `SetExplosionRefSource` takes newSource, an actor reference, and returns 1 on success. Per its notes, the new source is the one that victims turn on, and if it is the player, the player earns experience for kills the explosion causes.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetExplosionRefSource
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetExplosionRefSource (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The player gets no experience for a kill by an explosion that the player is set as source of.

**Radiation data and the corner message handler**

### C19

- claim: `GetRadiationExtraData` returns, as a float, the radiation value stored on a reference, or 0 if the reference has none. The page names radiation markers as the main users of the value: for a marker it is the rate at which someone inside the marker's radius takes on rads. `SetRadiationExtraData` takes newVal, creates the value when the reference lacks it, returns 1 on success, and the change is saved with the game.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRadiationExtraData
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetRadiationExtraData (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The value set is gone after saving and loading.

### C20

- claim: `SetShowOffOnCornerMessageEventHandler` (version 1.25) adds or removes a user-defined function as a handler that runs whenever a corner message enters the message queue, for instance through `MessageExAlt`; that can be earlier than the moment it appears on screen. The handler receives five arguments: the text, an icon type (for preset icon paths, otherwise 0), the icon path, the sound path (typically empty) and the display duration. A string that is empty arrives as the text `<void>`. In contrast to the plugin's queue event, this one also fires for a message the game throws out at once, for example a second karma-loss message while one is already on screen.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetShowOffOnCornerMessageEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler is not called for a dropped duplicate message.

**Compatibility notes**

### C21

- claim: The pages number the equip slots as bits 0 to 19 and put three filter bits, 20 to 22, above them; scripts of mods write them as masks. Design note of this project, not a statement of the pages: a rebuild keeps both numberings and holds the masks in at least 32 bits.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseEquippedWeight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page gives a mask bit above 22.

## Open questions

- What the NPC and creature flags marked unknown on the page of `ActorHasBaseFlag` stand for; the page does not know either.
- What `GetCrippledLimbsAsBitMask` and its relatives use as the default health threshold when the argument is left out.
- What the icon type argument of the corner message handler means beyond what the page says.
- Whether `KillAllHostiles` counts a hostile actor that is not in a loaded cell, and the range it uses.
- The opcodes of these functions. The reference pages state none.
