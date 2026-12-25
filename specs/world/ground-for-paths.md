---
topic: ground-for-paths
system: world
status: draft
---

# The ground for paths: where people can walk, and how a way is found

## Scope

A person finds his way over a mesh of triangles that is stored next to the cell (the pages call it a navmesh, the record is NAVM). This file says what the mesh holds, what it stands for, how the meshes of two cells and the two sides of a door join, what is marked on it and what a search for a way gives. Which place somebody wants to go to is in [tasks-of-a-person](../actors/tasks-of-a-person.md), the solid shapes under his feet are not here, and the bytes are in the layouts that [layouts](../records/layouts.md) describes.

## Sources

Pages read for this file. Each is cited by its live address; the saved copies are in the private archive
([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| fopdoc, NAVM | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVM.html | read 2026-12-25 |
| GECK Wiki, NavMesh Generation | https://geckwiki.com/index.php?title=NavMesh_Generation&oldid=34458 | 2026-11-21 |
| GECK Wiki, Navmesh Disabling | https://geckwiki.com/index.php?title=Navmesh_Disabling&oldid=40190 | 2026-11-21 |
| fopdoc, NAVI | https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVI.html | read 2026-12-25 |
| GECK Wiki, DisableNavMeshAlt | https://geckwiki.com/index.php?title=DisableNavMeshAlt&oldid=29555 | 2026-11-21 |
| GECK Wiki, EnableNavMeshAlt | https://geckwiki.com/index.php?title=EnableNavMeshAlt&oldid=29557 | 2026-11-21 |
| GECK Wiki, Bethsoft Tutorial Navmesh | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Navmesh&oldid=38399 | 2026-11-21 |
| GECK Wiki, Bethsoft Tutorial Finalize and Connect | https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Finalize_and_Connect&oldid=32819 | 2026-11-21 |
| GECK Wiki, AddNavmeshObstacle | https://geckwiki.com/index.php?title=AddNavmeshObstacle&oldid=39134 | 2026-11-21 |
| GECK Wiki, RemoveNavmeshobstacle | https://geckwiki.com/index.php?title=RemoveNavmeshobstacle&oldid=35314 | 2026-11-21 |
| GECK Wiki, Navmesh Creation Workflow | https://geckwiki.com/index.php?title=Navmesh_Creation_Workflow&oldid=37175 | 2026-11-21 |
| fopdoc, REFR | https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html | read 2026-12-25 |
| GECK Wiki, GetTeleportDoor | https://geckwiki.com/index.php?title=GetTeleportDoor&oldid=33441 | 2026-11-21 |
| GECK Wiki, GetWaypointPath | https://geckwiki.com/index.php?title=GetWaypointPath&oldid=41280 | 2026-11-21 |
| fopdoc, ACBS | https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html | read 2026-12-25 |
| GECK Wiki, GetCoverPointsInRadius | https://geckwiki.com/index.php?title=GetCoverPointsInRadius&oldid=40963 | 2026-11-21 |
| GECK Wiki, CanPathToRef | https://geckwiki.com/index.php?title=CanPathToRef&oldid=40904 | 2026-11-21 |
| GECK Wiki, GetPathToRef | https://geckwiki.com/index.php?title=GetPathToRef&oldid=40934 | 2026-11-21 |
| GECK Wiki, GetPathDistanceToRef | https://geckwiki.com/index.php?title=GetPathDistanceToRef&oldid=40914 | 2026-11-21 |
| GECK Wiki, GetNearestNavMeshTriangle | https://geckwiki.com/index.php?title=GetNearestNavMeshTriangle&oldid=35313 | 2026-11-21 |
| GECK Wiki, Pathing Tests | https://geckwiki.com/index.php?title=Pathing_Tests&oldid=16260 | 2026-11-21 |

## What a first version needs

For a way over the ground between two places, also through a door, a first version needs these claims, in this order:

| Step | Claims | Still a hypothesis in it |
| --- | --- | --- |
| Read the meshes of a cell | C1, C2, C3, C4, C5 | C4, C5 |
| Find a way inside one mesh | C3, C4, C25, C26 | C4, C26 |
| Go over the border of a cell | C13, C14, C4 | C4 |
| Go through a door | C17, C18, C19 | C19 |
| Walk it | C10, C11 | none |

A hypothesis here is also the choice for a first version: build it as it is written, in one place, until its request is answered. What can wait: the grid and the map of all meshes (C6, C7), which can be made from the rest; ledges (C15, C16); water, large bodies and cover (C22, C23, C24); things that cut the ground while the game runs (C12); meshes that are switched off (C8); and ways over many cells (C27). Preferred triangles (C21) are one number in the cost and can come with the first version.

## Claims

**What a cell holds**

### C1

- claim: The ground for paths of a cell is one or more meshes, each a record NAVM that names its cell. A piece that is not joined to the rest becomes a mesh of its own when the editor saves the cell, and a person at work in the editor can split one off as well.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVM.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=NavMesh_Generation&oldid=34458 (saved 2026-11-21), https://geckwiki.com/index.php?title=Navmesh_Disabling&oldid=40190 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A NAVM record in the data files that names something else than a cell.

### C2

- claim: A mesh holds, in this order: a version; the cell and five counts; the corners as three numbers of 32 bits each; the triangles; a list that the page cannot name; the doors; a grid; and the connections to other meshes. The five counts are of the corners, the triangles, the connections, the list without a name and the doors.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVM.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mesh whose count of triangles is not the number of its triangles.

### C3

- claim: A triangle is three corner numbers, three edge numbers and marks. The edge numbers belong to the sides from corner 1 to 2, from 2 to 3 and from 3 to 1, in this order. Corners and edges are whole numbers of 16 bits with a sign.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVM.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A triangle whose first edge number names a triangle that shares its corners 2 and 3.

### C4

- claim: An edge number is the number of the triangle on the other side of that side, from 0, or -1 where the ground ends. When the side has the mark for another mesh (C14), the number is the place in the list of the connections instead.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-ground-triangle-links](../observations/actor-ground-triangle-links.md)
- tried: rung 1: the record page gives three numbers for the three sides and does not say what they count.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two triangles that share two corners and do not name each other.

### C5

- claim: The corners are in units of the world, z upwards, as the places of references are ([placed-reference](../records/placed-reference.md)). In an exterior they are places in the worldspace and not in the cell, and the corners of a triangle go round against the clock when seen from above.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-ground-triangle-links](../observations/actor-ground-triangle-links.md)
- tried: rung 1: the record page gives three numbers and no unit and no origin.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A mesh of a far exterior cell with corners between 0 and 4,096.

