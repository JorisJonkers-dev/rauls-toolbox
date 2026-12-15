---
topic: jip-projectiles
system: script
status: draft
---

# JIP LN NVSE script functions: projectile forms, live projectiles and the impact handler

## Scope

The 26 functions of the JIP LN plugin that the register files under the two projectile families: data of projectile base forms, values of projectiles in flight, mines and detonation timers, and the handler that runs when a projectile hits something.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetProjectileTraitNumeric | https://geckwiki.com/index.php?title=GetProjectileTraitNumeric | 2026-11-21 |
| GECK Wiki, SetProjectileTraitNumeric | https://geckwiki.com/index.php?title=SetProjectileTraitNumeric | 2026-11-21 |
| GECK Wiki, GetProjectileFlag | https://geckwiki.com/index.php?title=GetProjectileFlag | 2026-11-21 |
| GECK Wiki, SetProjectileFlag | https://geckwiki.com/index.php?title=SetProjectileFlag | 2026-11-21 |
| GECK Wiki, GetProjectileExplosion | https://geckwiki.com/index.php?title=GetProjectileExplosion | 2026-11-21 |
| GECK Wiki, SetProjectileExplosion | https://geckwiki.com/index.php?title=SetProjectileExplosion | 2026-11-21 |
| GECK Wiki, GetProjectileLight | https://geckwiki.com/index.php?title=GetProjectileLight | 2026-11-21 |
| GECK Wiki, SetProjectileLight | https://geckwiki.com/index.php?title=SetProjectileLight | 2026-11-21 |
| GECK Wiki, GetProjectileMuzzleFlash | https://geckwiki.com/index.php?title=GetProjectileMuzzleFlash | 2026-11-21 |
| GECK Wiki, SetProjectileMuzzleFlash | https://geckwiki.com/index.php?title=SetProjectileMuzzleFlash | 2026-11-21 |
| GECK Wiki, GetProjectileRefSource | https://geckwiki.com/index.php?title=GetProjectileRefSource | 2026-11-21 |
| GECK Wiki, SetProjectileRefSource | https://geckwiki.com/index.php?title=SetProjectileRefSource | 2026-11-21 |
| GECK Wiki, GetProjectileRefWeapon | https://geckwiki.com/index.php?title=GetProjectileRefWeapon | 2026-11-21 |
| GECK Wiki, SetProjectileRefWeapon | https://geckwiki.com/index.php?title=SetProjectileRefWeapon | 2026-11-21 |
| GECK Wiki, GetProjectileRefDamage | https://geckwiki.com/index.php?title=GetProjectileRefDamage | 2026-11-21 |
| GECK Wiki, SetProjectileRefDamage | https://geckwiki.com/index.php?title=SetProjectileRefDamage | 2026-11-21 |
| GECK Wiki, GetProjectileRefSpeedMult | https://geckwiki.com/index.php?title=GetProjectileRefSpeedMult | 2026-11-21 |
| GECK Wiki, SetProjectileRefSpeedMult | https://geckwiki.com/index.php?title=SetProjectileRefSpeedMult | 2026-11-21 |
| GECK Wiki, GetProjectileRefLifeTime | https://geckwiki.com/index.php?title=GetProjectileRefLifeTime | 2026-11-21 |
| GECK Wiki, GetProjectileRefDistanceTraveled | https://geckwiki.com/index.php?title=GetProjectileRefDistanceTraveled | 2026-11-21 |
| GECK Wiki, GetProjectileRefImpactRef | https://geckwiki.com/index.php?title=GetProjectileRefImpactRef | 2026-11-21 |
| GECK Wiki, GetProjectileRefImpactMaterial | https://geckwiki.com/index.php?title=GetProjectileRefImpactMaterial | 2026-11-21 |
| GECK Wiki, GetMineArmed | https://geckwiki.com/index.php?title=GetMineArmed | 2026-11-21 |
| GECK Wiki, GetDetonationTimer | https://geckwiki.com/index.php?title=GetDetonationTimer | 2026-11-21 |
| GECK Wiki, SetDetonationTimer | https://geckwiki.com/index.php?title=SetDetonationTimer | 2026-11-21 |
| GECK Wiki, SetOnProjectileImpactEventHandler | https://geckwiki.com/index.php?title=SetOnProjectileImpactEventHandler | 2026-11-21 |

## Claims

**Projectile base forms**

### C1

- claim: `GetProjectileTraitNumeric` takes projectile, a base form, and traitID (0 to 14) and returns a float; `SetProjectileTraitNumeric` takes the same and newValue (float). The traits are 0 projectile type, 1 gravity, 2 speed, 3 range, 4 tracer chance, 5 explosion proximity, 6 explosion timer, 7 muzzle flash duration, 8 fade duration, 9 impact force, 10 to 12 rotation about X, Y and Z, 13 bounce multiplier, 14 detection sound level. The projectile types are 1 missile, 2 lobber, 4 beam, 8 flame, 16 continuous beam. The detection sound levels are 0 loud, 1 normal, 2 silent.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetProjectileTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetProjectileTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 0 of a projectile the editor shows as a beam returns a number other than 4.

### C2

