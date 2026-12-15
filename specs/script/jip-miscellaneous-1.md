---
topic: jip-miscellaneous-1
system: script
status: draft
---

# JIP LN NVSE script functions: miscellaneous, part 1: game state, time, the player, the reticle, gravity and navigation meshes

## Scope

The first half of the plugin's miscellaneous category that was not specified before: switches and readings of the game state (frozen time, difficulty, hours and days, hardcore needs), the player's state and toggles, what the reticle points at, light and terrain at a point, gravity, and the clearing of dead actors and the switching of navigation meshes. Part 2 holds forms, idle animations, textures, worldspace flags, playable marks, armour and weapon condition penalties and the key and control event handlers. The array-joining function and the console functions of this category are in the utility file.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, FreezeTime | https://geckwiki.com/index.php?title=FreezeTime | 2026-11-21 |
| GECK Wiki, GetGameDifficulty | https://geckwiki.com/index.php?title=GetGameDifficulty | 2026-11-21 |
| GECK Wiki, SetGameDifficulty | https://geckwiki.com/index.php?title=SetGameDifficulty | 2026-11-21 |
| GECK Wiki, GetGameDaysPassed | https://geckwiki.com/index.php?title=GetGameDaysPassed | 2026-11-21 |
| GECK Wiki, GetGlobalTimeMultiplier | https://geckwiki.com/index.php?title=GetGlobalTimeMultiplier | 2026-11-21 |
| GECK Wiki, SetGameHour | https://geckwiki.com/index.php?title=SetGameHour | 2026-11-21 |
| GECK Wiki, ToggleHardcoreTracking | https://geckwiki.com/index.php?title=ToggleHardcoreTracking | 2026-11-21 |
| GECK Wiki, GetHardcoreTracking | https://geckwiki.com/index.php?title=GetHardcoreTracking | 2026-11-21 |
| GECK Wiki, GetHardcoreStageEffect | https://geckwiki.com/index.php?title=GetHardcoreStageEffect | 2026-11-21 |
| GECK Wiki, SetHardcoreStageEffect | https://geckwiki.com/index.php?title=SetHardcoreStageEffect | 2026-11-21 |
| GECK Wiki, GetHardcoreStageThreshold | https://geckwiki.com/index.php?title=GetHardcoreStageThreshold | 2026-11-21 |
| GECK Wiki, SetHardcoreStageThreshold | https://geckwiki.com/index.php?title=SetHardcoreStageThreshold | 2026-11-21 |
| GECK Wiki, GetAlwaysRun | https://geckwiki.com/index.php?title=GetAlwaysRun | 2026-11-21 |
| GECK Wiki, GetAutoMove | https://geckwiki.com/index.php?title=GetAutoMove | 2026-11-21 |
| GECK Wiki, GetPCDetectionState | https://geckwiki.com/index.php?title=GetPCDetectionState | 2026-11-21 |
| GECK Wiki, GetPCFastTravelled | https://geckwiki.com/index.php?title=GetPCFastTravelled | 2026-11-21 |
| GECK Wiki, GetPCLastExteriorDoor | https://geckwiki.com/index.php?title=GetPCLastExteriorDoor | 2026-11-21 |
| GECK Wiki, GetPCUsingIronSights | https://geckwiki.com/index.php?title=GetPCUsingIronSights | 2026-11-21 |
| GECK Wiki, GetPCUsingScope | https://geckwiki.com/index.php?title=GetPCUsingScope | 2026-11-21 |
| GECK Wiki, GetPipboyRadio | https://geckwiki.com/index.php?title=GetPipboyRadio | 2026-11-21 |
| GECK Wiki, IsInKillCam | https://geckwiki.com/index.php?title=IsInKillCam | 2026-11-21 |
| GECK Wiki, ToggleImmortalMode | https://geckwiki.com/index.php?title=ToggleImmortalMode | 2026-11-21 |
| GECK Wiki, TogglePlayerSneaking | https://geckwiki.com/index.php?title=TogglePlayerSneaking | 2026-11-21 |
| GECK Wiki, ToggleFirstPerson | https://geckwiki.com/index.php?title=ToggleFirstPerson | 2026-11-21 |
| GECK Wiki, ToggleCameraCollision | https://geckwiki.com/index.php?title=ToggleCameraCollision | 2026-11-21 |
| GECK Wiki, RewardXPExact | https://geckwiki.com/index.php?title=RewardXPExact | 2026-11-21 |
| GECK Wiki, GetReticlePos | https://geckwiki.com/index.php?title=GetReticlePos | 2026-11-21 |
| GECK Wiki, GetReticlePosAlt | https://geckwiki.com/index.php?title=GetReticlePosAlt | 2026-11-21 |
| GECK Wiki, GetReticleRange | https://geckwiki.com/index.php?title=GetReticleRange | 2026-11-21 |
| GECK Wiki, GetReticleNode | https://geckwiki.com/index.php?title=GetReticleNode | 2026-11-21 |
| GECK Wiki, GetReticleTargetLimb | https://geckwiki.com/index.php?title=GetReticleTargetLimb | 2026-11-21 |
| GECK Wiki, GetLightAmountAtPoint | https://geckwiki.com/index.php?title=GetLightAmountAtPoint | 2026-11-21 |
| GECK Wiki, GetTerrainHeight | https://geckwiki.com/index.php?title=GetTerrainHeight | 2026-11-21 |
| GECK Wiki, GetLocalGravity | https://geckwiki.com/index.php?title=GetLocalGravity | 2026-11-21 |
| GECK Wiki, SetLocalGravityVector | https://geckwiki.com/index.php?title=SetLocalGravityVector | 2026-11-21 |
| GECK Wiki, GetAnglesBetweenPoints | https://geckwiki.com/index.php?title=GetAnglesBetweenPoints | 2026-11-21 |
| GECK Wiki, ClearDeadActors | https://geckwiki.com/index.php?title=ClearDeadActors | 2026-11-21 |
| GECK Wiki, DisableNavMeshAlt | https://geckwiki.com/index.php?title=DisableNavMeshAlt | 2026-11-21 |
| GECK Wiki, EnableNavMeshAlt | https://geckwiki.com/index.php?title=EnableNavMeshAlt | 2026-11-21 |

