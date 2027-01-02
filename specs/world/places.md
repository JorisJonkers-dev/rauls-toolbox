---
topic: places
system: world
status: draft
---

# The marks of the plugins, and finding a place by coming near

## Scope

What makes a placed reference a mark on the maps of the wrist computer, which fields of its record give the name, the kind, the size and the flags of the place, how near a player must come to find the place and to have visited it, what keeps a mark from being found, and what the game says when a place is found. The layouts of the fields are in [layouts](../records/layouts.md), the place of a reference in [placed-reference](../records/placed-reference.md), and what the maps show and what a click on a mark does in [wrist-computer](../menus/wrist-computer.md). That a place one player finds is found for all is a choice of this engine, written down in `docs/design/co-op.md`, not a claim about the game. No page was opened for this file; what each claim builds on is named in the claim.

## Claims

### C1

- claim: A placed reference whose record holds the subrecord XMRK is a mark on the maps; the subrecord is named Map Marker Data and holds no fields.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page was opened for this file. The layout of this repository (crates/nvdata-records/layouts/fnv/refr.json) names XMRK Map Marker Data, gives it no fields, and states the confidence documented with the xEdit definitions as its basis.
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: A reference in the data files whose record holds XMRK and is no mark on the map, or a mark on the map whose record holds no XMRK.

### C2

- claim: The record of a mark can hold FULL, named Name, for the name of the place, TNAM, named Map Marker Type, for its kind as a number from 0 to 14 or as a topic, XRDS, named Radius, for a radius, and FNAM, named Map Marker Flags, for its flags: visible, can travel to, and hidden for show all; the place of the mark is where its reference stands.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page was opened for this file. The layouts of this repository (crates/nvdata-records/layouts/fnv/refr.json and _common.json) name the four subrecords, give TNAM as a choice between a topic and a map marker type whose ids run from 0 to 14, name the bits of FNAM as Visible, Can Travel To and Show All Hidden, and state the confidence documented with the xEdit definitions as their basis; that a kind as a number decides the picture is documented in [wrist-computer](../menus/wrist-computer.md) C27, the ids themselves in [jip-map-markers-raycasts-perks](../script/jip-map-markers-raycasts-perks.md) C2, and the place of a reference in [placed-reference](../records/placed-reference.md).
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: A mark on the map whose name, kind, size or flags follow from a subrecord other than the four named.

### C3

- claim: The name of a place is the FULL of the record of its mark; a mark whose record has no FULL has no name.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page read says which subrecord the game reads for the name of a mark. The functions for map markers work on the marker reference ([jip-map-markers-raycasts-perks](../script/jip-map-markers-raycasts-perks.md) C1 to C3), which points at the record of the reference, and the layout names FULL Name. No request is written yet.
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: A mark whose record has a FULL that the map does not show as the name of the place, or a mark without FULL that shows a name.

### C4

- claim: The size of a place is the radius of its mark, rounded up to the smallest named size that covers it; a radius above the largest named size counts as that largest size, and a mark without a radius is small.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page read says what size a mark has, or that the radius is it; the layout names XRDS Radius. That a radius above the largest named size is capped at it is a choice of this engine, open to change. Rung 3: the request [place-discovery-distance](../observations/place-discovery-distance.md) walks up to marks of known radii.
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: Two marks whose radii differ below the largest named size, found at the same distance, or a mark found nearer than its own radius below that size.

### C5

- claim: A player finds a small place by coming within 1024 units, a quarter of a cell.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page read gives a number for how near a player must come, for any size of mark. Rung 3: the request [place-discovery-distance](../observations/place-discovery-distance.md).
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: A small place found at another distance than 1024 units.

### C6

- claim: A player finds a place of the middle size by coming within 4096 units, one cell.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page read gives a number for how near a player must come, for any size of mark. Rung 3: the request [place-discovery-distance](../observations/place-discovery-distance.md).
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: A place of the middle size found at another distance than 4096 units.

### C7

