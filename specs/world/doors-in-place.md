---
topic: doors-in-place
system: world
status: draft
---

# A door that only closes a wall: its state, who opens it, and what holds

## Scope

A door that leads to no other cell only closes a wall: many doors of both games are such doors. This file says what state
such a door has, who opens and closes it, what holds somebody at it, what a person plans who walks by, and which script
functions ask for and set the state. Doors that lead to another cell are in [ground-for-paths](ground-for-paths.md), picking
a lock is not here, and what the engine draws of the movement is named on the feature page, not here.

## Sources

Pages read for this file, as the specs that cite them record them. Each is cited by its live address; the saved copies are
in the private archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| fopdoc, REFR | https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html | read 2026-12-25 |
| fopdoc, NAVM | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVM.html | read 2026-12-25 |
| fopdoc, ACBS | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html | read 2026-12-25 |
| GECK Wiki, Bethsoft Tutorial Navmesh | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Navmesh&oldid=38399 | 2026-11-21 |
| GECK Wiki, GetTeleportDoor | https://geckwiki.com/index.php?title=GetTeleportDoor&oldid=33441 | 2026-11-21 |

## Claims

### C1

- claim: A door to another cell names the door on the other side in its teleport record.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html
- method: read 2026-12-25
- tried: rung 1
- date: 2027-01-01
- by: omnigent-fleet
- confidence: medium
- falsified-by: A door to another cell whose teleport record names something else than the door on the other side.

### C2

- claim: Doors cut the mesh of the ground while the game runs, and so do things marked as an obstacle; a door is not cut out of the mesh by the author once and for all.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Navmesh&oldid=38399
- method: read; page saved 2026-11-21; also claim C12 of ground-for-paths.md
- tried: rung 1
- date: 2027-01-01
- by: omnigent-fleet
- confidence: medium
- falsified-by: A door that people try to walk through although it is closed and no way round it is open.

### C3

- claim: A door that only closes a wall has a state, open or closed. An open door holds nobody, a closed one holds everybody who walks into it, and using the door changes its state.
- tag: hypothesis
- source: none
- method: not measured yet; a request for it is named under Open questions
- tried: rung 1: the pages that were read say that doors cut the mesh while the game runs, and not what open or closed means for who is held; the page Door is not saved
- date: 2027-01-01
- by: omnigent-fleet
- confidence: low
- falsified-by: A closed door that somebody walks through, or one that stays open after somebody used it.

### C4

- claim: A lock on such a door opens for who has the key and for the owner, as for a door that leads somewhere, and who may not open it is held by the closed door.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-path-door](../observations/actor-path-door.md)
- tried: rung 1: the pages say this of the player and of no one else, and the page Door is not saved; claim C28 of ground-for-paths.md asks the same of the people
- date: 2027-01-01
- by: omnigent-fleet
- confidence: low
- falsified-by: Somebody without the key and without the ownership who opens the locked door, or the owner who is held by it.

### C5

- claim: A door does not close on somebody who stands in its way: it waits until the way is free, and nobody is shut inside it.
- tag: hypothesis
- source: none
- method: not measured yet; a request for it is named under Open questions
- tried: rung 1: no page that was read says what a door does when somebody stands in it
- date: 2027-01-01
- by: omnigent-fleet
- confidence: low
- falsified-by: A door that closes on a person and holds him inside it.

### C6

- claim: A person opens a door on his way that he may open, goes through, and closes it behind him when the page says so; a locked one without the key stays an obstacle, and the search leaves it out.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-path-door](../observations/actor-path-door.md), which asks about doors to other cells
- tried: rung 1: the pages say this of the player and of no one else; claim C28 of ground-for-paths.md
- date: 2027-01-01
- by: omnigent-fleet
- confidence: low
- falsified-by: A person without the key who walks through a locked door, or one who stops at an open door although his way leads through it.

### C7

- claim: The script functions GetOpenState and SetOpenState ask for and set whether a door is open; what they give exactly is not described on any page that was read.
- tag: hypothesis
- source: none
- method: not measured yet; a request for it is named under Open questions
- tried: rung 1: the rows of the catalogue of nvdata-script name only the pages of the twins of the two functions, and say of both that they are not described yet; their own pages are not saved
- date: 2027-01-01
- by: omnigent-fleet
- confidence: low
- falsified-by: A page of either function that says another thing than asking for and setting the state.

### C8

- claim: A creature whose base record has the mark 0x400000 cannot open doors.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html
- method: read 2026-12-25; also claim C29 of ground-for-paths.md
- tried: rung 1
- date: 2027-01-01
- by: omnigent-fleet
- confidence: medium
- falsified-by: A creature with the mark that follows the player through a closed door.

### C9

- claim: A door whose record has no teleport that names a door leads to no other cell: it only closes a wall.
- tag: hypothesis
- source: none
- method: follows from the fields of claim C1; no page that was read says it
- tried: rung 1: the page of REFR names the field and not what a door without it does
- date: 2027-01-02
- by: omnigent-fleet
- confidence: low
- falsified-by: A door that leads to another cell although its teleport names no door.

## Open questions

- What state a door that only closes a wall starts in. No page that was read says it. This engine keeps what #568 made of
  such doors, as the simplest choice: one without a lock starts open, one with a lock starts closed, and play changes either.
- When a person closes a door behind him. No page that was read says when the page speaks of it, and none was saved. The
  simplest choice is that he leaves it open.
- Wanted pages of the GECK Wiki, none of them saved: Door, GetOpenState, SetOpenState, Lock, Unlock, GetLocked and
  FAutoDoorActivateDistance.
- Observation requests to write, beside [actor-path-door](../observations/actor-path-door.md), which asks about doors to
  other cells: what using a door in place does to its state and to who is held (C3); what a door does when somebody stands
  in its way (C5); what GetOpenState and SetOpenState give (C7).
- What the engine reads for the picture of a door is named on the feature page of the first walk, not here: the state of
  the store of the world that holds it, and the event that says it changed.
- The search of `nvsim-ai` leaves out a locked door that only closes a wall, for everybody and also while play has it
  open, because who has a key is not read yet. It does not leave out anything for a creature with the mark 0x400000. Such a
  creature passes an open door and not a closed one, and a search that goes on in a later tick, or again after a load, has
  to find the same way as before, so it cannot ask which doors are open at this moment. So its way can lead through a
  closed door: it walks into it, gives up when it gets no nearer, and may try again later.
