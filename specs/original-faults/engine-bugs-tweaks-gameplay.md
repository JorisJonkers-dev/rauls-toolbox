---
topic: engine-bugs-tweaks-gameplay
system: original-faults
status: draft
---

# Gameplay faults of the original game that lStewieAl's Tweaks fixes

## Scope

Claims about the original program only: faults in combat, perks, challenges, actors, sound and the world that the GECK Wiki's engine bug list gives as fixed by lStewieAl's Tweaks, including its optional fixes. Menu and input faults are in engine-bugs-tweaks-menus; crashes are in engine-bugs-tweaks-crashes. The engine must not share these faults; the plugin's settings that switch the fixes belong to the Tweaks specs.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Engine Bugs (Fallout New Vegas) | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas) | 2026-12-14 |

## Claims

**Aiming, weapons and action points**

### C1

- claim: In the original game, the camera snaps to the iron-sight position instead of blending to it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Frame by frame, the camera moves to the sight position over several frames.
- engine: do not reproduce: the fixed behaviour is the target

### C2

- claim: In the original game, reload speed and holster speed are wrong after a save is loaded.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Reload time measured right after loading equals the time after re-equipping.
- engine: do not reproduce: the fixed behaviour is the target

### C3

- claim: In the original game, the game setting fActionPointsRunAndGunMult can drive action points below zero.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Action points never read below 0 with that setting at a high value.
- engine: do not reproduce: the fixed behaviour is the target

### C4

- claim: In the original game, action points for a reload are charged when the player only changes weapon.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Changing weapon leaves action points unchanged.
- engine: do not reproduce: the fixed behaviour is the target

### C5

- claim: In the original game, action points for a reload are charged in V.A.T.S. even when the player has too little ammunition to reload.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: With an empty reserve, queuing shots charges no reload cost.
- engine: do not reproduce: the fixed behaviour is the target

### C6

- claim: In the original game, pressing the ammunition-swap key twice quickly fills a weapon that reloads one round at a time completely.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: After a double press the magazine holds no more rounds than were loaded one by one.
- engine: do not reproduce: the fixed behaviour is the target

### C7

- claim: In the original game, automatic weapons that use more than one round per shot do not work properly in V.A.T.S.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A queued burst of such a weapon uses rounds and deals hits as outside V.A.T.S.
- engine: do not reproduce: the fixed behaviour is the target

### C8

- claim: In the original game, V.A.T.S. hit chances are always zero when the chem that steadies aim is active and the weapon's least spread is 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: With both conditions the hit chance of a near target is above 0.
- engine: do not reproduce: the fixed behaviour is the target

### C9

- claim: In the original game, a weapon may be reloaded although its magazine holds more rounds than its size.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: With more rounds loaded than the magazine size, the reload key does nothing.
- engine: do not reproduce: the fixed behaviour is the target

### C10

- claim: In the original game, the game settings fCombatMissileStickDepth and fCombatMissileImpaleDepth are read only for the first projectile of a session.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Changing either setting in mid-session changes how deep the next projectile sticks.
- engine: do not reproduce: the fixed behaviour is the target

### C11

- claim: In the original game, near and far firing sounds of a weapon do not blend properly with distance.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: At the middle distance both sounds are audible at reduced volume.
- engine: do not reproduce: the fixed behaviour is the target

### C12

- claim: In the original game, a weapon with a looping fire sound can stop playing that sound while firing. The plugin lists this fix as optional.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A spinning weapon held on fire for 30 seconds plays its fire sound throughout.
- engine: do not reproduce: the fixed behaviour is the target

### C13

- claim: In the original game, non-player actors and creatures always use one fixed throw animation for thrown weapons and ignore the animation the weapon names.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: An actor throwing a weapon with another attack animation set plays that animation.
- engine: do not reproduce: the fixed behaviour is the target

### C14

