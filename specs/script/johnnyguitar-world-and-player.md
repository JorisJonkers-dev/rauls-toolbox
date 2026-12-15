---
topic: johnnyguitar-world-and-player
system: script
status: draft
---

# JohnnyGuitar NVSE script functions: distances to nodes, velocity, cells, the player, weapons, VATS data, the HUD and small helpers

## Scope

Functions of the JohnnyGuitar plugin that measure distances to named nodes of a model, read and set velocity, report on cells, change the player's karma, movement and HUD, hold custom map data and stats, give the time since launch, and read or set weapon models and VATS data. The user interface functions that need a deeper reading are left for later.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Get3DDistanceBetweenNiNodes | https://geckwiki.com/index.php?title=Get3DDistanceBetweenNiNodes | 2026-11-21 |
| GECK Wiki, Get3DDistanceToNiNode | https://geckwiki.com/index.php?title=Get3DDistanceToNiNode | 2026-11-21 |
| GECK Wiki, Get3DDistanceFromHitToNiNode | https://geckwiki.com/index.php?title=Get3DDistanceFromHitToNiNode | 2026-11-21 |
| GECK Wiki, GetLinearVelocity | https://geckwiki.com/index.php?title=GetLinearVelocity | 2026-11-21 |
| GECK Wiki, SetVelEx | https://geckwiki.com/index.php?title=SetVelEx | 2026-11-21 |
| GECK Wiki, IsCellExpired | https://geckwiki.com/index.php?title=IsCellExpired | 2026-11-21 |
| GECK Wiki, IsCellVisited | https://geckwiki.com/index.php?title=IsCellVisited | 2026-11-21 |
| GECK Wiki, RewardKarmaAlt | https://geckwiki.com/index.php?title=RewardKarmaAlt | 2026-11-21 |
| GECK Wiki, SetPlayerMovementFlags | https://geckwiki.com/index.php?title=SetPlayerMovementFlags | 2026-11-21 |
| GECK Wiki, SetDisablePlayerControlsHUDVisibilityFlags | https://geckwiki.com/index.php?title=SetDisablePlayerControlsHUDVisibilityFlags | 2026-11-21 |
| GECK Wiki, GetTimePlayed | https://geckwiki.com/index.php?title=GetTimePlayed | 2026-11-21 |
| GECK Wiki, InitExtraMiscStat | https://geckwiki.com/index.php?title=InitExtraMiscStat | 2026-11-21 |
| GECK Wiki, GetRegionMapName | https://geckwiki.com/index.php?title=GetRegionMapName | 2026-11-21 |
| GECK Wiki, SetRegionMapName | https://geckwiki.com/index.php?title=SetRegionMapName | 2026-11-21 |
| GECK Wiki, GetCustomMapMarkerIcon | https://geckwiki.com/index.php?title=GetCustomMapMarkerIcon | 2026-11-21 |
| GECK Wiki, RemoveNavmeshobstacle | https://geckwiki.com/index.php?title=RemoveNavmeshobstacle | 2026-11-21 |
| GECK Wiki, GetBaseScale | https://geckwiki.com/index.php?title=GetBaseScale | 2026-11-21 |
| GECK Wiki, GetWeaponVATSTraitNumeric | https://geckwiki.com/index.php?title=GetWeaponVATSTraitNumeric | 2026-11-21 |
| GECK Wiki, SetWeaponVATSTraitNumeric | https://geckwiki.com/index.php?title=SetWeaponVATSTraitNumeric | 2026-11-21 |
| GECK Wiki, StopVATSCam | https://geckwiki.com/index.php?title=StopVATSCam | 2026-11-21 |
| GECK Wiki, GetWeapon1stPersonModel | https://geckwiki.com/index.php?title=GetWeapon1stPersonModel | 2026-11-21 |
| GECK Wiki, SetWeapon1stPersonModel | https://geckwiki.com/index.php?title=SetWeapon1stPersonModel | 2026-11-21 |
| GECK Wiki, SetWeaponWorldModelPath | https://geckwiki.com/index.php?title=SetWeaponWorldModelPath | 2026-11-21 |
| GECK Wiki, GetActorMovementFlags | https://geckwiki.com/index.php?title=GetActorMovementFlags | 2026-11-21 |

