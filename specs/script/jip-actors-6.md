---
topic: jip-actors-6
system: script
status: draft
---

# JIP LN NVSE script functions: actors, part 6: event handlers, perk ranks, races, speed, targeting, travel and the player's 3D

## Scope

The last part of the plugin's actor functions in register order: the handlers for animation actions, crippled limbs, fired and reloaded weapons, health damage, played animation groups and ragdolling; setting perk ranks, races, service flags, speed and VATS targetability; drawing and holstering weapons, the companion wheel flag, stopping idles, slot conflicts, creature model switches, gun wobble, teammates that cannot die, travelling and turning, and reloading the player's 3D. The one function whose page describes the plugin's own working is in a separate file.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, SetOnCrippledLimbEventHandler | https://geckwiki.com/index.php?title=SetOnCrippledLimbEventHandler | 2026-11-21 |
| GECK Wiki, SetOnAnimActionEventHandler | https://geckwiki.com/index.php?title=SetOnAnimActionEventHandler | 2026-11-21 |
| GECK Wiki, SetOnFireWeaponEventHandler | https://geckwiki.com/index.php?title=SetOnFireWeaponEventHandler | 2026-11-21 |
| GECK Wiki, SetOnReloadWeaponEventHandler | https://geckwiki.com/index.php?title=SetOnReloadWeaponEventHandler | 2026-11-21 |
| GECK Wiki, SetOnHealthDamageEventHandler | https://geckwiki.com/index.php?title=SetOnHealthDamageEventHandler | 2026-11-21 |
| GECK Wiki, SetOnPlayGroupEventHandler | https://geckwiki.com/index.php?title=SetOnPlayGroupEventHandler | 2026-11-21 |
| GECK Wiki, SetOnRagdollEventHandler | https://geckwiki.com/index.php?title=SetOnRagdollEventHandler | 2026-11-21 |
| GECK Wiki, SetPerkRank | https://geckwiki.com/index.php?title=SetPerkRank | 2026-11-21 |
| GECK Wiki, SetRace | https://geckwiki.com/index.php?title=SetRace | 2026-11-21 |
| GECK Wiki, SetServiceFlag | https://geckwiki.com/index.php?title=SetServiceFlag | 2026-11-21 |
| GECK Wiki, SetSpeedMult | https://geckwiki.com/index.php?title=SetSpeedMult | 2026-11-21 |
| GECK Wiki, SetVATSTargetable | https://geckwiki.com/index.php?title=SetVATSTargetable | 2026-11-21 |
| GECK Wiki, SetWeaponOut | https://geckwiki.com/index.php?title=SetWeaponOut | 2026-11-21 |
| GECK Wiki, StopIdle | https://geckwiki.com/index.php?title=StopIdle | 2026-11-21 |
| GECK Wiki, SetWheelDisabled | https://geckwiki.com/index.php?title=SetWheelDisabled | 2026-11-21 |
| GECK Wiki, TestEquippedSlots | https://geckwiki.com/index.php?title=TestEquippedSlots | 2026-11-21 |
| GECK Wiki, ToggleCreatureModel | https://geckwiki.com/index.php?title=ToggleCreatureModel | 2026-11-21 |
| GECK Wiki, ToggleNoGunWobble | https://geckwiki.com/index.php?title=ToggleNoGunWobble | 2026-11-21 |
| GECK Wiki, ToggleTeammateKillable | https://geckwiki.com/index.php?title=ToggleTeammateKillable | 2026-11-21 |
| GECK Wiki, TravelToRef | https://geckwiki.com/index.php?title=TravelToRef | 2026-11-21 |
| GECK Wiki, Turn | https://geckwiki.com/index.php?title=Turn | 2026-11-21 |
| GECK Wiki, UpdatePlayer3D | https://geckwiki.com/index.php?title=UpdatePlayer3D | 2026-11-21 |

## Claims

**Event handlers**

### C1