## Claims

**Time and difficulty**

### C1

- claim: `FreezeTime` takes toggle (1 or 0), which is optional, and returns 1 when the mode is on, 0 when off. The mode stops the game clock and halts every animation and all physics apart from the player's own. The page lists further effects seen while it is on. Sleeping, waiting and fast travel still advance the clock. Timed actor effects and consumables stand still, and so do effect scripts, while quest and object scripts carry on. The hardcore needs do not progress. Weapons that regenerate ammunition keep doing so. Cell changes do not refresh lighting or image-space modifiers. The page says more effects are likely. With no argument the function changes nothing and just reports the state. The state lasts for the session and is not written to the save.
- tag: documented
- source: https://geckwiki.com/index.php?title=FreezeTime
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Hardcore needs grow while the mode is on, or the mode is still on after a save is loaded in a new session.

### C2

- claim: `FreezeTime` has faults in the original, per its page. Ending the freeze inside the extender's load-game event crashes the game. Ending it can also make the console menu crash. And a cell the player enters during a freeze does not load all of its content correctly.
- tag: documented
- source: https://geckwiki.com/index.php?title=FreezeTime
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Unfreezing inside the load-game event does not crash the original.
- engine: do not reproduce: the fixed behaviour is the target

### C3

- claim: `GetGameDifficulty` takes nothing and returns the difficulty as an integer from 0 (very easy) to 4 (very hard). It works in scripts and in conditions. `SetGameDifficulty` takes difficulty (integer from 0 to 4) and sets it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGameDifficulty
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetGameDifficulty (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A call to set 4 followed by the getter returns another number.

### C4

- claim: `GetGameDaysPassed` takes year, month and day, all optional integers, and returns a float: the precise count of game days since that calendar date. With no arguments it counts from the 13th of October 2281, which the page writes as 10/13/81. Months here run 1 to 12, whereas the game's own month global starts at 0. The page prefers this function to the days-passed global, which it calls highly unreliable. Under a mod that shifts the starting date, the Tale of Two Wastelands for one, the arguments must be set to year 2277, month 8, day 17, or the result may go negative.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGameDaysPassed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call with the defaults in a game that began on that date returns a negative number.

### C5

- claim: `GetGlobalTimeMultiplier`, short form `ggtm`, takes nothing and returns a float: the current global time multiplier, the quantity `SetGlobalTimeMultiplier` writes. The player's turbo mode and VATS also move it. A read in menu mode gives the game-mode value unchanged, although time scaling does nothing in menus. Three events put the multiplier back to 1: loading a save, opening the dialogue menu, closing the VATS menu. The function came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetGlobalTimeMultiplier
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The value is still 0.5 after a save is loaded in which it was 0.5.

### C6

- claim: `SetGameHour` takes gameHour (float). It sets the hour of day and can also move time forward by whole days when the number exceeds 24, and it does so without disturbing the related time globals. The page lists a danger: if the time scale global has been changed from its default of 30, the game may hang or crash.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetGameHour
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With the time scale at 30 the call leaves the other time globals inconsistent.

**Hardcore needs**

### C7

- claim: `ToggleHardcoreTracking` takes toggleON (1 or 0). It pauses or resumes the time-driven growth of the four survival needs: radiation, thirst, hunger and sleep loss. `GetHardcoreTracking` takes nothing and returns 1 while that growth is active and 0 while it is paused.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleHardcoreTracking
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetHardcoreTracking (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With tracking switched off, hunger grows with time.

### C8

- claim: `GetHardcoreStageEffect` takes hcStageId (a form) and returns the sickness effect tied to that need stage; `SetHardcoreStageEffect` takes hcStage and sicknessEff and changes it. `GetHardcoreStageThreshold` takes hcStage and returns the threshold of the stage as an integer; `SetHardcoreStageThreshold` takes hcStage and threshold (integer). The stages are those of the four needs.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHardcoreStageEffect
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetHardcoreStageEffect (saved 2026-11-21), https://geckwiki.com/index.php?title=GetHardcoreStageThreshold (saved 2026-11-21), https://geckwiki.com/index.php?title=SetHardcoreStageThreshold (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting a threshold, the sickness starts at the old one.

**The player**

### C9

- claim: `GetAlwaysRun` and `GetAutoMove` take nothing and return 1 when the player's always-run mode, respectively the auto-move mode, is on. Both work in scripts and in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAlwaysRun
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetAutoMove (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result is 0 while always run is on.

### C10

- claim: `GetPCDetectionState` takes nothing and returns the player's detection state as an integer: -1 in the main menu or on a load screen, 0 hidden, 1 caution, 2 detected, 3 danger. The player does not have to crouch to read 0. It works in conditions. The page warns that inside a weapon-fire event handler the value may lag behind the shot; reading it a few frames afterwards through `CallAfterFrames` gives the expected result.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPCDetectionState
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In a load screen the function returns 0.

### C11

- claim: `GetPCFastTravelled` takes nothing and returns 1 if the player has travelled by the map since the same script last asked, otherwise 0.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPCFastTravelled
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A second call with no travel in between still returns 1.

### C12

- claim: `GetPCLastExteriorDoor` takes nothing and returns a reference to the exterior door the player most recently used.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPCLastExteriorDoor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result is an interior door.

### C13

- claim: `GetPCUsingIronSights` returns 1 while the player holds up a firearm or other ranged weapon and an iron-sights animation is playing, in first or third person. `GetPCUsingScope` returns 1 while the player looks through a weapon scope. Both work in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPCUsingIronSights
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetPCUsingScope (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The scope function returns 1 while the player aims over iron sights.

### C14

- claim: `GetPipboyRadio` takes nothing and returns the station now playing on the Pip-Boy, a talking activator reference, or 0 when the radio is off. As a condition it behaves differently: it gives 0 when nothing plays, and otherwise 1 or 0 according to whether the playing station is the one passed to it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPipboyRadio
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The condition form returns the station reference.

### C15

- claim: `IsInKillCam` takes nothing and returns 1 while a kill camera cutscene plays; it works in conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsInKillCam
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 1 outside a kill camera.

### C16

- claim: `ToggleImmortalMode` takes setMode, which is optional, and returns the mode now in force. Mode 0 is off. Mode 1 lets the player be hurt but never below 1 health point. Mode 2 blocks all health and limb damage. With no argument nothing changes and the current mode is returned.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleImmortalMode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In mode 1 the player's health reaches 0 and the player dies.

### C17

- claim: `TogglePlayerSneaking` takes sneakMode (1 or 0) and switches the player's sneak state on or off. `ToggleFirstPerson` takes firstPerson: 1 gives the first-person view, 0 the third-person view. `ToggleCameraCollision` takes toggle, optional, and switches the collision volume of the player's camera on or off and returns the resulting state; with no argument it only reports it.
- tag: documented
- source: https://geckwiki.com/index.php?title=TogglePlayerSneaking
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ToggleFirstPerson (saved 2026-11-21), https://geckwiki.com/index.php?title=ToggleCameraCollision (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The camera function without an argument changes the collision state.

### C18

- claim: `RewardXPExact` takes xpAmount (integer) and gives exactly that much experience, unlike the plain reward command, with no modifiers applied.
- tag: documented
- source: https://geckwiki.com/index.php?title=RewardXPExact
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A perk that raises experience gain changes the amount given.

**The reticle**

### C19

- claim: `GetReticlePos` takes nothing and returns an array with the x, y and z of the spot under the crosshair, in that order, or the null array when no valid spot exists. `GetReticlePosAlt` takes three script variables, stores the coordinates in them, and returns 1 for a valid spot and 0 otherwise. `GetReticleRange` returns how far that spot is from the player in game units, or -1 when there is no valid spot.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetReticlePos
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetReticlePosAlt (saved 2026-11-21), https://geckwiki.com/index.php?title=GetReticleRange (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The range function returns 0 for an invalid point.

### C20

- claim: `GetReticleNode` takes maxRange (float) and returns, as a string, the name of the scene-graph node the crosshair points at; added in version 56.08. `GetReticleTargetLimb` takes maxRange and returns an integer index of the body part of the actor under the crosshair; added in version 57.30. The page lists the indices as -1 for none, 0 torso, 1 and 2 the heads, 3 and 4 the left arm, 5 and 6 the right arm, 7 to 9 the left leg, 10 to 12 the right leg, 13 brain and 14 hand or weapon.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetReticleNode
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetReticleTargetLimb (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Either function is rejected by a version at or above the one given.

**World queries**

### C21

- claim: `GetLightAmountAtPoint` takes posX, posY and posZ (floats) and returns a float giving the lighting of that point in the cell or worldspace the player is in: 0 is complete darkness and 100 is fully lit.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLightAmountAtPoint
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result for a point in a sealed dark room is above 0 with no lights.

### C22

- claim: `GetTerrainHeight` takes xCoord and yCoord (floats), worldspace coordinates of the kind `GetPos` gives, and returns the terrain surface height at that spot of the exterior worldspace the player is in. Coordinates beyond every loaded cell give 0. Surfaces other than terrain, such as objects, are not considered.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTerrainHeight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The result on a coordinate under a building roof is the roof's height.

### C23

- claim: `GetLocalGravity` takes axis (X, Y or Z) and returns the gravitational acceleration along it for the current cell, in game units per second squared; version 36.00. The X and Y values are zero unless `SetLocalGravityVector` was used. `SetLocalGravityVector` takes xGravity, yGravity and zGravity; version 36.00. Downward pull is a negative number, the usual case; the function accepts positive numbers too. Scope depends on where the call is made. Outdoors the new gravity holds in all exterior cells and stays until the function is called again. Indoors it holds for the one cell and ends when that cell is loaded again.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLocalGravity
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetLocalGravityVector (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Gravity set in one interior cell is still in force in another interior cell.

### C24

- claim: `GetAnglesBetweenPoints` takes x0, y0, z0, x1, y1, z1 (floats) and two script variables, and writes into them the pitch about the X axis and the yaw about the Z axis between the two points.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAnglesBetweenPoints
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two points at the same height give a non-zero pitch.

**Dead actors and navigation meshes**

### C25

- claim: `ClearDeadActors` takes one integer, 0 or 1. It removes the dead actors of the loaded area, sparing any that carry a quest item or whose base form is flagged as a quest item. The page credits JohnnyGuitar with the argument: 1 also spares actors with the respawn flag. The function works only in scripts. The page cautions that it can disable characters that should stay, such as ones that respawn.
- tag: documented
- source: https://geckwiki.com/index.php?title=ClearDeadActors
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A dead actor carrying a quest item is cleared.

### C26

- claim: `DisableNavMeshAlt` and `EnableNavMeshAlt` take navMesh as a reference, where the plain commands take a form id written as a string. How a script names the mesh depends on the kind of cell. An interior mesh persists, and its editor id goes straight into the call. An exterior mesh does not persist: the script first fetches it into a reference variable, in the page's example with the form-from-mod function, given the mod's file name and the mesh's id without its load-order part.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableNavMeshAlt
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=EnableNavMeshAlt (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An editor id of an exterior navigation mesh works.

**Compatibility notes**

### C27

- claim: The id handed over for an exterior navigation mesh leaves out the load-order part; the page gives as the reason that a mod's index in the load order differs between setups, and the mod's file name settles it at the call. Design note of this project, not a statement of the page: with wide form ids (ADR 0049) the same call form has to keep working.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableNavMeshAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page gives an exterior navigation mesh id of more than 24 bits to the function.

## Open questions

- What `FreezeTime` does for the fade of a new cell or for sound; the page lists effects it observed and says there are more.
- The clamp in the armour penalty formula: the page's expression for it is garbled.
- Whether `GetPCFastTravelled` keeps its mark per calling script or per script object.
- Whether `ToggleImmortalMode` and `TogglePlayerSneaking` are stored in the save; the pages are silent.
- Which numbers `GetReticleTargetLimb` returns for each limb of an actor.
- The opcodes of these functions. The reference pages state none.