## Claims

**Nodes and velocity**

### C1

- claim: `Get3DDistanceBetweenNiNodes` is called on a reference and takes ref1, ref2, NiNode1 and NiNode2, the last two being names of nodes in the loaded models, and returns a float: how far apart the two nodes are. The two references may be the same object. `Get3DDistanceToNiNode` takes NiNode, x, y and z and measures from that world point to the named node of the calling reference. `Get3DDistanceFromHitToNiNode` takes NiNode and gives the distance from the place a hit landed to that node of the calling reference; it is meant for a hit script block or the matching event handlers, and for the effect-start block of an ammunition's impact script.
- tag: documented
- source: https://geckwiki.com/index.php?title=Get3DDistanceBetweenNiNodes
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Get3DDistanceToNiNode (saved 2026-11-21), https://geckwiki.com/index.php?title=Get3DDistanceFromHitToNiNode (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The distance between a node and itself on the same reference is not 0.

### C2

- claim: `GetLinearVelocity` is called on a reference and takes nodeName plus three float variables that receive the x, y and z components. It reports the velocity of the physics body, if there is one, attached to the named node of the reference's loaded model. The page is not consistent about the unit: its first sentence says game units per second, and its second says the unit is 0.1 metre per second, which it equates with 7 game units per second. Which of the two a returned 1 means is open.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLinearVelocity
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A resting object returns a non-zero velocity.

### C3

- claim: `SetVelEx` is called on a reference and takes X, Y and Z in one call. The page presents it as the counterpart of `SetVel` with all three axes together, usable directly in scripts.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetVelEx
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The call changes only the first component.

**Cells**

### C4