- claim: `GetProjectileFlag` takes projectile and flagID (0 to 11) and returns 1 or 0; `SetProjectileFlag` takes the same and newValue (0 or 1). The ids are 0 hitscan, 1 explosion, 2 alternate trigger, 3 muzzle flash, 5 can be disabled, 6 can be picked up, 7 supersonic, 8 critical effect pins limbs, 9 passes through small transparent objects, 10 detonates, 11 rotation. Id 4 is not listed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetProjectileFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetProjectileFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetProjectileFlag` with id 7 and value 1, `GetProjectileFlag` with id 7 returns 0.

### C3

- claim: `GetProjectileExplosion` takes projectile and returns its explosion form, if any; `SetProjectileExplosion` takes projectile and newExplosion, and the example shows that leaving newExplosion out clears it. `GetProjectileLight` takes projectile and returns the light it emits, if any; `SetProjectileLight` takes projectile and light (optional), and without light sets none. `GetProjectileMuzzleFlash` takes Projectile and returns the model path of its muzzle flash as a string; `SetProjectileMuzzleFlash` takes Projectile and NewPath (string).
- tag: documented
- source: https://geckwiki.com/index.php?title=GetProjectileExplosion
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetProjectileExplosion (saved 2026-11-21), https://geckwiki.com/index.php?title=GetProjectileLight (saved 2026-11-21), https://geckwiki.com/index.php?title=SetProjectileLight (saved 2026-11-21), https://geckwiki.com/index.php?title=GetProjectileMuzzleFlash (saved 2026-11-21), https://geckwiki.com/index.php?title=SetProjectileMuzzleFlash (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetProjectileLight` with only the projectile, `GetProjectileLight` still returns a light.

**Projectiles in flight**

### C4

- claim: These are called on a projectile reference that exists in the world at the moment. Such a reference is found by walking the references of the projectile type, or is the calling reference of the impact handler below. `GetProjectileRefSource` returns the reference that fired it; `SetProjectileRefSource` takes newSource, and whoever the projectile hits treats that reference as the attacker. `GetProjectileRefWeapon` returns the weapon base form that fired it; `SetProjectileRefWeapon` takes newWeapon, after which the projectile takes its impact data set, object effect and critical effect from the new weapon, and the page says possibly more.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetProjectileRefSource
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetProjectileRefSource (saved 2026-11-21), https://geckwiki.com/index.php?title=GetProjectileRefWeapon (saved 2026-11-21), https://geckwiki.com/index.php?title=SetProjectileRefWeapon (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: An actor hit by a projectile whose source was changed with `SetProjectileRefSource` turns on the original shooter and not on the new source.

### C5

- claim: `GetProjectileRefDamage` returns as a float the base damage the calling projectile will do on impact, which starts as the base damage of the weapon that fired it; `SetProjectileRefDamage` takes newDamage. `GetProjectileRefSpeedMult` returns the projectile's speed multiplier and `SetProjectileRefSpeedMult` takes newMult; the speed in effect is the base form's speed times the multiplier.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetProjectileRefDamage
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetProjectileRefDamage (saved 2026-11-21), https://geckwiki.com/index.php?title=GetProjectileRefSpeedMult (saved 2026-11-21), https://geckwiki.com/index.php?title=SetProjectileRefSpeedMult (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetProjectileRefDamage` on a projectile whose damage was never set returns a number other than the firing weapon's base damage.

### C6

- claim: `GetProjectileRefLifeTime` returns in seconds of real time how long the calling projectile has existed. `GetProjectileRefDistanceTraveled` returns the distance it has travelled, and is right only for projectiles of the missile type.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetProjectileRefLifeTime
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetProjectileRefDistanceTraveled (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetProjectileRefLifeTime` read twice one second apart on the same projectile gives the same number.

### C7

- claim: `GetProjectileRefImpactRef` returns the reference the calling projectile hit, if any; the result may be no reference and has to be tested before use. `GetProjectileRefImpactMaterial` returns the material type of the solid body hit: 0 stone, 1 dirt, 2 grass, 3 glass, 4 metal, 5 wood, 6 organic, 7 cloth, 8 water, 9 hollow metal. Both are made for use inside the impact handler and are unreliable elsewhere.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetProjectileRefImpactRef
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetProjectileRefImpactMaterial (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Inside the handler, for a projectile that hit a wooden object, the material returned is 4.

**Mines and timers**

### C8

- claim: A mine, by the page's definition, is a projectile that can explode, has the alternate trigger flag and a detonation radius above 0. `GetMineArmed` is called on a projectile reference and returns 1 when it is a mine that is armed, so that an actor coming near sets it off, and 0 in every other case; for mines the player placed it always returns 0 and the page points to `GetMineArmedEx`. `GetDetonationTimer` returns the seconds left until the calling projectile detonates: -1 for a projectile without both the explosion and the alternate trigger flags, and the largest single-precision float, about 3.4 times ten to the power 38, for a mine not yet triggered. `SetDetonationTimer` takes newTime (float); on a live mine not yet triggered it starts the detonation, so the mine explodes when the time is up whatever value was given.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMineArmed
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetDetonationTimer (saved 2026-11-21), https://geckwiki.com/index.php?title=SetDetonationTimer (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetDetonationTimer` on an untriggered mine returns -1.

**Impact handler**

### C9

- claim: `SetOnProjectileImpactEventHandler` takes handlerScript, setORremove (1 or 0) and projectileOrList, a projectile base form or a form list of them. With 1 it registers the script, a user-defined function, to run whenever a projectile of that form hits an object or the terrain; with 0 it removes the registration. The handler gets no arguments; the projectile reference is its calling reference, about to cease to exist, and the reference's position is the point of impact. The source, the weapon, the reference hit and the material are read with the functions above.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnProjectileImpactEventHandler
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A handler registered for one projectile form runs when a projectile of another form hits something.

## Compatibility notes

This project's remarks, not claims of the pages. The handler runs with a reference that is about to end; a rebuild must keep that reference valid for the whole run of the handler.

## Open questions

- What is flag id 4 of a projectile? The page skips it.
- What does `GetProjectileRefDistanceTraveled` return for projectiles that are not missiles?
