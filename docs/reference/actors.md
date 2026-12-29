# Actors, their values, perks, factions, AI, page 1 of 2

page 1, [page 2](actors-2.md)

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### AddPerk

Not described yet: known from the calls in the scripts of the games.

- **Name:** `addPerk` in Luau, `add_perk` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number`: `int`. It may be left out
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetAltPerkRank))

### AddScriptPackage

Not described yet: known from the calls in the scripts of the games.

- **Name:** `addScriptPackage` in Luau, `add_script_package` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=AddPackageAt))

### AddSpell

Not described yet: known from the calls in the scripts of the games.

- **Name:** `addSpell` in Luau, `add_spell` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=AddSpellNS))

### AddToFaction

Not described yet: known from the calls in the scripts of the games.

- **Name:** `addToFaction` in Luau, `add_to_faction` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=Adding_items_to_vendors))

### AttachAshPile

Not described yet: known from the calls in the scripts of the games.

- **Name:** `attachAshPile` in Luau, `attach_ash_pile` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=AttachAshPileEx))

### CreateDetectionEvent

Not described yet: known from the calls in the scripts of the games.

- **Name:** `createDetectionEvent` in Luau, `create_detection_event` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetDetectionValue))

### DamageActorValue

Not described yet: known from the calls in the scripts of the games.

- **Name:** `damageActorValue` in Luau, `damage_actor_value` in Python, Ruby and Rust
- **Other old names:** `DamageAV`
- **Parameters:**
  - `actor_value` (`actorValue` in Luau): `text`
  - `number`: `float`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetActorValueDamage))

### DisablePlayerControlsAlt

Disables controls of the player for the calling mod, chosen by seven flags. The request is not kept in the save and ends when a save is loaded. Added in version 6.3.2.

- **Name:** `disablePlayerControlsAlt` in Luau, `disable_player_controls_alt` in Python, Ruby and Rust
- **Parameters:**
  - `MovementFlag` (`movementFlag` in Luau, `movement_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `PipboyFlag` (`pipboyFlag` in Luau, `pipboy_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `FightingFlag` (`fightingFlag` in Luau, `fighting_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `POVFlag` (`povFlag` in Luau, `pov_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `LookingFlag` (`lookingFlag` in Luau, `looking_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `RolloverTextFlag` (`rolloverTextFlag` in Luau, `rollover_text_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `SneakingFlag` (`sneakingFlag` in Luau, `sneaking_flag` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** `input.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=DisablePlayerControlsAlt))

### EnablePlayerControlsAlt

Takes back the request of the calling mod to disable the named controls; without arguments it names all of them. Added in version 6.3.2.

- **Name:** `enablePlayerControlsAlt` in Luau, `enable_player_controls_alt` in Python, Ruby and Rust
- **Parameters:**
  - `MovementFlag` (`movementFlag` in Luau, `movement_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `PipboyFlag` (`pipboyFlag` in Luau, `pipboy_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `FightingFlag` (`fightingFlag` in Luau, `fighting_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `POVFlag` (`povFlag` in Luau, `pov_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `LookingFlag` (`lookingFlag` in Luau, `looking_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `RolloverTextFlag` (`rolloverTextFlag` in Luau, `rollover_text_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `SneakingFlag` (`sneakingFlag` in Luau, `sneaking_flag` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** `input.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=EnablePlayerControlsAlt))

### EvaluatePackage

Not described yet: known from the calls in the scripts of the games.

- **Name:** `evaluatePackage` in Luau, `evaluate_package` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=RemoveAllPackages))

### ForceActorValue

Not described yet: known from the calls in the scripts of the games.

- **Name:** `forceActorValue` in Luau, `force_actor_value` in Python, Ruby and Rust
- **Other old names:** `ForceAV`
- **Parameters:**
  - `actor_value` (`actorValue` in Luau): `text`
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=UnforceAV))

### ForceFlee

Not described yet: known from the calls in the scripts of the games.

- **Name:** `forceFlee` in Luau, `force_flee` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`. It may be left out
  - `form_2` (`form2` in Luau): `form`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=IsFleeing))

### GetActorFactionPlayerEnemy

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getActorFactionPlayerEnemy` in Luau, `get_actor_faction_player_enemy` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetActorValue

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getActorValue` in Luau, `get_actor_value` in Python, Ruby and Rust
- **Other old names:** `GetAV`
- **Parameters:**
  - `actor_value` (`actorValue` in Luau): `text`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ActorValueToString))

### GetAlarmed

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getAlarmed` in Luau, `get_alarmed` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetAltPerkRank

Called on the player only. Returns the rank of a perk among the perks that the companions of the player get. It returns -1 when the perk or the calling reference is empty.

- **Name:** `getAltPerkRank` in Luau, `get_alt_perk_rank` in Python, Ruby and Rust
- **Called on:** the player (`player`)
- **Parameters:**
  - `Target` (`target` in every language): `form`, a perk (`perk`)
- **Returns:** `int`
- **Permission:** `actors.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetAltPerkRank))

### GetBaseActorValue

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getBaseActorValue` in Luau, `get_base_actor_value` in Python, Ruby and Rust
- **Parameters:**
  - `actor_value` (`actorValue` in Luau): `text`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetBaseActorValue))

### GetCauseofDeath

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getCauseofDeath` in Luau, `get_causeof_death` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetChallengeCompleted

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getChallengeCompleted` in Luau, `get_challenge_completed` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetChallengeProgress))

### GetCombatTarget

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getCombatTarget` in Luau, `get_combat_target` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetCombatTargets))

### GetCurrentAIPackage

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getCurrentAIPackage` in Luau, `get_current_ai_package` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetInterruptPackage))

### GetCurrentAIProcedure

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getCurrentAIProcedure` in Luau, `get_current_ai_procedure` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetCurrentHealth

Called on a reference. Returns its current condition. It is meant for items and for objects that can be destroyed, not for actors.

- **Name:** `getCurrentHealth` in Luau, `get_current_health` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:** none
- **Returns:** `float`
- **Permission:** `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetCurrentHealth))

### GetDead

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getDead` in Luau, `get_dead` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetDetectionValue))

### GetDeadCount

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getDeadCount` in Luau, `get_dead_count` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetDetected

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getDetected` in Luau, `get_detected` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetDetectionValue))

### GetEquippedItemRef

Called on an actor. Returns the inventory reference of the item worn in an equipment slot, 0 to 19.

- **Name:** `getEquippedItemRef` in Luau, `get_equipped_item_ref` in Python, Ruby and Rust
- **Called on:** somebody in the world (`actor`)
- **Parameters:**
  - `equipSlotID` (`equip_slot_id` in Python, Ruby and Rust): `int`