- claim: Every handler setter in this file takes handlerScript (a user-defined function, given as a form or reference) and setORremove (1 adds the handler, 0 removes it). The handler runs with the actor as its calling reference and receives the arguments named below. Where a setter takes actorOrList, either one reference or a form list of references is accepted.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnCrippledLimbEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A setter above does not accept a form list for its actor argument.

### C2

- claim: `SetOnAnimActionEventHandler` takes handlerScript, setORremove, actorOrList and animAction (0 to 13) and calls the handler when the actor starts that animation action, with the action number as its argument. An empty form list stands for every actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnAnimActionEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With an empty list the handler is not called for any actor.

### C3

- claim: `SetOnCrippledLimbEventHandler` takes actorOrList and calls the handler when a limb of the actor is crippled, with the limb number: 0 head, 1 torso, 2 left hand, 3 right hand, 4 left leg, 5 right leg, 6 brain.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnCrippledLimbEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The argument for a crippled right leg is not 5.

### C4

- claim: `SetOnFireWeaponEventHandler` takes actorOrList, optional, and calls the handler when that actor shoots a ranged weapon, passing the weapon's base form as the argument. Without actorOrList every actor is covered. The event does not fire for a shot on which the weapon jams, which the game settings for condition-based jamming govern. The page lists a fault: the event does not run for the player in god mode, though it does in demigod mode.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnFireWeaponEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler runs for a jammed shot.

### C5

- claim: `SetOnReloadWeaponEventHandler` takes only the handler and setORremove and calls it when any actor reloads a weapon, with the weapon's base form as argument.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnReloadWeaponEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It is called only for the player.

### C6

- claim: `SetOnHealthDamageEventHandler` takes actorOrList and calls the handler when the actor takes health damage, with two arguments: the damage as a negative number, and the actor that hit it, or 0 when the damage did not come from another actor, for example falling. Poison damage names the victim as the source and damage from colliding objects gives 0. Damaging the health actor value through the damage command also runs it.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnHealthDamageEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The damage is passed as a positive number.

### C7

- claim: `SetOnPlayGroupEventHandler` takes actorOrList and animGroup and calls the handler when the actor starts playing that animation group, with the index of the group as argument. An empty form list stands for every actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnPlayGroupEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler gets the name of the group.

### C8

- claim: `SetOnRagdollEventHandler` (version 55.26) takes only the handler and setORremove and calls it when any actor becomes a ragdoll, which happens on death, paralysis, knockdown, low fatigue and unconsciousness. The page says unconscious actors are told apart with the life state function. The handler is dropped at every game load, so it must be registered again from a game-mode block (not a menu block) with the game-loaded check, not the game-restarted check.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnRagdollEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The handler is still registered after a load without being set again.

**Perks, races, services, speed, targeting**

### C9

- claim: `SetPerkRank` takes perk, rank (integer) and forTeammates, optional, and sets the rank of the perk on the actor, or adds the perk at that rank. On the player it uses the player's own perks, or those for teammates when the argument is non-zero. On other actors it works properly only with the plugin's NPC perk feature on in its INI file. JohnnyGuitar from 5.24 fixes a failure when the actor's life state was not alive. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetPerkRank
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: On a version before 5.24 of JohnnyGuitar the call works on an unconscious actor.

### C10

- claim: `SetRace` takes NPC and race and changes the race of the NPC form. Loaded references show the change only after a 3D update. The page warns of unexpected side effects and says the function has no effect on the player. It came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetRace
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call changes the player's race.

### C11

- claim: `SetServiceFlag` takes NPC, flagID and doSet (1 or 0) and sets or clears one buy, sell or service flag, with the numbers listed for `GetServiceFlag`; it came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetServiceFlag
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Setting flag 4 changes what the NPC does with books.

### C12

- claim: `SetSpeedMult` takes speedMult (integer), optional, sets the actor's speed multiplier and applies it to movement animations. With no argument it applies the current value. The page's guess is that a negative number freezes the actor in place. The change to the actor value is stored in the save; the page suggests reading the actor value to restore the old one.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetSpeedMult
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A negative multiplier makes the actor walk backward.