- claim: In the original game, a live grenade cannot be planted on a pickpocket target that has ammunition equipped.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The grenade is planted and goes off.
- engine: do not reproduce: the fixed behaviour is the target

### C15

- claim: In the original game, an explosion cannot tear limbs off when the player has the perk that makes kills gorier.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: With that perk an explosion kill can detach a limb.
- engine: do not reproduce: the fixed behaviour is the target

### C16

- claim: In the original game, an explosion pushes actors away from the actor who caused it instead of away from the explosion's centre. The plugin lists this fix as optional.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: An actor standing between the thrower and the blast is pushed toward the thrower.
- engine: do not reproduce: the fixed behaviour is the target

### C17

- claim: In the original game, a creature that has a spell applied gets its damage resistance counted twice.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A creature with resistance 20 and any spell takes damage as with resistance 20.
- engine: do not reproduce: the fixed behaviour is the target

### C18

- claim: In the original game, giving a weapon mod item a weight crashes the game, and the weight shows as 0 in menus.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A weapon mod with weight 1 loads, and shows weight 1.
- engine: do not reproduce: the fixed behaviour is the target

**Perks, challenges and statistics**

### C19

- claim: In the original game, the challenge for disintegration kills counts critical energy kills by any actor and also rises when the player enters a cell holding an ash pile.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The counter changes only on the player's own qualifying kills.
- engine: do not reproduce: the fixed behaviour is the target

### C20

- claim: In the original game, a kill challenge is credited to the weapon the player holds at the moment of death, not to the weapon that did the damage. The plugin lists this fix as optional.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A kill by a thrown explosive while a rifle is held counts for the explosive.
- engine: do not reproduce: the fixed behaviour is the target

### C21

- claim: In the original game, a challenge for crippling a given limb with a given weapon or weapon list counts only when the victim's reaction idle has finished; another shot that interrupts it loses the count.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Crippling a limb and firing again at once still raises the counter.
- engine: do not reproduce: the fixed behaviour is the target

### C22

- claim: In the original game, perk entry points do not apply to the equipped weapon right after the game is loaded.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A perk's reload bonus holds for the first reload after loading.
- engine: do not reproduce: the fixed behaviour is the target

### C23

- claim: In the original game, reading a skill book still uses it up when the skill is already 100.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The book stays in the inventory.
- engine: do not reproduce: the fixed behaviour is the target

### C24

- claim: In the original game, perk changes to chem duration are not shown in the duration the inventory displays.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The displayed duration equals the real one with such a perk.
- engine: do not reproduce: the fixed behaviour is the target

### C25

- claim: In the original game, action point regeneration modifiers do not apply while the player has no weapon equipped.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Regeneration per second is the same with and without a weapon out.
- engine: do not reproduce: the fixed behaviour is the target

### C26

- claim: In the original game, reputation tied to a map marker does not work for markers that a mod's plugin adds.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A mod-added marker with a reputation shows that reputation.
- engine: do not reproduce: the fixed behaviour is the target

### C27

- claim: In the original game, the card game pays the player's winnings twice.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Caps after a win rise by the pot once.
- engine: unknown: needs observation

**Actors and detection**

### C28

- claim: In the original game, idle sounds of weapons held by non-player actors can be heard from any distance.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The idle sound of an actor's weapon fades with distance.
- engine: do not reproduce: the fixed behaviour is the target

### C29

- claim: In the original game, non-player actors holster their weapons even when something has entered their aggro radius.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: An actor with a breached aggro radius keeps its weapon drawn.
- engine: do not reproduce: the fixed behaviour is the target

### C30

- claim: In the original game, bystanders rate the threat of a drawn weapon wrongly.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A bystander reacts to a stronger weapon at least as strongly as to a weaker one.
- engine: do not reproduce: the fixed behaviour is the target

### C31

- claim: In the original game, bumping into a companion while sneaking makes non-player actors detect the player.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Walking into a companion leaves the detection state unchanged.
- engine: do not reproduce: the fixed behaviour is the target