- **Returns:** `form`
- **Permission:** `actors.read` and `inventory.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetEquippedItemRef))

### GetFactionRelation

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getFactionRelation` in Luau, `get_faction_relation` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetFriendHit

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getFriendHit` in Luau, `get_friend_hit` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetHealthPercentage

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getHealthPercentage` in Luau, `get_health_percentage` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetHitLocation

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getHitLocation` in Luau, `get_hit_location` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetHitLocationLingering))

### GetIgnoreCrime

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getIgnoreCrime` in Luau, `get_ignore_crime` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetInFaction

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getInFaction` in Luau, `get_in_faction` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetFactions))

### GetIsAlerted

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getIsAlerted` in Luau, `get_is_alerted` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetIsCreature

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getIsCreature` in Luau, `get_is_creature` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=IsActorAlt))

### GetIsCreatureType

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getIsCreatureType` in Luau, `get_is_creature_type` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetCreatureTurningSpeed))

### GetIsCurrentPackage

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getIsCurrentPackage` in Luau, `get_is_current_package` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetInterruptPackage))

### GetIsGhost

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getIsGhost` in Luau, `get_is_ghost` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=CastImmediate))

### GetIsSex

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getIsSex` in Luau, `get_is_sex` in Python, Ruby and Rust
- **Parameters:**
  - `sex`: `text`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetConditionFormOneFloat))

### GetKiller

Called on an actor. Returns the actor that killed it, when there is one.

- **Name:** `getKiller` in Luau, `get_killer` in Python, Ruby and Rust
- **Called on:** somebody in the world (`actor`)
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `actors.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetKiller))

### GetKillingBlowLimb

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getKillingBlowLimb` in Luau, `get_killing_blow_limb` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetKnockedState

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getKnockedState` in Luau, `get_knocked_state` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetLastPlayerAction

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getLastPlayerAction` in Luau, `get_last_player_action` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetLevel

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getLevel` in Luau, `get_level` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetLifeState

Called on an actor. Returns its life state as a number: 0 alive, 1 dying, 2 dead, 3 unconscious, 4 reanimated, 5 restrained, 6 unconscious and essential.

- **Name:** `getLifeState` in Luau, `get_life_state` in Python, Ruby and Rust
- **Called on:** somebody in the world (`actor`)
- **Parameters:** none
- **Returns:** `int`
- **Permission:** `actors.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=GetLifeState))

### GetPCEnemyofFaction

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getPCEnemyofFaction` in Luau, `get_pc_enemyof_faction` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetPCIsRace

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getPCIsRace` in Luau, `get_pc_is_race` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetPCIsSex

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getPCIsSex` in Luau, `get_pc_is_sex` in Python, Ruby and Rust
- **Parameters:**
  - `sex`: `text`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetPCMiscStat

Returns one of the statistics the game counts for the player, chosen by its name.

- **Name:** `getPCMiscStat` in Luau, `get_pc_misc_stat` in Python, Ruby and Rust
- **Parameters:**
  - `miscStat` (`misc_stat` in Python, Ruby and Rust): `text`
- **Returns:** `int`
- **Permission:** `actors.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetPCMiscStat))

### GetPerkRank

Called on the player only. Returns the rank of a perk, counted from 1, or 0 without the perk. It returns -1 when the perk or the calling reference is empty.

- **Name:** `getPerkRank` in Luau, `get_perk_rank` in Python, Ruby and Rust
- **Called on:** the player (`player`)
- **Parameters:**
  - `Target` (`target` in every language): `form`, a perk (`perk`)
- **Returns:** `int`
- **Permission:** `actors.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetPerkRank))

### GetPermanentActorValue

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getPermanentActorValue` in Luau, `get_permanent_actor_value` in Python, Ruby and Rust
- **Parameters:**
  - `actor_value` (`actorValue` in Luau): `text`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=UnforceAV))

### GetPlayerControlsDisabled

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getPlayerControlsDisabled` in Luau, `get_player_controls_disabled` in Python, Ruby and Rust
- **Parameters:**
  - `unknown`: `any`. It may be left out
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ToggleVanityWheel))

### GetPlayerControlsDisabledAlt

Returns 1 when at least one of the named controls of the player is disabled. Added in version 6.3.2.

- **Name:** `getPlayerControlsDisabledAlt` in Luau, `get_player_controls_disabled_alt` in Python, Ruby and Rust
- **Parameters:**
  - `disabledHow` (`disabled_how` in Python, Ruby and Rust): `int`. It may be left out
  - `MovementFlag` (`movementFlag` in Luau, `movement_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `PipboyFlag` (`pipboyFlag` in Luau, `pipboy_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `FightingFlag` (`fightingFlag` in Luau, `fighting_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `POVFlag` (`povFlag` in Luau, `pov_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `LookingFlag` (`lookingFlag` in Luau, `looking_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `RolloverTextFlag` (`rolloverTextFlag` in Luau, `rollover_text_flag` in Python, Ruby and Rust): `int`. It may be left out
  - `SneakingFlag` (`sneakingFlag` in Luau, `sneaking_flag` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** `input.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetPlayerControlsDisabledAlt))

### GetPlayerTeammate

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getPlayerTeammate` in Luau, `get_player_teammate` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ToggleTeammateKillable))

### GetRace

Returns the race of a character: of the given form, or of the actor the function is called on.

- **Name:** `getRace` in Luau, `get_race` in Python, Ruby and Rust
- **Called on:** somebody in the world (`actor`), or on nothing when `Actor` is given
- **Parameters:**
  - `Actor` (`actor` in every language): `form`, the base form of a person (`npc`). It may be left out
- **Returns:** `form`
- **Permission:** `actors.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetRace))

### GetReputation

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getReputation` in Luau, `get_reputation` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number`: `int`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetReputationThreshold

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getReputationThreshold` in Luau, `get_reputation_threshold` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number`: `int`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetRestrained

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getRestrained` in Luau, `get_restrained` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetShouldAttack

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getShouldAttack` in Luau, `get_should_attack` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetSitting

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getSitting` in Luau, `get_sitting` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetSleeping

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getSleeping` in Luau, `get_sleeping` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetUnconscious

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getUnconscious` in Luau, `get_unconscious` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetVATSMode

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getVATSMode` in Luau, `get_vats_mode` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=IsInKillCam))

### GetXPForNextLevel

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getXPForNextLevel` in Luau, `get_xp_for_next_level` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=RewardXPExact))

### HasBeenEaten

Not described yet: known from the calls in the scripts of the games.

- **Name:** `hasBeenEaten` in Luau, `has_been_eaten` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=DonnerReedKuruParty))

### HasPerk

Not described yet: known from the calls in the scripts of the games.

- **Name:** `hasPerk` in Luau, `has_perk` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetAltPerkRank))

### IsActor

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isActor` in Luau, `is_actor` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=IsActorAlt))