### C6

- claim: A mesh has a grid over its area: the number of rows, the greatest distance in x and y, the lowest and the highest corner of a box, and for each square a list of triangles. The page gives the squares as triangles because the numbers fit, so that is read with care. The grid adds nothing that the corners do not say.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVM.html
- method: read 2026-12-25; the last sentence is what follows from the fields, the page does not say it
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A square whose list names a triangle that does not touch it.

### C7

- claim: A plugin with meshes also has a record NAVI, a list of all of them: for each mesh its cell, or its worldspace with the two numbers of the cell in the grid of cells. A second list names meshes and doors that go with a mesh; the page cannot say in what way.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVI.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mesh that no NAVI of the data files lists.

### C8

- claim: A whole mesh can be switched off and on in the running game, and can be off from the start. It is no reference, so nothing that switches references on and off works on it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Navmesh_Disabling&oldid=40190
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=DisableNavMeshAlt&oldid=29555 (saved 2026-11-21), https://geckwiki.com/index.php?title=EnableNavMeshAlt&oldid=29557 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person who walks over a mesh that is off and lies on nothing else.

**What the mesh stands for**

### C9

- claim: A mesh covers what a person can walk on. The editor takes ground up to a slope of 45 degrees, joins steps up to a height of 25 units, and keeps sides below about 512 units indoors and 1,024 outdoors; these are its defaults, and an author may set others.
- tag: documented
- source: https://geckwiki.com/index.php?title=NavMesh_Generation&oldid=34458
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Navmesh&oldid=38399 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Meshes of the plugins of the game that mostly cover steeper ground.

### C10

- claim: A mesh may lie a little below or above the floor. The way comes from the mesh; the step itself is made on the solid shapes of the world.
- tag: documented
- source: https://geckwiki.com/index.php?title=NavMesh_Generation&oldid=34458
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person whose feet follow the mesh where it leaves the floor.

### C11

- claim: Fixed things in the way are cut out of the mesh by the author, up to their sides. Nobody notices a fixed thing that was put on the mesh later: people try to walk through it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Navmesh&oldid=38399
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Finalize_and_Connect&oldid=32819 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person who walks round a rock that lies on an unbroken mesh.

### C12

- claim: Two kinds of things are not cut out by the author. Doors, and things marked as an obstacle, cut the mesh while the game runs. Things that can be pushed about lie on an unbroken mesh, and the game deals with them while somebody walks. A script can add a reference to the obstacles and take it away.
- tag: documented
- source: https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Navmesh&oldid=38399
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=AddNavmeshObstacle&oldid=39134 (saved 2026-11-21), https://geckwiki.com/index.php?title=RemoveNavmeshobstacle&oldid=35314 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A thing marked as an obstacle that people try to walk through.