- claim: A player finds a large place by coming within 16384 units, four cells.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page read gives a number for how near a player must come, for any size of mark. Rung 3: the request [place-discovery-distance](../observations/place-discovery-distance.md).
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: A large place found at another distance than 16384 units.

### C8

- claim: A player has visited a place when they have come within the radius of its mark as C4 caps it, or as near as finding it when the mark has no radius; a place that is visited is always found as well.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the manual says that a left click on the mark of a place that was visited travels there ([wrist-computer](../menus/wrist-computer.md) C26), and no page read says how near a player must have come for that. No request is written yet.
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: A left click on the mark of a place travels although no player has come within its radius, does not travel after one has, or a place is visited that was not found.

### C9

- claim: The nearness of a player to a mark goes over X, Y and Z together, not over the map alone.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page read says how the distance to a mark is measured. No request is written yet; the request for the distances walks on flat ground, where X and Y alone decide.
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: A place found with the player straight above its mark at a height beyond the named size, or not found though a player stands on the mark.

### C10

- claim: The game reports a location just discovered with the map marker reference of the place.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetOnLocationDiscoverEventHandler
- method: read for [jip-scripts-and-events](../script/jip-scripts-and-events.md) C18, page saved 2026-11-21; not opened again for this file
- tried: rung 1
- date: 2027-01-02
- by: porter
- confidence: medium
- falsified-by: The report of a discovery names another reference than the map marker of the place, or does not come when a player finds a place for the first time.

### C11

- claim: A mark that is switched off is not found by a player coming near, and is found once it is switched on while a player stands near.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: no page read says whether the map shows the mark of a reference that is switched off. [showoff-misc](../script/showoff-misc.md) C28 documents that a disabled reference is not drawn, and the store of the switched-off in this repository says that nobody sees it; that the map does not show its mark either is not said by any page read.
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: A player finds the place of a mark that is switched off, or does not find it after the mark is switched on while they stand near.

### C12

- claim: A mark whose record holds the flag Visible, bit 0 of FNAM, is known from the start, without an event of discovery, when it is switched on then; that is decided by its enable parent when it has one, not by its own flag alone. One that is switched on later is found when somebody comes near, or stands near when it is switched on, like any other mark; with nobody near, switching it on says nothing. The flags Can Travel To and Show All Hidden are read and named, and what they do is left to the display.
- tag: hypothesis
- source: none
- method: none
- tried: rung 1: the layout of this repository (crates/nvdata-records/layouts/fnv/refr.json) names the bits Visible, Can Travel To and Show All Hidden and states the confidence documented with the xEdit definitions as its basis; what the three marks mean and that a script can set them is documented in [jip-map-markers-raycasts-perks](../script/jip-map-markers-raycasts-perks.md) C3. That Visible means known from the start without an event is the choice of this engine, open to change.
- date: 2027-01-02
- by: porter
- confidence: low
- falsified-by: A mark with the flag Visible that is switched on when the game starts and is not known until a player comes near, one without it that is known from the start, or one that is switched on later with nobody near and is known at once.

## Open questions

- How near a player must come for each size of a mark (C5 to C7), and whether the radius of the record is the size (C4). Request: [place-discovery-distance](../observations/place-discovery-distance.md).
- Which subrecord the game reads for the name of a place (C3). No request is written yet.
- How near a player must have come to have visited a place (C8). No request is written yet.
- Whether the nearness goes over Z as well (C9). No request is written yet.
- Whether a place is found only by coming near, or also by a script or a quest. No page read says it.
- Whether a player whose health is gone finds nothing. It is left: the bodies that the world domain asks for carry no health, and asking for it here would take a dependency on the domain that holds it.
- What the flags Can Travel To and Show All Hidden of a mark do in the game itself, beyond what a script sets ([jip-map-markers-raycasts-perks](../script/jip-map-markers-raycasts-perks.md) C3). No request is written yet.
- That a place one player finds is found for all is a choice of this engine, open to change, not a question about the game.