### IsAnimPlaying

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isAnimPlaying` in Luau, `is_anim_playing` in Python, Ruby and Rust
- **Parameters:**
  - `animation_group` (`animationGroup` in Luau): `text`. It may be left out
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=IsAnimPlayingAlt))

### IsChild

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isChild` in Luau, `is_child` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsCombatTarget

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isCombatTarget` in Luau, `is_combat_target` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsEssential

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isEssential` in Luau, `is_essential` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsGoreDisabled

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isGoreDisabled` in Luau, `is_gore_disabled` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsHardcore

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isHardcore` in Luau, `is_hardcore` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsInCombat

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isInCombat` in Luau, `is_in_combat` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=IsInCombatWith))

### IsInCriticalStage

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isInCriticalStage` in Luau, `is_in_critical_stage` in Python, Ruby and Rust
- **Parameters:**
  - `critical_stage` (`criticalStage` in Luau): `text`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=AttachAshPileEx))

### IsKiller

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isKiller` in Luau, `is_killer` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetKiller))

### IsLimbGone

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isLimbGone` in Luau, `is_limb_gone` in Python, Ruby and Rust
- **Parameters:**
  - `number_1` (`number1` in Luau): `int`
  - `number_2` (`number2` in Luau): `int`. It may be left out
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetNumCrippledLimbs))

### IsPC1stPerson

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isPC1stPerson` in Luau, `is_pc1st_person` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ToggleFirstPerson))

### IsPCSleeping

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isPCSleeping` in Luau, `is_pc_sleeping` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsPlayerActionActive

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isPlayerActionActive` in Luau, `is_player_action_active` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsPlayerTagSkill

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isPlayerTagSkill` in Luau, `is_player_tag_skill` in Python, Ruby and Rust
- **Parameters:**
  - `actor_value` (`actorValue` in Luau): `text`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsSneaking

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isSneaking` in Luau, `is_sneaking` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsTalking

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isTalking` in Luau, `is_talking` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsWeaponOut

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isWeaponOut` in Luau, `is_weapon_out` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetWeaponOut))

### KillActor

Not described yet: known from the calls in the scripts of the games.

- **Name:** `killActor` in Luau, `kill_actor` in Python, Ruby and Rust
- **Other old names:** `Kill`
- **Parameters:**
  - `form`: `form`. It may be left out
  - `number_1` (`number1` in Luau): `int`. It may be left out
  - `number_2` (`number2` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=KillAllHostiles))

### ModActorValue

Not described yet: known from the calls in the scripts of the games.

- **Name:** `modActorValue` in Luau, `mod_actor_value` in Python, Ruby and Rust
- **Other old names:** `ModAV`
- **Parameters:**
  - `actor_value` (`actorValue` in Luau): `text`
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ModBaseActorValue))

### ModPCMiscStat

Not described yet: known from the calls in the scripts of the games.

- **Name:** `modPCMiscStat` in Luau, `mod_pc_misc_stat` in Python, Ruby and Rust
- **Parameters:**
  - `misc_stat` (`miscStat` in Luau): `text`
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ShowOff:OnPCMiscStatChange))

### PlayGroup

Not described yet: known from the calls in the scripts of the games.

- **Name:** `playGroup` in Luau, `play_group` in Python, Ruby and Rust
- **Parameters:**
  - `animation_group` (`animationGroup` in Luau): `text`
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=PlayAnimSequence))

### PlayIdle

Not described yet: known from the calls in the scripts of the games.

- **Name:** `playIdle` in Luau, `play_idle` in Python, Ruby and Rust
- **Parameters:**
  - `text`: `text`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=StopIdle))

### RemovePerk

Not described yet: known from the calls in the scripts of the games.

- **Name:** `removePerk` in Luau, `remove_perk` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number`: `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=DecompileScript))

### RemoveScriptPackage

Not described yet: known from the calls in the scripts of the games.

- **Name:** `removeScriptPackage` in Luau, `remove_script_package` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=RemovePackageAt))

### RemoveSpell

Not described yet: known from the calls in the scripts of the games.

- **Name:** `removeSpell` in Luau, `remove_spell` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=Useful_Scripts))

### ResetAI

Not described yet: known from the calls in the scripts of the games.

- **Name:** `resetAI` in Luau, `reset_ai` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=RemoveAllPackages))

### ResetHealth

Not described yet: known from the calls in the scripts of the games.

- **Name:** `resetHealth` in Luau, `reset_health` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetCurrentHealth))

### ResetXP

Not described yet: known from the calls in the scripts of the games.

- **Name:** `resetXP` in Luau, `reset_xp` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=RewardXPExact))

### RestoreActorValue

Not described yet: known from the calls in the scripts of the games.

- **Name:** `restoreActorValue` in Luau, `restore_actor_value` in Python, Ruby and Rust
- **Other old names:** `RestoreAV`
- **Parameters:**
  - `actor_value` (`actorValue` in Luau): `text`
  - `number`: `float`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=UnforceAV))

### ResurrectActor

Not described yet: known from the calls in the scripts of the games.

- **Name:** `resurrectActor` in Luau, `resurrect_actor` in Python, Ruby and Rust
- **Other old names:** `Resurrect`
- **Parameters:**
  - `number`: `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=KillAllHostiles))

### RewardKarma

Not described yet: known from the calls in the scripts of the games.

- **Name:** `rewardKarma` in Luau, `reward_karma` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=RewardKarmaAlt))

### RewardXP

Not described yet: known from the calls in the scripts of the games.

- **Name:** `rewardXP` in Luau, `reward_xp` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=RewardXPExact))

### SendAssaultAlarm

Not described yet: known from the calls in the scripts of the games.

- **Name:** `sendAssaultAlarm` in Luau, `send_assault_alarm` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`. It may be left out
  - `form_2` (`form2` in Luau): `form`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SendStealingAlarm))

### SendTrespassAlarm

Not described yet: known from the calls in the scripts of the games.

- **Name:** `sendTrespassAlarm` in Luau, `send_trespass_alarm` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SendTrespassAlarmAlt))

### SetActorAlpha

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setActorAlpha` in Luau, `set_actor_alpha` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `float`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetActorAlpha))

### SetActorFullName

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setActorFullName` in Luau, `set_actor_full_name` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetName))

### SetActorRefEssential

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setActorRefEssential` in Luau, `set_actor_ref_essential` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://www.nexusmods.com/newvegas/mods/58277))

