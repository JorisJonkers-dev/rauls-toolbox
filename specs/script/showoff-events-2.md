---
topic: showoff-events-2
system: script
status: draft
---

# ShowOff xNVSE event handlers: combat, projectiles, quests and the interface

## Scope

The event handlers of the ShowOff plugin that concern combat, projectiles, quests, player statistics and the interface: firing a weapon, explosion hits, projectile creation and destruction, holstering, quest objectives, disposition changes, misc stat changes, the point of view, corner messages and the remaining events. The inventory and activation events are in showoff-events-1. How handlers are registered, filtered and prioritised is in xnvse-events-1; this file states only what each ShowOff event passes and what a handler may change.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, ShowOff:OnFireWeapon | https://geckwiki.com/index.php?title=ShowOff:OnFireWeapon&oldid=34210 | 2026-11-21 |
| GECK Wiki, ShowOff:OnExplosionHit | https://geckwiki.com/index.php?title=ShowOff:OnExplosionHit&oldid=34723 | 2026-11-21 |
| GECK Wiki, ShowOff:OnExplosionHitAnyRef | https://geckwiki.com/index.php?title=ShowOff:OnExplosionHitAnyRef&oldid=34726 | 2026-11-21 |
| GECK Wiki, ShowOff:OnPreProjectileCreate | https://geckwiki.com/index.php?title=ShowOff:OnPreProjectileCreate&oldid=38942 | 2026-11-21 |
| GECK Wiki, ShowOff:OnPreProjectileExplode | https://geckwiki.com/index.php?title=ShowOff:OnPreProjectileExplode&oldid=34870 | 2026-11-21 |
| GECK Wiki, ShowOff:OnProjectileCreate | https://geckwiki.com/index.php?title=ShowOff:OnProjectileCreate&oldid=38938 | 2026-11-21 |
| GECK Wiki, ShowOff:OnProjectileDestroy | https://geckwiki.com/index.php?title=ShowOff:OnProjectileDestroy&oldid=32396 | 2026-11-21 |
| GECK Wiki, ShowOff:OnProjectileImpact | https://geckwiki.com/index.php?title=ShowOff:OnProjectileImpact&oldid=32397 | 2026-11-21 |
| GECK Wiki, ShowOff:OnWeaponHolster | https://geckwiki.com/index.php?title=ShowOff:OnWeaponHolster&oldid=35301 | 2026-11-21 |
| GECK Wiki, ShowOff:OnWeaponUnholster | https://geckwiki.com/index.php?title=ShowOff:OnWeaponUnholster&oldid=35302 | 2026-11-21 |
| GECK Wiki, ShowOff:OnCompleteObjective | https://geckwiki.com/index.php?title=ShowOff:OnCompleteObjective&oldid=34076 | 2026-11-21 |
| GECK Wiki, ShowOff:OnDisplayObjective | https://geckwiki.com/index.php?title=ShowOff:OnDisplayObjective&oldid=34077 | 2026-11-21 |
| GECK Wiki, ShowOff:OnQuestAdded | https://geckwiki.com/index.php?title=ShowOff:OnQuestAdded&oldid=34075 | 2026-11-21 |
| GECK Wiki, ShowOff:OnChallengeProgress | https://geckwiki.com/index.php?title=ShowOff:OnChallengeProgress&oldid=38945 | 2026-11-21 |
| GECK Wiki, ShowOff:OnDispositionChange | https://geckwiki.com/index.php?title=ShowOff:OnDispositionChange&oldid=33104 | 2026-11-21 |
| GECK Wiki, ShowOff:OnPCMiscStatChange | https://geckwiki.com/index.php?title=ShowOff:OnPCMiscStatChange&oldid=35256 | 2026-11-21 |
| GECK Wiki, ShowOff:OnMenuCreate | https://geckwiki.com/index.php?title=ShowOff:OnMenuCreate&oldid=38944 | 2026-11-21 |
| GECK Wiki, ShowOff:OnPlayerJump | https://geckwiki.com/index.php?title=ShowOff:OnPlayerJump&oldid=38949 | 2026-11-21 |
| GECK Wiki, ShowOff:OnPOVChange | https://geckwiki.com/index.php?title=ShowOff:OnPOVChange&oldid=39096 | 2026-11-21 |
| GECK Wiki, ShowOff:OnQueueCornerMessage | https://geckwiki.com/index.php?title=ShowOff:OnQueueCornerMessage&oldid=40710 | 2026-11-21 |
| GECK Wiki, ShowOff:OnShowCornerMessage | https://geckwiki.com/index.php?title=ShowOff:OnShowCornerMessage&oldid=40711 | 2026-11-21 |

## Claims

**Weapons fired and holstered**

### C1

