---
topic: jip-actors-teammate-health
system: script
status: draft
---

# JIP LN NVSE script functions: the teammate health toggle

## Scope

One function of the actor family whose page describes how the plugin carries out the change. Only what a script and the player see is recorded here.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, ToggleNoHealthReset | https://geckwiki.com/index.php?title=ToggleNoHealthReset | 2026-11-21 |

## Claims

**Behaviour**

### C1

- claim: `ToggleNoHealthReset` is not called on a reference and works only in scripts, not in conditions. It takes enable (integer) and healthRatio (float). A non-zero enable turns the behaviour on and 0 turns it off; the ratio is one stored value for the whole game. While it is on, a teammate of the player that wakes up or has its health restored in full ends up at its base health multiplied by the ratio instead of at full health, and its conditions are not wiped either. The page adds that the ordinary reset-health command leaves teammates alone under the plugin's own circumstances, which it does not spell out in terms a script can observe.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleNoHealthReset
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: With the handling on and a ratio of 0.5, a teammate that wakes up has full health.

## Open questions

- When exactly a teammate counts as woken up or restored to full health.
- Whether the toggle and the ratio are stored in the save.
- The opcode of this function. The reference page states none.
