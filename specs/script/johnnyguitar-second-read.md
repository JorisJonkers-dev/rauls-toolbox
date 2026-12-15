---
topic: johnnyguitar-second-read
system: script
status: draft
---

# JohnnyGuitar NVSE script functions whose pages touch the inside of the plugin

## Scope

Four functions of JohnnyGuitar NVSE whose reference pages say something about how the plugin works inside the game's program, or print their values in the form of a program listing. They are kept in this file so that a second reader can check that only behaviour was taken from those pages.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, ModNthTempEffectTimeLeft | https://geckwiki.com/index.php?title=ModNthTempEffectTimeLeft | 2026-11-21 |
| GECK Wiki, GetHUDVisibilityOverride | https://geckwiki.com/index.php?title=GetHUDVisibilityOverride | 2026-11-21 |
| GECK Wiki, SetHUDVisibilityOverride | https://geckwiki.com/index.php?title=SetHUDVisibilityOverride | 2026-11-21 |
| GECK Wiki, IsHostilesNearby | https://geckwiki.com/index.php?title=IsHostilesNearby | 2026-11-21 |

## Claims

**Effect time**

### C1

- claim: `ModNthTempEffectTimeLeft` is called on an actor and takes index (integer) and modifier (float); it changes the time left of the actor's temporary effect at that index by the modifier and returns 1 on success, else 0. The index is the place of the effect in what `GetTempEffects` returned, and that function has to be called first, in the same frame. A negative modifier shortens the remaining time. The page warns that the time left cannot safely be raised by more than the time the effect has already run: beyond that the result is undefined.
- tag: documented
- source: https://geckwiki.com/index.php?title=ModNthTempEffectTimeLeft
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A modifier of -5 on an effect with 60 seconds left leaves it with 60 or more.
- engine: do not reproduce: the fixed behaviour is the target. A rebuild keeps the remaining time within the effect's duration when the modifier asks for more.

**HUD visibility**

### C2

- claim: `GetHUDVisibilityOverride` takes nothing and returns the HUD visibility flags as an integer; `SetHUDVisibilityOverride` takes iVisFlags (integer) and sets them. A set bit shows its element. The bits are 0 action points, 1 hit points, 2 radiation meter, 3 enemy health, 4 quest reminder, 5 region and location, 6 centre of the reticle, 7 sneak meter, 8 messages, 9 info (the prompt under the crosshair), 10 subtitles, 11 hotkeys, 12 experience meter, 13 breath meter, 14 explosive positioning, 15 crippled limb indicator, 16 hardcore mode. 0 hides everything and 131071 shows everything. The page asks mods to read the value first and change only their own bits. Some elements do not vanish at once: the radiation meter stays until a menu was opened and closed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetHUDVisibilityOverride
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetHUDVisibilityOverride (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetHUDVisibilityOverride 0`, `GetHUDVisibilityOverride` returns a number other than 0.

**Hostiles**

### C3

- claim: `IsHostilesNearby` takes nothing and returns 1 when hostile actors are near the player, else 0. It is the game's own test, the one made when the player asks to sleep or wait, and the greatest distance comes from two game settings, one for exteriors and one for interiors (`fHostileActorExteriorDistance`, `fHostileActorInteriorDistance`).
- tag: documented
- source: https://geckwiki.com/index.php?title=IsHostilesNearby
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: It returns 0 in a situation where the game refuses to let the player wait because enemies are near.

## Open questions

- Does `SetHUDVisibilityOverride` last across a save and load?