**How two pieces join**

### C13

- claim: A mesh of an exterior ends at the border of its cell. Two meshes join there only when their corners and sides lie on each other, the height included, and the editor has linked them. Where that is missing, nobody can go from the one cell to the other.
- tag: documented
- source: https://geckwiki.com/index.php?title=Navmesh_Creation_Workflow&oldid=37175
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Finalize_and_Connect&oldid=32819 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person who crosses a border at which the two meshes are not linked.

### C14

- claim: The three lowest marks of a triangle (0x1, 0x2, 0x4) say that its first, second or third neighbour lies outside of the mesh, so that the triangle leads to another mesh there. That these are the sides in the order of C3 follows from the order of the fields; the page does not say it. The list of the connections gives for each the other mesh and the number of the triangle there.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVM.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A side with such a mark and a mesh without a list of connections.

### C15

- claim: The first number of a connection is its kind: 0 an ordinary border, 1 a way up over a ledge, 2 a way down over a ledge, 3 a border to a mesh that can be switched off.
- tag: hypothesis
- source: lead:nvre@f77966517d914ec3c8956568763af9b1ff59608d:schemas/
- method: not measured yet; the request is [actor-ground-link-kinds](../observations/actor-ground-link-kinds.md)
- tried: rung 1: the record page has four bytes there without a name. The names come from the layouts that this repository ships and are a lead, no proof.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A connection with another number, or one with 2 whose other triangle lies higher.

### C16

- claim: An author can join the upper and the lower side of a ledge so that people jump down there. They trust it and jump even where the fall hurts or kills them.
- tag: documented
- source: https://geckwiki.com/index.php?title=Navmesh_Creation_Workflow&oldid=37175
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person who stops at such a side because the fall is too deep.

### C17

- claim: A door to another cell is used from a triangle: the mesh lists the door and the number of its triangle, and that triangle has the mark 0x400. The door names the mesh as well. Who stands on the triangle can use the door. Without such a triangle only the player can.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVM.html
- method: read 2026-12-25; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html (read 2026-12-25), https://geckwiki.com/index.php?title=Navmesh_Creation_Workflow&oldid=37175 (saved 2026-11-21), https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Finalize_and_Connect&oldid=32819 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person who goes through a door that no triangle belongs to.

### C18

- claim: A door to another cell names the door on the other side, and the place and the direction at which somebody arrives there. The place of arrival can differ from the place of that door. There has to be a triangle for the door on both sides.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/REFR.html
- method: read 2026-12-25; also read https://geckwiki.com/index.php?title=GetTeleportDoor&oldid=33441 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWaypointPath&oldid=41280 (saved 2026-11-21), https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Finalize_and_Connect&oldid=32819 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person who arrives at the middle of the other door while the place of arrival lies beside it.

### C19

- claim: A person whose way leads through a door goes to the triangle of the door, vanishes from his cell and appears at the place of arrival, and goes on from the nearest triangle of the mesh there. He does the same when the player is in neither of the two cells.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-path-door](../observations/actor-path-door.md)
- tried: rung 1: the pages say from where the door is used and where one arrives, and not how the way goes on.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person whose way ends at the door although the two meshes have their triangles.

**What is marked on the ground**

### C20

- claim: The marks of a triangle that the page names: 0x40 preferred, 0x200 water, 0x400 a door. The layouts of this repository name four more, which [actor-ground-link-kinds](../observations/actor-ground-link-kinds.md) asks about.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/NAVM.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A triangle under deep water without 0x200 in the plugins of the game.

### C21

- claim: People take preferred triangles more often than others, even when the way becomes longer. The page calls it a fault that they do so in a fight as well.
- tag: documented
- source: https://geckwiki.com/index.php?title=Navmesh_Creation_Workflow&oldid=37175
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Two ways of the same length, one of them preferred, that are taken equally often.

### C22

- claim: Triangles in deep water are for those that swim. A creature without the mark Swims in its base record (0x10) avoids them.
- tag: documented
- source: https://geckwiki.com/index.php?title=Navmesh_Creation_Workflow&oldid=37175
- method: read; page saved 2026-11-21; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html (read 2026-12-25)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A creature without the mark that crosses a pond although there is a way round it.

### C23

- claim: A triangle can be closed to large creatures. Who is large follows from the setting fPathingLargeActorRadius and the size of the body.
- tag: documented
- source: https://geckwiki.com/index.php?title=Navmesh_Creation_Workflow&oldid=37175
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A small creature that stops at such a triangle.

### C24