- claim: `ShowOff:OnFireWeapon` (plugin version 1.65) fires when an actor shoots a ranged weapon. Relative to other things that happen on a shot, it comes before the ModifyChanceForAmmoItem perk entry point adds items, before the weapon takes wear from the shot, before the JIP LN plugin's own firing event, and immediately before the shot's spread is worked out; unlike the JIP LN event it also fires in godmode. Registrations do not survive a load. The handler is called on the shooter and gets one argument, the base form of the weapon.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnFireWeapon&oldid=34210
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The event fires only after the spread is worked out, or it stays silent in godmode.

### C2

- claim: `ShowOff:OnWeaponHolster` and `ShowOff:OnWeaponUnholster` (both plugin version 1.80) fire when an actor puts a weapon away or draws it. The handler is called on the actor and gets one argument, the weapon.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnWeaponHolster&oldid=35301
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ShowOff:OnWeaponUnholster&oldid=35302 (saved 2026-11-21)
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The holster handler fires when a weapon is drawn.

**Explosions**

### C3

- claim: `ShowOff:OnExplosionHit` (plugin version 1.65) fires when an explosion catches an actor, ahead of the damage. The handler is called on the explosion and gets two arguments: the actor that was caught, then the actor behind the attack when there is one. Two functions work only inside this event: `GetExplosionHitDamage` reads the damage about to be applied and `SetExplosionHitDamage` rewrites it; when a preceding handler has already rewritten it, the read returns the rewritten figure.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnExplosionHit&oldid=34723
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The event fires after the damage is applied, or the two damage functions work outside the event.

### C4

- claim: `ShowOff:OnExplosionHitAnyRef` (plugin version 1.80) is the same dispatch for any kind of reference rather than actors alone. The handler is called on the explosion and gets two arguments: the reference that was caught, then the actor behind the attack when there is one. `GetExplosionHitDamage` and `SetExplosionHitDamage` work only inside this event and inside `ShowOff:OnExplosionHit`.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnExplosionHitAnyRef&oldid=34726
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The event fires only for actors, or the first argument is the explosion rather than the reference caught.

**Projectiles**

### C5

- claim: `ShowOff:OnProjectileCreate` (plugin version 1.50) fires when a projectile comes into being, as happens when an actor shoots. Registrations do not survive a load. The handler is called on the new projectile and gets two arguments: the actor that produced it, then the base form of the weapon that produced it. A handler is also called for a projectile that PlaceAtMe creates; then the source actor argument is empty, and the source weapon argument is empty too unless the base form defines a default weapon.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnProjectileCreate&oldid=38938
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A PlaceAtMe projectile does not trigger the event, or the handler is called on the shooter rather than the projectile.

### C6

- claim: `ShowOff:OnProjectileDestroy` (plugin version 1.50) fires just before a projectile is destroyed. Registrations do not survive a load. The handler is called on the projectile and gets two arguments: the actor that produced it, then the base form of the weapon that produced it.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnProjectileDestroy&oldid=32396
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The event fires only after the projectile is gone, or the arguments name what was hit.

### C7

- claim: `ShowOff:OnProjectileImpact` (plugin version 1.50) fires when a projectile strikes something, terrain included. Registrations do not survive a load. The handler is called on the projectile and gets three arguments: the actor that produced it, the base form of the weapon that produced it, and whatever was struck, which may be an invalid form.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnProjectileImpact&oldid=32397
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Only two arguments arrive, or the third is always a valid form.

### C8

- claim: `ShowOff:OnPreProjectileExplode` (plugin version 1.70) fires while a projectile is about to detonate. A handler stops the detonation by returning zero through `SetFunctionValue`; the projectile then survives and stays in the world, and one handler returning zero suffices. Registrations do not survive a load. The handler is called on the projectile and gets two arguments: the actor that produced it when there is one, then a flag that is 1 while no preceding handler has stopped the detonation. The page's notes add: for grenade-type projectiles a stopped detonation is retried on the next frame and keeps being retried until a handler allows it or something else destroys the projectile, which also disappears normally when the player goes far enough away that its cell unloads; for lobber-type projectiles such as grenade-launcher rounds the projectile is removed on its own when the detonation is stopped.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnPreProjectileExplode&oldid=34870
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stopped grenade detonation destroys the projectile at once, or a stopped lobber detonation leaves the projectile in place.

### C9

- claim: `ShowOff:OnPreProjectileCreate` (plugin version 1.80) appears in the plugin's event list, but the saved page carries no description, no argument list and no syntax; it gives the version and links to three other projectile events.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnPreProjectileCreate&oldid=38942
- method: read; page saved 2026-11-21; the page is marked incomplete
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page gains a description of the event's arguments.

**Quests and objectives**

### C10

- claim: `ShowOff:OnCompleteObjective` (plugin version 1.50) fires when an objective of a quest is completed. Two arguments arrive: the quest's base form, then the number of the objective.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnCompleteObjective&oldid=34076
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The objective number arrives before the quest.