### SetActorValue

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setActorValue` in Luau, `set_actor_value` in Python, Ruby and Rust
- **Other old names:** `SetAV`
- **Parameters:**
  - `actor_value` (`actorValue` in Luau): `text`
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetBaseActorValue))

### SetAlly

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setAlly` in Luau, `set_ally` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`
  - `form_2` (`form2` in Luau): `form`
  - `number_1` (`number1` in Luau): `int`. It may be left out
  - `number_2` (`number2` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetEnemyTemp))

### SetCombatStyle

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setCombatStyle` in Luau, `set_combat_style` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetCombatStyle))

### SetCriticalStage

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setCriticalStage` in Luau, `set_critical_stage` in Python, Ruby and Rust
- **Parameters:**
  - `critical_stage` (`criticalStage` in Luau): `text`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=AttachAshPileEx))

### SetEnemy

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setEnemy` in Luau, `set_enemy` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`
  - `form_2` (`form2` in Luau): `form`
  - `number_1` (`number1` in Luau): `int`. It may be left out
  - `number_2` (`number2` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetEnemyTemp))

### SetLevel

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setLevel` in Luau, `set_level` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://www.nexusmods.com/newvegas/mods/58277))

### SetPCCanUsePowerArmor

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setPCCanUsePowerArmor` in Luau, `set_pc_can_use_power_armor` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetPCCanUsePowerArmor))

### SetPlayerTeammate

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setPlayerTeammate` in Luau, `set_player_teammate` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ToggleTeammateKillable))

### SetRestrained

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setRestrained` in Luau, `set_restrained` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetCombatDisabled))

### SetSPECIALPoints

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setSPECIALPoints` in Luau, `set_special_points` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://www.nexusmods.com/newvegas/mods/66347))