- claim: A side at which the ground ends can hold cover: how high it is, and whether one can shoot past its left or its right end. The height is kept in steps of 16 units. One kind is so high that nobody shoots over it, one is a wall, one is a ledge that hides from below. People who fight, flee or lie in wait use it. The record page has no field for it.
- tag: documented
- source: https://geckwiki.com/index.php?title=Navmesh_Creation_Workflow&oldid=37175
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Bethsoft_Tutorial_Navmesh&oldid=38399 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetCoverPointsInRadius&oldid=40963 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cover of 40 units that reads back as one of 100.

**A way from one place to another**

### C25

- claim: A way is asked for a person and a target, and is either whole or not there: the answer is a list of places from the start to the target, and its length in units. For a place that is not on a mesh the nearest triangle can be asked, also with a limit on the height and without the meshes that are off.
- tag: documented
- source: https://geckwiki.com/index.php?title=CanPathToRef&oldid=40904
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetPathToRef&oldid=40934 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetPathDistanceToRef&oldid=40914 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetNearestNavMeshTriangle&oldid=35313 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A list that ends short of a target that cannot be reached.

### C26

- claim: The way with the lowest cost wins. The cost of a step is its length, a preferred triangle makes it cheaper and a triangle in water dearer. The way is then pulled straight, so that a person turns only at corners of the ground and keeps the radius of his body away from them.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-path-cost](../observations/actor-path-cost.md)
- tried: rung 1: the pages say that preferred triangles are used more and that thin triangles give poor ways, and give no number.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person on open ground who walks from the middle of one triangle to the middle of the next.

### C27

- claim: Over a longer distance the way is a row of spaces, each an interior or a worldspace, with a door between two of them. A door that the player may not open does not end the search: it costs as much as 409,600 units more, so a way round is taken unless it is longer than that. Where the meshes give no way, a coarser search over the markers of the map answers. The page describes this for the markers of the player and not for the ways of people.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWaypointPath&oldid=41280
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A marker that leads through a locked door while an open way of 10,000 units is there.

### C28

- claim: A person opens the doors on his way. A locked door he passes only with the key, or when the door is his own or that of his faction. When he may not pass, the search leaves the door out.
- tag: hypothesis
- source: none
- method: not measured yet; the request is [actor-path-door](../observations/actor-path-door.md)
- tried: rung 1: the pages say this of the player and of no one else. The page Door is not saved.
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A person without the key who walks to a locked door and stops there although another way is open.

### C29

- claim: Three marks in the base record of a creature change its ways: 0x10 swims, 0x400000 cannot open doors, 0x800000 does not move.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/ACBS.html
- method: read 2026-12-25
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A creature with 0x400000 that follows the player through a closed door.

### C30

- claim: A search can be given balls and cylinders that the way should keep out of. Fights use them to stay away from enemies, explosions and other dangers.
- tag: documented
- source: https://geckwiki.com/index.php?title=Pathing_Tests&oldid=16260
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-25
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A person in a fight whose way leads through a grenade that he knows of.

## Open questions

- What the edge numbers count, and in which space the corners lie (C4, C5). Without an answer no mesh can be walked. The files of the player hold it. Request: [actor-ground-triangle-links](../observations/actor-ground-triangle-links.md).
- What the first number of a connection means, what the list NVCA is, what the marks without a name are, and what the second list of NAVI joins (C2, C7, C14, C15, C20). Request: [actor-ground-link-kinds](../observations/actor-ground-link-kinds.md).
- What a preferred triangle, water and a turn cost (C26). Request: [actor-path-cost](../observations/actor-path-cost.md).
- How somebody goes through a door, and what he does at a locked one (C19, C28). Request: [actor-path-door](../observations/actor-path-door.md).
- From which height a drop is refused, if from any, and which value fPathingLargeActorRadius has.
- What a person does when the way becomes closed while he walks it. [tasks-of-a-person](../actors/tasks-of-a-person.md) has the state in which he finds no way.
- Whether the original finds ways over meshes of cells that are not loaded. The list NAVI makes it possible, and [engine-bugs-jip-jg-ttw](../original-faults/engine-bugs-jip-jg-ttw.md) C27 speaks of a check of heights at doors that does not work.
- Two pages say that meshes of a plugin without the mark of a master file stop working in the original (GECK Wiki, TTW Mod Conversion Package and Guidelines, and Bethsoft Tutorial Navmesh). It is a fault that a new program need not share. The page on path tests names one more: wrong ways where a mesh lies right above water that was placed.
- Wanted pages of the GECK Wiki, none of them saved: Category:NavMesh, Finalize Cell NavMeshes, Find Cover Edges, FPathingLargeActorRadius, FAutoDoorActivateDistance and Door. The record pages NAVM and NAVI of UESP refused to open.
