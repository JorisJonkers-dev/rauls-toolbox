---
topic: showoff-second-read
system: script
status: draft
---

# ShowOff NVSE script functions whose pages touch the inside of the plugin

## Scope

Two functions of ShowOff NVSE whose reference pages say how the plugin finds its answer inside the game's program. They are kept in this file so that a second reader can check that only behaviour was taken from those pages.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetPlayerCanPickpocketEquippedItems | https://geckwiki.com/index.php?title=GetPlayerCanPickpocketEquippedItems | 2026-11-21 |
| GECK Wiki, SetPlayerCanPickpocketEquippedItems | https://geckwiki.com/index.php?title=SetPlayerCanPickpocketEquippedItems | 2026-11-21 |

## Claims

**Pickpocketing equipped items**

### C1

- claim: `SetPlayerCanPickpocketEquippedItems`, short `SetPCCanStealEqItems`, takes bOn (0 or 1) and turns on or off the player's ability to pickpocket items the victim has equipped; it returns nothing. `GetPlayerCanPickpocketEquippedItems`, short `GetPCCanStealEqItems`, returns 1 when the player can, else 0, and may be a condition. Without any change the player cannot, unless a setting of a well-known tweaks plugin (`bPickpocketWornItems`) allows it, and the getter is built to report 1 in that case as well. Equipped items of child actors can never be taken. The page warns that the getter can give a wrong answer when yet another plugin changes the same part of the game.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPlayerCanPickpocketEquippedItems
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetPlayerCanPickpocketEquippedItems (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetPlayerCanPickpocketEquippedItems 1`, the getter returns 0.

## Compatibility notes

This project's remarks, not claims of the page. A rebuild holds one switch for this ability, which the setter and its own equivalent of the tweak setting both write, so the getter needs no detection.

## Open questions

- None recorded.