### C13

- claim: `SetVATSTargetable` takes isTargetable (0 or 1) and marks the actor as not selectable in VATS for 0. An actor marked not targetable becomes targetable again when a save is loaded.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetVATSTargetable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The mark remains after loading.

**Drawing, wheel, idles, slots**

### C14

- claim: `SetWeaponOut` takes weaponOut (1 draws, 0 holsters) and forces the actor to draw or holster the equipped weapon. `StopIdle` stops any idle animation playing on the actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeaponOut
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=StopIdle (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The weapon stays out after the call with 0 on the player.

### C15

- claim: `SetWheelDisabled` is called on an actor, in scripts only, and takes disable (integer). Non-zero switches the companion wheel off for that actor and 0 switches it back on. What it writes is a mark that this plugin keeps per actor, the one `GetWheelDisabled` reads; teammate status is left as it was. On a reference that is no actor the call does nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWheelDisabled
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call makes the actor stop being a teammate.

### C16

- claim: `TestEquippedSlots` takes armor and returns 1 when the armour shares a body slot with an item the character has equipped.
- tag: documented
- source: https://geckwiki.com/index.php?title=TestEquippedSlots
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A helmet and a body armour with no common slot give 1.

### C17

- claim: `ToggleCreatureModel` takes modelPath (string), enableModel (0 or 1) and baseForm, or is called on a reference, and returns 1 on success. It switches one entry of the creature's list of models on or off. modelPath is written from the model folder of that creature onward and ends in `.nif`. On a reference that is on screen the change does not show by itself: the script disables and enables the reference, or calls `Update3D` on it.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleCreatureModel
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The change shows at once on a drawn reference.

### C18

- claim: `ToggleNoGunWobble`, called on an actor, switches whether the actor wobbles its gun. Its page gives the syntax under another name and no description of the argument.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleNoGunWobble
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: none: the page does not say what the argument means.

### C19

- claim: `ToggleTeammateKillable`, also `SetTeammateKillable`, is called on a teammate and takes toggle (0 or 1), and returns whether it succeeded. The page says only that it makes the teammate killable.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleTeammateKillable
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A teammate stays unkillable after the call with 1.

**Moving and the player's 3D**

### C20

- claim: `TravelToRef` is called on an actor and takes target and flags, optional, and makes it travel as a travel package would. The target must be reachable directly, with no teleport door between. Flags: 1 always run, 2 always sneak, 3 both. `Turn` takes turnDegrees (float) and turns the actor, playing a turn animation, to the right for positive and to the left for negative degrees.
- tag: documented
- source: https://geckwiki.com/index.php?title=TravelToRef
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Turn (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A target behind a teleport door is reached.

### C21

- claim: `UpdatePlayer3D` takes nothing and rebuilds the player's whole 3D state: skeleton, collision and animations. It is the player-specific form of the ordinary 3D refresh.
- tag: documented
- source: https://geckwiki.com/index.php?title=UpdatePlayer3D
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The player's skeleton model is unchanged after a change to its path.

**Compatibility notes**

### C22

- claim: The handlers are called with the actor as calling reference and with no argument (ragdoll), one (animation action, crippled limb, fired weapon, reloaded weapon, animation group) or two (health damage). The pages call the handler a user-defined function script, whose calling convention is in the extender specs; the argument lists given here are what handler scripts of mods declare.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnHealthDamageEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page gives a handler a different number of arguments than the claim.

## Open questions

- Whether the handlers of this file are stored in the save; the page of the ragdoll handler says it is flushed at each load, the others say nothing.
- What the animation action numbers 0 to 13 stand for: the page points at another function.
- The meaning of the animation group argument of the played-group handler, which the page types as a keyword.
- Whether `ToggleTeammateKillable` is stored in the save.
- The opcodes of these functions. The reference pages state none.