### SetVatsTarget

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setVatsTarget` in Luau, `set_vats_target` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetVATSTargets))

### StopCombat

Not described yet: known from the calls in the scripts of the games.

- **Name:** `stopCombat` in Luau, `stop_combat` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetCombatDisabled))

### StopCombatAlarmOnActor

Not described yet: known from the calls in the scripts of the games.

- **Name:** `stopCombatAlarmOnActor` in Luau, `stop_combat_alarm_on_actor` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=Scripting_for_Beginners))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`ActorHasBaseFlag`](https://geckwiki.com/index.php?title=ActorHasBaseFlag): ShowOff xNVSE
- [`ActorHasEffect`](https://geckwiki.com/index.php?title=ActorHasEffect): JIP LN NVSE
- [`AddBaseEffectListEffect`](https://geckwiki.com/index.php?title=AddBaseEffectListEffect): JIP LN NVSE
- [`AddPackageAt`](https://geckwiki.com/index.php?title=AddPackageAt): xNVSE
- [`CanFireWeapon`](https://geckwiki.com/index.php?title=CanFireWeapon): kNVSE
- `ChallengeLocked`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`ClearFallDamageMult`](https://geckwiki.com/index.php?title=ClearFallDamageMult): itr-nvse
- [`CopyFaceGenFrom`](https://geckwiki.com/index.php?title=CopyFaceGenFrom): JIP LN NVSE
- [`CreatureHasModel`](https://geckwiki.com/index.php?title=CreatureHasModel): JIP LN NVSE, Command Extender
- [`CrippleLimb`](https://geckwiki.com/index.php?title=CrippleLimb): JIP LN NVSE
- [`DamageActorValueAlt`](https://geckwiki.com/index.php?title=DamageActorValueAlt): JohnnyGuitar NVSE
- [`DisableCrouching`](https://geckwiki.com/index.php?title=DisableCrouching): itr-nvse
- [`DisablePlayerControlsAltEx`](https://geckwiki.com/index.php?title=DisablePlayerControlsAltEx): xNVSE
- [`DismemberLimb`](https://geckwiki.com/index.php?title=DismemberLimb): JIP LN NVSE
- [`DonnerReedKuruParty`](https://geckwiki.com/index.php?title=DonnerReedKuruParty): JIP LN NVSE
- [`EnablePlayerControlsAltEx`](https://geckwiki.com/index.php?title=EnablePlayerControlsAltEx): xNVSE
- [`EndVATScam`](https://geckwiki.com/index.php?title=EndVATScam): xNVSE
- [`EquippedWeaponHasModType`](https://geckwiki.com/index.php?title=EquippedWeaponHasModType): JIP LN NVSE
- [`FaceGenRefreshAppearance`](https://geckwiki.com/index.php?title=FaceGenRefreshAppearance): JohnnyGuitar NVSE
- [`FaceObject`](https://geckwiki.com/index.php?title=FaceObject): JIP LN NVSE, Command Extender
- [`FakeHit`](https://geckwiki.com/index.php?title=FakeHit): itr-nvse
- [`FakeHitEx`](https://geckwiki.com/index.php?title=FakeHitEx): itr-nvse
- [`FindClosestActor`](https://geckwiki.com/index.php?title=FindClosestActor): SUP NVSE
- [`FindClosestActorFromRef`](https://geckwiki.com/index.php?title=FindClosestActorFromRef): SUP NVSE
- [`FindRandomActor`](https://geckwiki.com/index.php?title=FindRandomActor): SUP NVSE
- [`FindRandomActorFromRef`](https://geckwiki.com/index.php?title=FindRandomActorFromRef): SUP NVSE
- [`FireWeaponEx`](https://geckwiki.com/index.php?title=FireWeaponEx): JIP LN NVSE
- [`ForceActorDetectionValue`](https://geckwiki.com/index.php?title=ForceActorDetectionValue): JIP LN NVSE
- [`ForceActorValueAlt`](https://geckwiki.com/index.php?title=ForceActorValueAlt): JohnnyGuitar NVSE
- [`ForceCombatTarget`](https://geckwiki.com/index.php?title=ForceCombatTarget): itr-nvse
- [`ForceCrouch`](https://geckwiki.com/index.php?title=ForceCrouch): itr-nvse
- [`ForceFireWeapon`](https://geckwiki.com/index.php?title=ForceFireWeapon): kNVSE
- [`ForcePlayIdle`](https://geckwiki.com/index.php?title=ForcePlayIdle): kNVSE, ButcherPete FOSE
- [`ForceReload`](https://geckwiki.com/index.php?title=ForceReload): itr-nvse
- [`ForceSay`](https://geckwiki.com/index.php?title=ForceSay): itr-nvse
- [`ForceStopIdle`](https://geckwiki.com/index.php?title=ForceStopIdle): kNVSE, ButcherPete FOSE
- [`ForceWeaponJamAnim`](https://geckwiki.com/index.php?title=ForceWeaponJamAnim): ShowOff xNVSE
- [`FreePlayer`](https://geckwiki.com/index.php?title=FreePlayer): JIP LN NVSE, Command Extender
- [`Gesture`](https://geckwiki.com/index.php?title=Gesture): itr-nvse
- [`GetActiveFactions`](https://geckwiki.com/index.php?title=GetActiveFactions): xNVSE
- [`GetActiveRanks`](https://geckwiki.com/index.php?title=GetActiveRanks): xNVSE
- `GetActorAggroRadiusViolated`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetActorAlpha`](https://geckwiki.com/index.php?title=GetActorAlpha): JIP LN NVSE
- `GetActorCrimePlayerEnemy`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetActorDiveBreath`](https://geckwiki.com/index.php?title=GetActorDiveBreath): JIP LN NVSE
- [`GetActorGravityMult`](https://geckwiki.com/index.php?title=GetActorGravityMult): JIP LN NVSE, ButcherPete FOSE
- [`GetActorLeveledList`](https://geckwiki.com/index.php?title=GetActorLeveledList): JIP LN NVSE
- [`GetActorLevelingData`](https://geckwiki.com/index.php?title=GetActorLevelingData): JIP LN NVSE
- [`GetActorLightAmount`](https://geckwiki.com/index.php?title=GetActorLightAmount): JIP LN NVSE
- [`GetActorMovementFlags`](https://geckwiki.com/index.php?title=GetActorMovementFlags): JIP LN NVSE
- [`GetActorProcessingLevel`](https://geckwiki.com/index.php?title=GetActorProcessingLevel): JIP LN NVSE
- [`GetActorsByProcessingLevel`](https://geckwiki.com/index.php?title=GetActorsByProcessingLevel): JIP LN NVSE
- `GetActorsInHigh`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetActorTemplate`](https://geckwiki.com/index.php?title=GetActorTemplate): JIP LN NVSE
- [`GetActorTemplateFlag`](https://geckwiki.com/index.php?title=GetActorTemplateFlag): JIP LN NVSE
- [`GetActorTiltAngle`](https://geckwiki.com/index.php?title=GetActorTiltAngle): JIP LN NVSE
- [`GetActorValueAlt`](https://geckwiki.com/index.php?title=GetActorValueAlt): JohnnyGuitar NVSE
- [`GetActorValueDamage`](https://geckwiki.com/index.php?title=GetActorValueDamage): ShowOff xNVSE
- [`GetActorValueModifier`](https://geckwiki.com/index.php?title=GetActorValueModifier): JIP LN NVSE
- [`GetActorValueName`](https://geckwiki.com/index.php?title=GetActorValueName): ShowOff xNVSE
- [`GetActorVelocity`](https://geckwiki.com/index.php?title=GetActorVelocity): JIP LN NVSE, ButcherPete FOSE
- [`GetActorVelocityAlt`](https://geckwiki.com/index.php?title=GetActorVelocityAlt): JIP LN NVSE
- [`GetActorVoiceType`](https://geckwiki.com/index.php?title=GetActorVoiceType): JIP LN NVSE
- [`GetAlertNS`](https://geckwiki.com/index.php?title=GetAlertNS): itr-nvse
- [`GetAllPerks`](https://geckwiki.com/index.php?title=GetAllPerks): JIP LN NVSE
- `GetAmountSoldStolen`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetArmourPenetrated`](https://geckwiki.com/index.php?title=GetArmourPenetrated): JIP LN NVSE
- [`GetAshPileSource`](https://geckwiki.com/index.php?title=GetAshPileSource): JIP LN NVSE
- `GetAttacked`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetAvailablePerks`](https://geckwiki.com/index.php?title=GetAvailablePerks): JohnnyGuitar NVSE
- [`GetBaseActorValueAlt`](https://geckwiki.com/index.php?title=GetBaseActorValueAlt): JIP LN NVSE
- [`GetBaseEquippedWeight`](https://geckwiki.com/index.php?title=GetBaseEquippedWeight): ShowOff xNVSE
- [`GetBaseFactionRank`](https://geckwiki.com/index.php?title=GetBaseFactionRank): JIP LN NVSE
- [`GetBaseFactions`](https://geckwiki.com/index.php?title=GetBaseFactions): xNVSE
- [`GetBaseKarma`](https://geckwiki.com/index.php?title=GetBaseKarma): JIP LN NVSE
- [`GetBaseNthFaction`](https://geckwiki.com/index.php?title=GetBaseNthFaction): xNVSE
- [`GetBaseNthRank`](https://geckwiki.com/index.php?title=GetBaseNthRank): xNVSE
- [`GetBaseNumFactions`](https://geckwiki.com/index.php?title=GetBaseNumFactions): xNVSE
- [`GetBaseRanks`](https://geckwiki.com/index.php?title=GetBaseRanks): xNVSE
- [`GetBodyPartData`](https://geckwiki.com/index.php?title=GetBodyPartData): JIP LN NVSE
- [`GetBodyPartDataHasPart`](https://geckwiki.com/index.php?title=GetBodyPartDataHasPart): JIP LN NVSE
- [`GetBodyPartDataRagdoll`](https://geckwiki.com/index.php?title=GetBodyPartDataRagdoll): JIP LN NVSE
- [`GetBodyPartDataSkeleton`](https://geckwiki.com/index.php?title=GetBodyPartDataSkeleton): JIP LN NVSE
- [`GetBodyPartFlag`](https://geckwiki.com/index.php?title=GetBodyPartFlag): JIP LN NVSE
- [`GetBodyPartName`](https://geckwiki.com/index.php?title=GetBodyPartName): JIP LN NVSE
- [`GetBodyPartReplacementModel`](https://geckwiki.com/index.php?title=GetBodyPartReplacementModel): JIP LN NVSE
- [`GetBodyPartTraitForm`](https://geckwiki.com/index.php?title=GetBodyPartTraitForm): JIP LN NVSE
- [`GetBodyPartTraitNumeric`](https://geckwiki.com/index.php?title=GetBodyPartTraitNumeric): JIP LN NVSE
- [`GetCalculatedAPCost`](https://geckwiki.com/index.php?title=GetCalculatedAPCost): ShowOff xNVSE
- [`GetCalculatedEquippedWeight`](https://geckwiki.com/index.php?title=GetCalculatedEquippedWeight): ShowOff xNVSE
- [`GetCalculatedMaxCarryWeight`](https://geckwiki.com/index.php?title=GetCalculatedMaxCarryWeight): ShowOff xNVSE
- [`GetCalculatedPerkPoints`](https://geckwiki.com/index.php?title=GetCalculatedPerkPoints): ShowOff xNVSE
- [`GetCalculatedSkillPoints`](https://geckwiki.com/index.php?title=GetCalculatedSkillPoints): ShowOff xNVSE
- `GetCannibal`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetCasinoBan`](https://geckwiki.com/index.php?title=GetCasinoBan): itr-nvse
- [`GetChallengeFlags`](https://geckwiki.com/index.php?title=GetChallengeFlags): JIP LN NVSE
- [`GetChallengeForm1`](https://geckwiki.com/index.php?title=GetChallengeForm1): JIP LN NVSE
- [`GetChallengeForm2`](https://geckwiki.com/index.php?title=GetChallengeForm2): JIP LN NVSE
- [`GetChallengeInterval`](https://geckwiki.com/index.php?title=GetChallengeInterval): JIP LN NVSE
- [`GetChallengeProgress`](https://geckwiki.com/index.php?title=GetChallengeProgress): ShowOff xNVSE
- [`GetChallengeThreshold`](https://geckwiki.com/index.php?title=GetChallengeThreshold): JIP LN NVSE
- [`GetChallengeType`](https://geckwiki.com/index.php?title=GetChallengeType): JIP LN NVSE
- [`GetChallengeValue1`](https://geckwiki.com/index.php?title=GetChallengeValue1): JIP LN NVSE
- [`GetChallengeValue2`](https://geckwiki.com/index.php?title=GetChallengeValue2): JIP LN NVSE
- [`GetChallengeValue3`](https://geckwiki.com/index.php?title=GetChallengeValue3): JIP LN NVSE
- `GetClassDefaultMatch`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetClassFlag`](https://geckwiki.com/index.php?title=GetClassFlag): JIP LN NVSE
- [`GetClassTraitNumeric`](https://geckwiki.com/index.php?title=GetClassTraitNumeric): JIP LN NVSE
- [`GetCombatAllies`](https://geckwiki.com/index.php?title=GetCombatAllies): JIP LN NVSE
- [`GetCombatDisabled`](https://geckwiki.com/index.php?title=GetCombatDisabled): JIP LN NVSE
- [`GetCombatStyle`](https://geckwiki.com/index.php?title=GetCombatStyle): JIP LN NVSE
- [`GetCombatStyleFlag`](https://geckwiki.com/index.php?title=GetCombatStyleFlag): JIP LN NVSE
- [`GetCombatStyleTraitNumeric`](https://geckwiki.com/index.php?title=GetCombatStyleTraitNumeric): JIP LN NVSE
- [`GetCombatTargets`](https://geckwiki.com/index.php?title=GetCombatTargets): JIP LN NVSE
- `GetConcussed`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetCreatureCombatSkill`](https://geckwiki.com/index.php?title=GetCreatureCombatSkill): JohnnyGuitar NVSE
- [`GetCreatureDamage`](https://geckwiki.com/index.php?title=GetCreatureDamage): JIP LN NVSE
- [`GetCreatureFootWeight`](https://geckwiki.com/index.php?title=GetCreatureFootWeight): ShowOff xNVSE
- [`GetCreatureModels`](https://geckwiki.com/index.php?title=GetCreatureModels): JIP LN NVSE
- [`GetCreatureReach`](https://geckwiki.com/index.php?title=GetCreatureReach): JIP LN NVSE
- [`GetCreatureSoundsTemplate`](https://geckwiki.com/index.php?title=GetCreatureSoundsTemplate): JIP LN NVSE
- [`GetCreatureTurningSpeed`](https://geckwiki.com/index.php?title=GetCreatureTurningSpeed): ShowOff xNVSE
- [`GetCreatureType`](https://geckwiki.com/index.php?title=GetCreatureType): JIP LN NVSE, ButcherPete FOSE
- [`GetCreatureWeaponList`](https://geckwiki.com/index.php?title=GetCreatureWeaponList): JIP LN NVSE
- `GetCrime`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetCurrentAmmo`](https://geckwiki.com/index.php?title=GetCurrentAmmo): JIP LN NVSE
- [`GetCurrentAmmoRounds`](https://geckwiki.com/index.php?title=GetCurrentAmmoRounds): JIP LN NVSE
- [`GetCurrentFurnitureRef`](https://geckwiki.com/index.php?title=GetCurrentFurnitureRef): JohnnyGuitar NVSE
- [`GetCurrentPackage`](https://geckwiki.com/index.php?title=GetCurrentPackage): xNVSE
- [`GetCurrentStablePackage`](https://geckwiki.com/index.php?title=GetCurrentStablePackage): JIP LN NVSE
- [`GetDeathItem`](https://geckwiki.com/index.php?title=GetDeathItem): JIP LN NVSE
- [`GetDetectedActors`](https://geckwiki.com/index.php?title=GetDetectedActors): JIP LN NVSE
- [`GetDetectingActors`](https://geckwiki.com/index.php?title=GetDetectingActors): JIP LN NVSE
- `GetDetectionLevel`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetDetectionValue`](https://geckwiki.com/index.php?title=GetDetectionValue): JIP LN NVSE
- [`GetDialogueTarget`](https://geckwiki.com/index.php?title=GetDialogueTarget): xNVSE
- `GetDisease`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetDisposition`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetDroppedRefs`](https://geckwiki.com/index.php?title=GetDroppedRefs): JIP LN NVSE
- [`GetEligiblePerks`](https://geckwiki.com/index.php?title=GetEligiblePerks): itr-nvse
- [`GetEncumbranceRate`](https://geckwiki.com/index.php?title=GetEncumbranceRate): JIP LN NVSE
- [`GetEquippedData`](https://geckwiki.com/index.php?title=GetEquippedData): JIP LN NVSE
- [`GetEquippedEx`](https://geckwiki.com/index.php?title=GetEquippedEx): JIP LN NVSE
- [`GetEquippedWeaponPoison`](https://geckwiki.com/index.php?title=GetEquippedWeaponPoison): JIP LN NVSE
- [`GetExcludedCombatActions`](https://geckwiki.com/index.php?title=GetExcludedCombatActions): JIP LN NVSE
- [`GetExtraMiscStat`](https://geckwiki.com/index.php?title=GetExtraMiscStat): JohnnyGuitar NVSE
- [`GetEyes`](https://geckwiki.com/index.php?title=GetEyes): xNVSE, FOSE
- `GetFactionCombatReaction`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetFactionFlags`](https://geckwiki.com/index.php?title=GetFactionFlags): JohnnyGuitar NVSE
- [`GetFactionMembers`](https://geckwiki.com/index.php?title=GetFactionMembers): JohnnyGuitar NVSE
- `GetFactionRank`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetFactionRankDifference`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetFactionRankFemaleNames`](https://geckwiki.com/index.php?title=GetFactionRankFemaleNames): xNVSE
- [`GetFactionReputationType`](https://geckwiki.com/index.php?title=GetFactionReputationType): JIP LN NVSE
- [`GetFactions`](https://geckwiki.com/index.php?title=GetFactions): JIP LN NVSE
- [`GetFallDamageMult`](https://geckwiki.com/index.php?title=GetFallDamageMult): itr-nvse
- [`GetFallTimeElapsed`](https://geckwiki.com/index.php?title=GetFallTimeElapsed): JIP LN NVSE, ButcherPete FOSE
- [`GetFallTimeRemaining`](https://geckwiki.com/index.php?title=GetFallTimeRemaining): JIP LN NVSE, ButcherPete FOSE
- `GetFatiguePercentage`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetFollowers`](https://geckwiki.com/index.php?title=GetFollowers): JIP LN NVSE
- `GetForceHitReaction`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetGroundMaterial`](https://geckwiki.com/index.php?title=GetGroundMaterial): JIP LN NVSE
- `GetGroupMemberCount`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetGroupTargetCount`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetHair`](https://geckwiki.com/index.php?title=GetHair): xNVSE, FOSE
- [`GetHairColor`](https://geckwiki.com/index.php?title=GetHairColor): xNVSE
- [`GetHairColorAlt`](https://geckwiki.com/index.php?title=GetHairColorAlt): itr-nvse
- [`GetHairLength`](https://geckwiki.com/index.php?title=GetHairLength): xNVSE, FOSE
- [`GetHit3DData`](https://geckwiki.com/index.php?title=GetHit3DData): JIP LN NVSE
- [`GetHitAttacker`](https://geckwiki.com/index.php?title=GetHitAttacker): JIP LN NVSE
- [`GetHitBaseWeaponDamage`](https://geckwiki.com/index.php?title=GetHitBaseWeaponDamage): JIP LN NVSE
- [`GetHitExtendedFlag`](https://geckwiki.com/index.php?title=GetHitExtendedFlag): JIP LN NVSE
- [`GetHitFatigueDamage`](https://geckwiki.com/index.php?title=GetHitFatigueDamage): JIP LN NVSE
- [`GetHitHealthDamage`](https://geckwiki.com/index.php?title=GetHitHealthDamage): JIP LN NVSE
- [`GetHitLimbDamage`](https://geckwiki.com/index.php?title=GetHitLimbDamage): JIP LN NVSE
- [`GetHitLocationLingering`](https://geckwiki.com/index.php?title=GetHitLocationLingering): ShowOff xNVSE
- [`GetHitProjectile`](https://geckwiki.com/index.php?title=GetHitProjectile): JIP LN NVSE
- [`GetHitWeapon`](https://geckwiki.com/index.php?title=GetHitWeapon): JIP LN NVSE
- `GetIgnoreFriendlyHits`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetImpactMaterialType`](https://geckwiki.com/index.php?title=GetImpactMaterialType): JIP LN NVSE
- [`GetInFactionList`](https://geckwiki.com/index.php?title=GetInFactionList): JIP LN NVSE
- [`GetInterruptPackage`](https://geckwiki.com/index.php?title=GetInterruptPackage): JIP LN NVSE
- [`GetIsActivationPromptShown`](https://geckwiki.com/index.php?title=GetIsActivationPromptShown): ShowOff xNVSE
- `GetIsAlignment`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetIsClass`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetIsClassDefault`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetIsPlayableRace`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetIsPlayerOverencumbered`](https://geckwiki.com/index.php?title=GetIsPlayerOverencumbered): ShowOff xNVSE
- [`GetIsPoisoned`](https://geckwiki.com/index.php?title=GetIsPoisoned): JIP LN NVSE
- `GetIsRace`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetIsRagdolled`](https://geckwiki.com/index.php?title=GetIsRagdolled): JIP LN NVSE, ButcherPete FOSE
- `GetIsVoiceType`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetKillXP`](https://geckwiki.com/index.php?title=GetKillXP): JIP LN NVSE, ButcherPete FOSE
- `GetLastHitCritical`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetLeveledActorBase`](https://geckwiki.com/index.php?title=GetLeveledActorBase): JIP LN NVSE
- [`GetLevelUpMenuCurrentPage`](https://geckwiki.com/index.php?title=GetLevelUpMenuCurrentPage): ShowOff xNVSE
- [`GetLevelUpMenuPoints`](https://geckwiki.com/index.php?title=GetLevelUpMenuPoints): ShowOff xNVSE
- `GetMajorCrimeCount`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetMerchantContainer`](https://geckwiki.com/index.php?title=GetMerchantContainer): JIP LN NVSE
- `GetMinorCrimeCount`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetNearestCompassHostile`](https://geckwiki.com/index.php?title=GetNearestCompassHostile): JohnnyGuitar NVSE
- [`GetNoWeaponSearch`](https://geckwiki.com/index.php?title=GetNoWeaponSearch): itr-nvse
- [`GetNthPackage`](https://geckwiki.com/index.php?title=GetNthPackage): xNVSE
- [`GetNthPerkEntryForm`](https://geckwiki.com/index.php?title=GetNthPerkEntryForm): JIP LN NVSE, Command Extender
- [`GetNthPerkEntryFunction`](https://geckwiki.com/index.php?title=GetNthPerkEntryFunction): JIP LN NVSE, Command Extender
- [`GetNthPerkEntryString`](https://geckwiki.com/index.php?title=GetNthPerkEntryString): JIP LN NVSE
- [`GetNthPerkEntryType`](https://geckwiki.com/index.php?title=GetNthPerkEntryType): JIP LN NVSE, Command Extender
- [`GetNthPerkEntryValue1`](https://geckwiki.com/index.php?title=GetNthPerkEntryValue1): JIP LN NVSE, Command Extender
- [`GetNthPerkEntryValue2`](https://geckwiki.com/index.php?title=GetNthPerkEntryValue2): JIP LN NVSE, Command Extender
- [`GetNumActorsInRangeFromRef`](https://geckwiki.com/index.php?title=GetNumActorsInRangeFromRef): ShowOff xNVSE
- [`GetNumCombatActorsFromActor`](https://geckwiki.com/index.php?title=GetNumCombatActorsFromActor): ShowOff xNVSE
- [`GetNumCompassHostiles`](https://geckwiki.com/index.php?title=GetNumCompassHostiles): ShowOff xNVSE
- [`GetNumRanks`](https://geckwiki.com/index.php?title=GetNumRanks): xNVSE
- [`GetObjectUnderFeet`](https://geckwiki.com/index.php?title=GetObjectUnderFeet): JIP LN NVSE
- `GetOffersServicesNow`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetOwningFactionRequiredRank`](https://geckwiki.com/index.php?title=GetOwningFactionRequiredRank): xNVSE, FOSE
- [`GetPackageCount`](https://geckwiki.com/index.php?title=GetPackageCount): xNVSE
- [`GetPackageFlag`](https://geckwiki.com/index.php?title=GetPackageFlag): JIP LN NVSE
- [`GetPackageLocation`](https://geckwiki.com/index.php?title=GetPackageLocation): xNVSE
- [`GetPackageLocationRadius`](https://geckwiki.com/index.php?title=GetPackageLocationRadius): xNVSE
- [`GetPackageTargetDistance`](https://geckwiki.com/index.php?title=GetPackageTargetDistance): xNVSE
- [`GetParentCellOwningFactionRequiredRank`](https://geckwiki.com/index.php?title=GetParentCellOwningFactionRequiredRank): xNVSE, FOSE
- [`GetPCCanFastTravel`](https://geckwiki.com/index.php?title=GetPCCanFastTravel): ShowOff xNVSE, ButcherPete FOSE
- [`GetPCCanUsePowerArmor`](https://geckwiki.com/index.php?title=GetPCCanUsePowerArmor): JIP LN NVSE
- `GetPCExpelled`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetPCFactionAttack`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetPCFactionMurder`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetPCHasScriptedFastTravelOverride`](https://geckwiki.com/index.php?title=GetPCHasScriptedFastTravelOverride): ShowOff xNVSE
- `GetPCInFaction`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetPCIsClass`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetPerkBlockers`](https://geckwiki.com/index.php?title=GetPerkBlockers): itr-nvse
- [`GetPerkConditions`](https://geckwiki.com/index.php?title=GetPerkConditions): itr-nvse
- [`GetPerkEligibility`](https://geckwiki.com/index.php?title=GetPerkEligibility): itr-nvse
- [`GetPerkEntryCount`](https://geckwiki.com/index.php?title=GetPerkEntryCount): JIP LN NVSE, Command Extender
- [`GetPerkFlag`](https://geckwiki.com/index.php?title=GetPerkFlag): JIP LN NVSE
- [`GetPerkLevel`](https://geckwiki.com/index.php?title=GetPerkLevel): JIP LN NVSE, Command Extender
- [`GetPerkModifier`](https://geckwiki.com/index.php?title=GetPerkModifier): JIP LN NVSE, Command Extender
- [`GetPerksForForm`](https://geckwiki.com/index.php?title=GetPerksForForm): itr-nvse
- [`GetPlayedIdle`](https://geckwiki.com/index.php?title=GetPlayedIdle): JIP LN NVSE, ButcherPete FOSE
- [`GetPlayerCanPickpocketEquippedItems`](https://geckwiki.com/index.php?title=GetPlayerCanPickpocketEquippedItems): ShowOff xNVSE
- [`GetPlayerControlsDisabledAltEx`](https://geckwiki.com/index.php?title=GetPlayerControlsDisabledAltEx): xNVSE
- [`GetPlayerCurrentAmmo`](https://geckwiki.com/index.php?title=GetPlayerCurrentAmmo): xNVSE, Command Extender
- [`GetPlayerCurrentAmmoRounds`](https://geckwiki.com/index.php?title=GetPlayerCurrentAmmoRounds): xNVSE, Command Extender
- `GetPlayerHasLastRiddenHorse`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetPlayerKarmaTitle`](https://geckwiki.com/index.php?title=GetPlayerKarmaTitle): JohnnyGuitar NVSE
- `GetPlayerTeammateCount`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetPreventWeaponSwitch`](https://geckwiki.com/index.php?title=GetPreventWeaponSwitch): itr-nvse
- `GetRadiationLevel`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetRadiationLevelAlt`](https://geckwiki.com/index.php?title=GetRadiationLevelAlt): JIP LN NVSE, ButcherPete FOSE
- `GetReputationPct`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetRunSpeed`](https://geckwiki.com/index.php?title=GetRunSpeed): JohnnyGuitar NVSE
- `GetSandman`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetServiceFlag`](https://geckwiki.com/index.php?title=GetServiceFlag): JIP LN NVSE
- [`GetSkeletonModel`](https://geckwiki.com/index.php?title=GetSkeletonModel): JIP LN NVSE
- [`GetTargetDetectedLocation`](https://geckwiki.com/index.php?title=GetTargetDetectedLocation): itr-nvse
- [`GetTargetInitialLocation`](https://geckwiki.com/index.php?title=GetTargetInitialLocation): itr-nvse
- [`GetTargetLastFullyVisibleLocation`](https://geckwiki.com/index.php?title=GetTargetLastFullyVisibleLocation): itr-nvse
- [`GetTargetLastSeenLocation`](https://geckwiki.com/index.php?title=GetTargetLastSeenLocation): itr-nvse
- [`GetTargetUnreachable`](https://geckwiki.com/index.php?title=GetTargetUnreachable): JIP LN NVSE
- [`GetTeammates`](https://geckwiki.com/index.php?title=GetTeammates): JIP LN NVSE
- `GetThreatRatio`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetThresholdedActorValue`](https://geckwiki.com/index.php?title=GetThresholdedActorValue): JohnnyGuitar NVSE
- `GetTimeDead`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetTrespassWarningLevel`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetVampire`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetVATSBackAreaFree`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetVATSBackTargetVisible`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetVATSFrontAreaFree`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetVATSFrontTargetVisible`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetVATSLeftAreaFree`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetVATSLeftTargetVisible`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetVATSMaxEngageDistance`](https://geckwiki.com/index.php?title=GetVATSMaxEngageDistance): ShowOff xNVSE
- `GetVATSRightAreaFree`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetVATSRightTargetVisible`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetVATSTargetable`](https://geckwiki.com/index.php?title=GetVATSTargetable): ShowOff xNVSE
- `GetVatsTargetHeight`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetVATSTargets`](https://geckwiki.com/index.php?title=GetVATSTargets): JIP LN NVSE
- `GetVATSValue`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetWalkSpeed`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetWaterImmersionPerc`](https://geckwiki.com/index.php?title=GetWaterImmersionPerc): JIP LN NVSE, Command Extender
- [`GetWeaponVATSTraitNumeric`](https://geckwiki.com/index.php?title=GetWeaponVATSTraitNumeric): JohnnyGuitar NVSE
- [`GetWheelDisabled`](https://geckwiki.com/index.php?title=GetWheelDisabled): JIP LN NVSE