- claim: `IsCellExpired` takes cell and returns -1 if the player has not visited that cell or is in it right now, 0 if it has not expired, and 1 if it has. A cell expires three days after the player's last visit, or when the interior-reset command is run on it, and is then reset the next time it loads. `IsCellVisited` takes cell and returns 1 if the player has been there. On the very first visit it still returns 0 when called from an event like the cell-enter event, because the list of seen cells is updated only after such events run.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsCellExpired
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsCellVisited (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `IsCellExpired` returns 0 for a cell the player stands in.

**The player**

### C5

- claim: `RewardKarmaAlt` takes value (integer) and is the plain karma reward command without the corner message and sound.
- tag: documented
- source: https://geckwiki.com/index.php?title=RewardKarmaAlt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A corner message shows when karma changes through it.

### C6

- claim: `SetPlayerMovementFlags` (version 5.11) takes an integer and sets the player's movement flags. The numbers are the same as in the movement flag mask of the actor functions of the JIP LN plugin: 1 forward, 2 backward, 4 left, 8 right, 16 turn left, 32 turn right, 256 walking, 512 running, 1024 sneaking, 2048 swimming, 4096 jumping, 8192 flying, 16384 falling, 32768 sliding. It works only in scripts.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetPlayerMovementFlags
- method: read; page saved 2026-11-21; the flag table was compared with https://geckwiki.com/index.php?title=GetActorMovementFlags (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Flag 512 makes the player sneak.

### C7

- claim: `SetDisablePlayerControlsHUDVisibilityFlags`, short form `SetDPCHUDFlags`, takes a mask that decides which parts of the HUD show while the player's controls are disabled. The bits are: 1 AP meter, 2 health meter, 4 radiation meter, 8 enemy health, 16 quest reminder, 32 region location, 64 reticle, 128 sneak meter, 256 messages, 512 info, 1024 subtitles, 2048 hotkeys, 4096 experience meter, 8192 breath meter, 16384 grenade indicator, 32768 crippled limb indicator, 65536 hardcore meters.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetDisablePlayerControlsHUDVisibilityFlags
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mask with only bit 6 set shows the sneak meter.

### C8

- claim: `GetTimePlayed` takes unit (0 milliseconds, the default, 1 seconds, 2 minutes) and returns the time since the game was launched as a float.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTimePlayed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns the played time stored in the save.

### C9

- claim: `InitExtraMiscStat` (version 4.98) takes statName and sets up a custom miscellaneous stat, which is needed for the stat to show in the Pip-Boy. The page says to call it in a main-menu-mode block from a plugin script, and from a file with the game-start prefix when a script runner is used.
- tag: documented
- source: https://geckwiki.com/index.php?title=InitExtraMiscStat
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The stat shows in the Pip-Boy without the call.

**Map data and names**

### C10

- claim: `GetRegionMapName` and `SetRegionMapName` (both version 4.30) read and set the map name of a region as a string; the setter creates the map data when the region has none.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRegionMapName
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetRegionMapName (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The setter fails for a region without map data.

### C11

- claim: `GetCustomMapMarkerIcon` (version 5.17) is called on a reference and takes nothing. It gives the texture file path of that marker's icon: whatever `SetCustomMapMarkerIcon` stored for the marker, and the default icon's path if nothing was stored. It works only in scripts.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCustomMapMarkerIcon
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With none set it returns an empty string.

### C12

- claim: `RemoveNavmeshobstacle` (version 4.70) is called on a reference and removes it from the list of navigation mesh obstacles; its partner `AddNavmeshObstacle` came in the same version.
- tag: documented
- source: https://geckwiki.com/index.php?title=RemoveNavmeshobstacle
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The reference still blocks paths after the call.

### C13

- claim: `GetBaseScale`, also `GetBasedScale`, is called on a reference and takes actor (a base form, optional) and returns the base scale of it, which for an NPC is its base height. Version 5.24 lets it take a base form.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetBaseScale
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The result for an NPC is the current scale after a scale command.

**Weapons and VATS**

### C14

- claim: `GetWeaponVATSTraitNumeric` takes weapon and traitID (1 to 5) and returns a float; `SetWeaponVATSTraitNumeric` takes newValue. The traits: 1 skill, 2 damage multiplier, 3 action points, 4 silent, 5 mod required.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeaponVATSTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeaponVATSTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 0 is accepted.

### C15

- claim: `StopVATSCam` forces the VATS camera to stop.
- tag: documented
- source: https://geckwiki.com/index.php?title=StopVATSCam
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The camera keeps playing.

### C16

- claim: `GetWeapon1stPersonModel` takes Weapon and traitID (0 to 7) and returns the first-person model form of the weapon. `SetWeapon1stPersonModel` takes newModel, and clears the model when it is left out. Trait 0 is the base model; 1, 2 and 4 the models with weapon mod 1, 2 and 3 alone; 3 mods 1 and 2; 5 mods 1 and 3; 6 mods 2 and 3; 7 all three mods. `SetWeaponWorldModelPath` takes weapon and path, relative to the meshes folder of the data folder, and sets the world model.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeapon1stPersonModel
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeapon1stPersonModel (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWeaponWorldModelPath (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 4 is the model for mods 1 and 2.

**Compatibility notes**

### C17

- claim: The pages give node names as strings and number the weapon mod models themselves. Design note of this project, not a statement of the pages: the node names are names inside model files that the engine reads as data, so a rebuild that loads models with other internal names must map the node names that scripts of mods use; neither the node names nor the mod numbering depends on the width of form ids.
- tag: documented
- source: https://geckwiki.com/index.php?title=Get3DDistanceToNiNode
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page names a node that a model does not hold.

## Open questions

- Which node names a model offers: the pages give none and the model files are not documents.
- What the hit distance function returns when called outside the three contexts it names.
- Whether `SetVelEx` replaces the whole velocity or adds to it.
- What `SetPlayerMovementFlags` returns: its syntax line gives a float.
- The opcodes of these functions. The reference pages state none.