### C11

- claim: `ShowOff:OnDisplayObjective` (plugin version 1.50) fires when an objective of a quest is shown. Two arguments arrive: the quest's base form, then the number of the objective.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnDisplayObjective&oldid=34077
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The objective number arrives before the quest.

### C12

- claim: `ShowOff:OnQuestAdded` (plugin version 1.50) fires when a quest becomes visible to the player for the first time, either as an entry in the Pip-Boy or as the pop-up that announces it. One argument arrives: the quest.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnQuestAdded&oldid=34075
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The event fires when a quest ends rather than when it appears.

### C13

- claim: `ShowOff:OnChallengeProgress` (plugin version 1.80) appears in the plugin's event list, but the saved page carries no description, no argument list and no syntax; it gives the version and nothing else.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnChallengeProgress&oldid=38945
- method: read; page saved 2026-11-21; the page is marked incomplete
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The page gains a description of the event's arguments.

**Actor disposition and player statistics**

### C14

- claim: `ShowOff:OnDispositionChange` (plugin version 1.60) fires immediately before an actor's disposition is altered. The handler is called on that actor and gets one argument, the disposition modifier as an integer.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnDispositionChange&oldid=33104
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The event fires after the disposition has changed, or the handler is called on the player rather than the actor.

### C15

- claim: `ShowOff:OnPCMiscStatChange` (plugin version 1.50) fires after one of the game's own player misc stats has changed, as happens after a call to `ModPCMiscStat`; a change through `ModExtraMiscStat` does not trigger it. The handler is called on the player and gets three arguments: the stat's code, the amount of the change, and the stat's value afterwards. The page's example filters on code 1 and names that code as "Locations Discovered".
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnPCMiscStatChange&oldid=35256
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The event fires before the stat changes, or it fires for ModExtraMiscStat.

**Point of view and corner messages**

### C16

- claim: `ShowOff:OnPOVChange` (plugin version 1.80) fires when the player's camera switches between first and third person. One integer argument arrives, which the page says seems to be the perspective being switched to, passing 1 when the view is first person and 0 when it is third person. The page warns that the event can fire unpredictably when certain menu modes or scene types are entered or left — it can go off twice as the camera zooms, such as when the player speaks to an NPC while in third person — and that `GetPlayerCamFOV` then returns unexpected values.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnPOVChange&oldid=39096
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The argument is 0 for first person and 1 for third person.

### C17

- claim: `ShowOff:OnShowCornerMessage` (plugin version 1.50) fires when a corner message becomes visible on screen. Four arguments arrive: the message text as a string, the sound path as a string, the icon path as a string, and the display time as a float. The text may still contain unexpanded keywords. The wiki files this event among the functions that are deprecated.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnShowCornerMessage&oldid=40711
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The display time arrives before the text.

### C18

- claim: `ShowOff:OnQueueCornerMessage` (plugin version 1.50) fires when a corner message is placed in the queue, which can be well before it becomes visible. Queues the game itself would discard as redundant, such as the same message twice in a row, do not trigger it. Four arguments arrive, the same as for `ShowOff:OnShowCornerMessage`: text, sound path, icon path, display time. The page tells scripts to use another plugin's event instead and names it: `ITR:OnCornerMessage` of ITR NVSE.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnQueueCornerMessage&oldid=40710
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The event fires for a redundant queue the game discards.

**Events whose pages hold no description**

### C19

- claim: `ShowOff:OnMenuCreate` (plugin version 1.80) and `ShowOff:OnPlayerJump` (plugin version 1.80) appear in the plugin's event list, but their saved pages carry no description, no argument list and no syntax. The OnMenuCreate page gives the version and nothing else; the OnPlayerJump page gives the version and a link to `ShowOff:OnPOVChange`.
- tag: documented
- source: https://geckwiki.com/index.php?title=ShowOff:OnMenuCreate&oldid=38944
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ShowOff:OnPlayerJump&oldid=38949 (saved 2026-11-21); both pages are marked incomplete
- tried: rung 1
- date: 2027-01-02
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Either page gains a description of the event's arguments.

## Open questions

- The arguments and behaviour of `ShowOff:OnPreProjectileCreate`, `ShowOff:OnChallengeProgress`, `ShowOff:OnMenuCreate` and `ShowOff:OnPlayerJump`: their pages are marked incomplete and state nothing.
- Whether `ShowOff:OnExplosionHit` and `ShowOff:OnExplosionHitAnyRef` both fire for one explosion hit on an actor, and in which order.
- The misc stat codes that `ShowOff:OnPCMiscStatChange` passes beyond the one code the page's example names; the page links a list that is not saved.
- Whether the flushing at a load applies to every ShowOff event or only to the ones whose pages say so; the projectile and weapon-fire pages say the event is flushed at each load and that a handler must then be registered again.
- The opcodes of these events. The reference pages state none.
