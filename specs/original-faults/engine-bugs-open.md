---
topic: engine-bugs-open
system: original-faults
status: draft
---

# Faults of the original game that no plugin fixes, and faults fixed by single-purpose plugins

## Scope

Claims about the original program only: the faults that the GECK Wiki's engine bug list gives as still open, its notes, and the faults it lists under single-purpose fix plugins. Each claim is a symptom with its conditions. The engine must not share them; none is a behaviour to copy unless a mod depends on it. Faults fixed by the large extender plugins are in the other engine-bugs files. The list's three entries on kNVSE are left to the kNVSE specs.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Engine Bugs (Fallout New Vegas) | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas) | 2026-12-14 |

## Claims

**Scripts and events**

### C1

- claim: In the original game, the script block that runs when an actor finishes a line started by SayTo does not fire when that actor is in another cell than the player, even if the actor is persistent or a quest item holder.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: An actor in a different cell finishes a SayTo line and the block fires.
- engine: do not reproduce: the fixed behaviour is the target

### C2

- claim: In the original game, RemoveAllItems and RemoveAllTypedItems do not run the unequip blocks of the removed items, so effects those items applied stay on the actor.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: After RemoveAllItems on an actor wearing a scripted item, the item's unequip block has run and its effect is gone.
- engine: do not reproduce: the fixed behaviour is the target

### C3

- claim: In the original game, weapons and armour that have equip and unequip script blocks do not get those blocks run when RemoveAllItems or RemoveAllTypedItems takes them away.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A counter raised in the unequip block changes after RemoveAllItems.
- engine: do not reproduce: the fixed behaviour is the target

### C4

- claim: In the original game, a GameMode block of an object script does not run on an item made at a crafting bench until the item has been dropped and picked up again.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A crafted item's GameMode block runs while the item has never left the inventory.
- engine: do not reproduce: the fixed behaviour is the target

### C5

- claim: In the original game, StartCombatResponse does not check the other actors involved and makes the first actor speak the line when another should.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: The line is spoken by the actor the conditions select.
- engine: do not reproduce: the fixed behaviour is the target

### C6

- claim: In the original game, reset blocks fire on activators and containers that have an encounter zone each time the player enters their cell, whether or not they are persistent. The list marks this as not fixable and as present in Fallout 3 too.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: Entering the cell twice in a row fires the reset block at most once per real reset.
- engine: unknown: needs observation

### C7

- claim: In the original game, conditions on quests and on dialogue topics are not merged between plugins at run time; the last plugin's set wins, so two mods that add conditions to one topic need a hand-made patch. The list calls this a property and not a fault.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: Two plugins each add a condition to the same topic and both conditions are checked in game.
- engine: unknown: needs observation

**Actors and AI**

### C8

- claim: In the original game, caution or combat state does not always clear when the player moves to a cell without alerted actors, and can stay on after every enemy is dead, sometimes until a save is loaded. The list says one extender fixes part of it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: After all hostile actors are dead and the player changes cell, the state always clears within a few seconds.
- engine: do not reproduce: the fixed behaviour is the target

### C9

- claim: In the original game, an enchantment on armour worn by a non-player actor is applied again each time the actor is loaded, and the applications add up without limit.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: The magnitude of the armour's effect on an actor is the same after the actor has been unloaded and loaded ten times.
- engine: do not reproduce: the fixed behaviour is the target

### C10

- claim: In the original game, the game setting iSneakLevelBonus works the wrong way when the player's level is above the other actor's: the product becomes negative and sneaking past that actor gets harder.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: With a positive iSneakLevelBonus, detection of a player of higher level is lower than of a player of equal level, all else the same.
- engine: do not reproduce: the fixed behaviour is the target

### C11

- claim: In the original game, packages of the kinds sleep, find, patrol and eat are often not carried out properly unless the player is in the cell, comes through a load door or fast travels, whatever the package's low-level processing flag says. The list says Fallout 3 does this right.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: An actor in an unloaded cell with such a package is found at the package's place and state when the player arrives on foot.
- engine: do not reproduce: the fixed behaviour is the target

### C12

- claim: In the original game, an actor with a package to lock or unlock doors does not check who owns the doors of its cell and locks doors owned by others.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: The actor leaves a door owned by another actor unlocked.
- engine: do not reproduce: the fixed behaviour is the target

### C13

