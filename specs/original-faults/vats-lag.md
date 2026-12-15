---
topic: vats-lag
system: original-faults
status: draft
---

# The wait before hit chances show in V.A.T.S. in the original game

## Scope

One fault of the original program and the small plugin that removes it (VATS Lag Fix, Nexus mod 84823). Claims are about the original; the engine only has to show hit chances as soon as it has them.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| Nexus, VATS Lag Fix, description | https://www.nexusmods.com/newvegas/mods/84823 | 2026-12-14 |
| Nexus, VATS Lag Fix, comments (first page) | https://www.nexusmods.com/newvegas/mods/84823?tab=posts | 2026-12-14 |
| Viva New Vegas, Bug Fixes | https://vivanewvegas.moddinglinked.com/bugfix.html | 2026-11-21 |
| The Best of Times, Essentials | https://thebestoftimes.moddinglinked.com/essentials.html | 2026-11-21 |

## Claims

### C1

- claim: In the original game, after V.A.T.S. opens there is in some cases a wait of about 1 to 2 seconds before the hit chances appear.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/84823
- method: read; page saved 2026-12-14; also read https://vivanewvegas.moddinglinked.com/bugfix.html (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Over 30 openings of V.A.T.S. on targets in view, the chances are always on screen within a quarter of a second.
- engine: do not reproduce: the fixed behaviour is the target

### C2

- claim: In the original game, that wait does not depend on how long the menu itself takes to load: it is a fixed delay of about 2 seconds.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/84823
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The wait shrinks in step with menu load time on a faster machine.
- engine: do not reproduce: the fixed behaviour is the target

### C3

- claim: The plugin's author says in the comments that Fallout 3 does not have this wait and that it was added in New Vegas.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/84823?tab=posts
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Fallout 3 shows the same wait under the same conditions.

### C4

- claim: A player reports waits of 20 to 30 seconds on a slow machine without the fix, and another reports that the wait still occurs with the fix when a Vulkan translation layer for Direct3D is used.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/84823?tab=posts
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: On a slow machine the unfixed wait never exceeds 2 seconds.

### C5

- claim: The plugin's author says that turrets and thrown objects showing a hit chance of 0 in V.A.T.S. is a separate fault of the original that this plugin does not touch.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/84823?tab=posts
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: With only this plugin installed, a thrown grenade shows a hit chance above 0.
- engine: do not reproduce: the fixed behaviour is the target

### C6

- claim: The fix is a script extender plugin by lStewieAl, version 1.0, whose only stated requirement is xNVSE. Its page lists no setting and no command.
- tag: documented
- source: https://www.nexusmods.com/newvegas/mods/84823
- method: read; page saved 2026-12-14
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The plugin's page lists a setting or a script command.

### C7

- claim: Both mod guides read list the plugin among their bug fixes with the same one-line reason, the wait of 1 to 2 seconds.
- tag: documented
- source: https://vivanewvegas.moddinglinked.com/bugfix.html
- method: read; page saved 2026-11-21; also read https://thebestoftimes.moddinglinked.com/essentials.html (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of the two guides does not list it.

## Open questions

- Which cases trigger the wait. The page does not say which. The observation request fault-vats-chance-delay measures it.
- Whether any mod depends on the wait. None of the pages suggests so.
