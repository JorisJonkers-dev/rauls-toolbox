---
topic: engine-bugs-tweaks-crashes
system: original-faults
status: draft
---

# Crashes of the original game that lStewieAl's Tweaks prevents

## Scope

Claims about the original program only: the situations in which the GECK Wiki's engine bug list says the original crashes and lStewieAl's Tweaks does not. For the engine each is a robustness case: the same input must not bring it down. What the plugin does instead is stated where the list says it.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, Engine Bugs (Fallout New Vegas) | https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas) | 2026-12-14 |

## Claims

### C1

- claim: The original game crashes when the player gains experience above level 99.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Experience gained at level 100 is handled.
- engine: do not reproduce: the fixed behaviour is the target

### C2

- claim: The original game crashes when it loads a save made with a larger uGridsToLoad setting than the current one.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A save made at 7 loads with the setting at 5.
- engine: do not reproduce: the fixed behaviour is the target

### C3

- claim: The original game crashes when it loads a disabled object that has a distant stand-in. The plugin prints an error to the console instead.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: A cell with such an object loads.
- engine: do not reproduce: the fixed behaviour is the target

### C4

- claim: The original game crashes when the player looks at a weapon whose mods no longer exist, as after a mod was removed.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The weapon's entry can be viewed.
- engine: do not reproduce: the fixed behaviour is the target

### C5

- claim: The original game crashes when the race of a non-player character cannot be resolved. The plugin falls back to the race with the editor id CaucasianVanilla.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: An actor whose race form is missing loads with some race.
- engine: do not reproduce: the fixed behaviour is the target

### C6

- claim: The original game crashes when a menu entry that lies off screen is clicked by keyboard.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The key press is ignored or scrolls.
- engine: do not reproduce: the fixed behaviour is the target

### C7

- claim: The original game crashes when a quantity menu that was opened with the arrow keys is closed.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The menu closes.
- engine: do not reproduce: the fixed behaviour is the target

### C8

- claim: The original game crashes when it loads a model whose fade node is invalid.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The model is skipped.
- engine: do not reproduce: the fixed behaviour is the target

### C9

- claim: The original game crashes when it loads a model whose master particle system is invalid.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The model is skipped.
- engine: do not reproduce: the fixed behaviour is the target

### C10

- claim: The original game crashes when a controller is reconnected while a terminal is being hacked.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Hacking continues.
- engine: do not reproduce: the fixed behaviour is the target

### C11

- claim: The original game crashes when a Pip-Boy item is equipped while the Pip-Boy opens or closes.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The item is equipped or the request dropped.
- engine: do not reproduce: the fixed behaviour is the target

### C12

- claim: The original game crashes when it loads a model whose collision shape has invalid child nodes.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The model loads without that collision.
- engine: do not reproduce: the fixed behaviour is the target

### C13

- claim: The original game crashes when an explosion happens near some water.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Explosions at any water surface are handled.
- engine: do not reproduce: the fixed behaviour is the target

### C14

- claim: The original game crashes when a save is loaded with a weapon mod item that has a weight.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The save loads.
- engine: do not reproduce: the fixed behaviour is the target

### C15

- claim: The original game crashes when the script function FireWeapon is used with some weapons that reload one round at a time.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The call fires the weapon.
- engine: do not reproduce: the fixed behaviour is the target

### C16

- claim: The original game crashes when it loads some broken face generation files.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The actor loads with a default face.
- engine: do not reproduce: the fixed behaviour is the target

### C17

- claim: The original game crashes when the player moves too fast in exteriors or near multibounds.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Moving at ten times running speed across cell borders loads cells without a crash.
- engine: do not reproduce: the fixed behaviour is the target

### C18

- claim: The original game crashes when the player steals an item whose ownership data is broken.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The item is taken.
- engine: do not reproduce: the fixed behaviour is the target

### C19

- claim: The original game crashes when some severed limbs are pinned by a projectile.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The limb is pinned or left.
- engine: do not reproduce: the fixed behaviour is the target

### C20

- claim: The original game crashes when the player views an item whose list of effects makes too long a text.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The text is cut or wrapped.
- engine: do not reproduce: the fixed behaviour is the target

### C21

- claim: The original game crashes when input is switched between controller and mouse.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Input switches.
- engine: do not reproduce: the fixed behaviour is the target

### C22

- claim: The original game can crash at random after the roulette menu closes.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: Closing the roulette menu a hundred times never crashes.
- engine: do not reproduce: the fixed behaviour is the target

### C23

- claim: The original game crashes when a highlighted actor is unloaded while body-part highlighting is on.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The highlight ends with the actor.
- engine: do not reproduce: the fixed behaviour is the target

### C24

- claim: The original game shows an error about invalid chip data in the casino data list when the slot machine is used.
- tag: documented
- source: https://geckwiki.com/index.php?title=Engine_Bugs_(Fallout_New_Vegas)
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In the original game without the fix: The slot machine opens without that error.
- engine: do not reproduce: the fixed behaviour is the target

## Open questions

- The list gives no models, saves or steps for these crashes. Test inputs have to be made by the testkit from the description (for example a model file with a deliberately broken node).
- Whether the original crashes every time or only sometimes is stated only for the roulette case.