- claim: In the original game, the once-a-day flag of a dialogue package works unreliably.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A dialogue package with the flag runs exactly once per game day over ten days.
- engine: do not reproduce: the fixed behaviour is the target

### C14

- claim: In the original game, the idle chooser tends to pick the same idle animation over and over where several qualify.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: Over 100 picks among four equally valid idles each is chosen roughly a quarter of the time.
- engine: do not reproduce: the fixed behaviour is the target

### C15

- claim: In the original game, when a levelled list holds an actor that is itself a template for others, that entry is chosen nearly every time. Fallout 3 does not do this.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: Over 100 rolls of a list of four entries of equal level, the template entry is chosen about 25 times.
- engine: do not reproduce: the fixed behaviour is the target

### C16

- claim: In the original game, some time after a session starts, actors with the aggro-radius flag stop running their packages while the player is near, even when they are not hostile.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: After two hours of play such an actor next to the player still follows its package.
- engine: do not reproduce: the fixed behaviour is the target

### C17

- claim: In the original game, creature attacks count as neither melee nor unarmed, so a perk that lowers damage from melee and unarmed attacks does not lower damage from creatures.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A creature's hit on a player with such a perk does less damage than without it.
- engine: do not reproduce: the fixed behaviour is the target

### C18

- claim: In the original game, sounds played by dialogue lines have no cool-down, so a creature hit by an automatic weapon repeats its hit sound for every hit.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A creature hit ten times in one second plays fewer than ten hit sounds.
- engine: do not reproduce: the fixed behaviour is the target

### C19

- claim: In the original game, creatures playing idles in other cells can sometimes be heard from the player's cell.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: No idle sound of an actor outside the loaded area is ever audible.
- engine: do not reproduce: the fixed behaviour is the target

**Physics and placement**

### C20

- claim: In the original game, movable objects teleport oddly in cells where both the cell content and a mesh reach beyond the bounds of the physics world. The same happens when a movable static placed outside those bounds is enabled with the enable state opposite to the player's. Fallout 3 shares this.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A movable object in such a cell stays where physics puts it.
- engine: do not reproduce: the fixed behaviour is the target

### C21

- claim: In the original game, actors and projectiles sometimes ignore collision or bounds while they are outside the camera's view or while a cell is first loading.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: An actor outside the view volume never passes through collision geometry.
- engine: do not reproduce: the fixed behaviour is the target

### C22

- claim: In the original game, the restitution value of a collision shape has almost no effect: objects bounce only rarely, when a narrow part hits the ground at a certain angle. Fallout 3 does this right.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A ball mesh with high restitution dropped from two metres bounces visibly every time.
- engine: do not reproduce: the fixed behaviour is the target

### C23

- claim: In the original game, movable objects (the list names placed mines) jump to the world position (0, 0) when a cell two grid steps away is loaded for the first time.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A placed mine keeps its position while neighbouring cells load for the first time.
- engine: do not reproduce: the fixed behaviour is the target

### C24

- claim: In the original game, shapes that only the editor should show (collision spheres were seen) occasionally appear in the world. Fallout 3 shares this.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: No editor-only shape is ever drawn in game.
- engine: do not reproduce: the fixed behaviour is the target

**Rendering, models and sound**

### C25

- claim: In the original game, face morph files (EGM) do not load correctly as loose files; they have to be in an archive, or overrides cancel them.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A loose EGM file that replaces an archived one changes the head shape in game.
- engine: do not reproduce: the fixed behaviour is the target

### C26

- claim: In the original game, multibounds flicker in their culling when combined with visibility planes. Room bounds do not flicker in culling, but both show a fault with objects that use alpha.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A multibound next to a visibility plane culls steadily from every camera position.
- engine: do not reproduce: the fixed behaviour is the target

### C27

- claim: In the original game, a projectile that flies a full ballistic path (not hit-scan) leaves no water impact decal even when its impact data set defines one.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: Such a projectile hitting water shows the decal of its impact data set.
- engine: do not reproduce: the fixed behaviour is the target

### C28

- claim: In the original game, a weapon with a looping sound sometimes plays that sound nearby after the game loads a save by itself when the player died. Loading the save again by hand stops it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: After an automatic reload on death no looping weapon sound plays without a weapon firing.
- engine: do not reproduce: the fixed behaviour is the target

### C29