### C32

- claim: In the original game, the health bar setting bHealthBarShowing of the GamePlay section does not cover the actor under the crosshair. The list notes that the setting's name is misleading: the value 1 hides the bar.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: With the setting at 1 no health bar shows for the actor under the crosshair.
- engine: do not reproduce: the fixed behaviour is the target

**Sound and radio**

### C33

- claim: In the original game, radio songs keep their volume during dialogue; only spoken radio lines are lowered.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A song's volume drops when dialogue starts.
- engine: do not reproduce: the fixed behaviour is the target

### C34

- claim: In the original game, the lowered radio volume is not restored when dialogue ends abnormally, for example by loading a save, or when a sub-menu such as barter opens.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: After loading a save from inside dialogue the radio is at normal volume.
- engine: do not reproduce: the fixed behaviour is the target

### C35

- claim: In the original game, activating a crafting bench or a reloading bench plays the sound for a refused activation.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Opening a bench plays no refusal sound.
- engine: do not reproduce: the fixed behaviour is the target

### C36

- claim: In the original game, a newly found radio station pops up a discovery message even when the station is flagged as hidden on the radio list.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A hidden station gives no message.
- engine: do not reproduce: the fixed behaviour is the target

### C37

- claim: In the original game, the radio list does not sort stations that cannot be received to the end; they stand among those that can. The plugin offers an optional change that sorts them last.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original a station out of range is listed after every receivable one.
- engine: unknown: needs observation

**World, movement and rendering**

### C38

- claim: In the original game, a falling player can land on a ledge that is not there.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A fall past a cliff face never stops in mid-air.
- engine: do not reproduce: the fixed behaviour is the target

### C39

- claim: In the original game, with collision switched off from the console, diagonal movement does not work.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Holding forward and strafe together moves along the diagonal.
- engine: do not reproduce: the fixed behaviour is the target

### C40

- claim: In the original game, forcing a lock leaves the movement keys dead after the lock menu closes.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The player can walk at once after forcing a lock.
- engine: do not reproduce: the fixed behaviour is the target

### C41

- claim: In the original game, sun rays are drawn offset from the sun.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The rays start at the sun's disc.
- engine: do not reproduce: the fixed behaviour is the target

### C42

- claim: In the original game, the SpeedTree setting bForceFullLOD set to 1 falls back to 0 when the Pip-Boy is opened.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Trees stay at full detail after the Pip-Boy has been opened once.
- engine: do not reproduce: the fixed behaviour is the target

### C43

- claim: In the original game, aiming during a cinematic kill camera makes the screen flicker.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Holding aim through a kill camera shows no flicker.
- engine: do not reproduce: the fixed behaviour is the target

### C44

- claim: In the original game, the Pip-Boy light effect sometimes stays on when the Pip-Boy is opened.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Opening the Pip-Boy always suspends the light effect.
- engine: do not reproduce: the fixed behaviour is the target

### C45

- claim: In the original game, on screens of 21:9 and wider, the fade to black does not cover the whole screen, and scopes, the lock menu and terminals are zoomed in too far. The plugin lists this fix as optional.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: At 21:9 a fade covers every pixel.
- engine: do not reproduce: the fixed behaviour is the target

### C46

- claim: In the original game, a pickable thrown object such as a ball from a trap shows no pick-up prompt.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The prompt appears when the crosshair is on it.
- engine: do not reproduce: the fixed behaviour is the target

### C47

- claim: In the original game, when writing a save fails nothing tells the player.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A failed save shows a message.
- engine: do not reproduce: the fixed behaviour is the target

## Open questions

- The list gives one line per fault. Conditions such as which weapons, which difficulty or which settings trigger a fault are mostly not stated.
- Whether mods rely on any of these faults (for example the doubled card game payout) is not stated anywhere read; none is assumed to.