- claim: In the original game, a disabled object with a looping sound sometimes keeps playing it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A disabled sound emitter is always silent.
- engine: do not reproduce: the fixed behaviour is the target

### C30

- claim: In the original game, a reference that is not a talking activator and is made to speak through SetTalkingActivatorActor is heard at full volume at any distance. The list thinks this may be intended; Fallout 3 fades it with distance.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: The voice of such a reference gets quieter as the player walks away.
- engine: unknown: needs observation

### C31

- claim: In the original game, built-in disintegration effects are drawn wrongly when multisampling with transparency multisampling is on. A separate plugin for alpha rendering fixes it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: With transparency multisampling on, a disintegration looks the same as with it off.
- engine: do not reproduce: the fixed behaviour is the target

### C32

- claim: In the original game, objects whose light comes from the exterior emittance setting turn black when the region changes. A separate plugin fixes it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: Such an object keeps its light across a region border.
- engine: do not reproduce: the fixed behaviour is the target

### C33

- claim: In the original game, the first-person weapon model jitters when aiming down the sights far from the origin of the world. A separate plugin fixes it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: Sights are steady at a far corner of the world map.
- engine: do not reproduce: the fixed behaviour is the target

### C34

- claim: In the original game, animated distant stand-ins of objects stop working properly in the outermost ring of loaded cells. A separate plugin for distant objects fixes it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: An animated stand-in in the outermost loaded ring animates like one nearer.
- engine: do not reproduce: the fixed behaviour is the target

**Combat, V.A.T.S. and items**

### C35

- claim: In the original game on the PC, a projectile flagged as targetable in V.A.T.S., such as a thrown grenade, can be selected there but its hit chance is always 0. The list says the console versions work.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A targetable projectile in flight shows a hit chance above 0 on the PC.
- engine: do not reproduce: the fixed behaviour is the target

### C36

- claim: In the original game, armour pieces in a biped model list do not get the list's biped flags applied, which lets a second head item be worn at once. Setting the flags on the armour itself avoids it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: An armour that takes its slot only from the list blocks another item of the same slot.
- engine: do not reproduce: the fixed behaviour is the target

### C37

- claim: In the original game, a projectile's flag that lets it be picked up does nothing when the projectile can stick in objects or pin limbs.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A sticking projectile with the pick-up flag can be taken from where it stuck.
- engine: do not reproduce: the fixed behaviour is the target

### C38

- claim: In the original game, a projectile's fade time is ignored when the projectile can stick in objects or pin limbs.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: A sticking projectile disappears after its fade time.
- engine: do not reproduce: the fixed behaviour is the target

### C39

- claim: In the first release of the original game, a weapon mod that lowers weight took effect only while the weapon was equipped. The list says an official patch fixed it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: In the last official version the carried weight of an unequipped modified weapon is the unmodified weight.
- engine: do not reproduce: the fixed behaviour is the target

### C40

- claim: In the original game, the perk that shows an actor's health and threshold is reported to show a wrong damage threshold, sometimes, for actors that come from a levelled list. The list's own note says the plugin author found nothing wrong.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Seen in the unmodified original: For 50 actors from levelled lists the shown threshold always equals GetActorValue of the damage threshold.
- engine: unknown: needs observation

### C41

- claim: The list also carries a report that impact decals appear only on the first three shape blocks of armour and creatures, and marks it as disproved.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Seen in the unmodified original: A hit on the fourth shape block of an armour leaves no decal while hits on the first three do.
- engine: unknown: needs observation

**Timing and files**

### C42

- claim: In the original game, the number of plugins that can be loaded is cut short because too few file handles are available. The plugin FNV Mod Limit Fix removes this; see file-handle-limit.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The original loads 255 plugins with all their assets without that plugin.
- engine: do not reproduce: the fixed behaviour is the target

### C43

- claim: In the original game, lip movement is tied to the frame rate: above 60 frames a second lips move too fast. The plugin New Vegas Tick Fix corrects it; see timing-and-stutter.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seen in the unmodified original: At 120 frames a second a spoken line's lip movement takes as long as its audio.
- engine: do not reproduce: the fixed behaviour is the target

## Open questions

- Which of these the engine could share at all. Most come from the original's own code paths; each needs only a test that the engine does the stated right thing.
- The list gives no steps to reproduce. Each claim above is a symptom report by the wiki's editors, hence confidence medium at most.
