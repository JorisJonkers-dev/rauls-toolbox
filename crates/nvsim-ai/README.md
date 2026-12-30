# nvsim-ai

What people do by themselves: the ground they can walk on, the way over it, the task of the hour, and the walk to its
place, on the ground or on a piece of furniture. `nvsim-game` answers `Around`.

Role: `domain`. No file, no clock, no process. What is known of the game stands in
[tasks-of-a-person.md](../../specs/actors/tasks-of-a-person.md) and
[ground-for-paths.md](../../specs/world/ground-for-paths.md), and for whoever sits or lies in
[furniture.md](../../specs/nif/furniture.md) and [idles-of-a-person.md](../../specs/actors/idles-of-a-person.md). The code
names their claims and the observation requests for what is a hypothesis.

| Part | What it is |
| --- | --- |
| `Mesh` | The ground of one record, checked |
| `Grounds` | Every mesh of a game, with the joints between them and the doors |
| `Search` | Finds the cheapest `Way` over them, some steps at a time |
| `choose` | Takes a `Task` from the list of a person, by its `Schedule` and its conditions |
| `Area` | The place of a task, and the one rule for who has arrived there |
| `Round` | The markers of a patrol, in their order |
| `numbers` | Every number that this engine chose |
| `Idles` | The animations of the plugins for whoever sits or lies, and which one somebody has |
| `Seat`, `Act` | The mark that somebody has on a piece of furniture, his pose there, and how far he is with it |
| `Around` | What this domain asks of the others |
| `Decide` | The system `ai.decide`: gives everybody a task and lets him walk |
| `SeatRow` | What the picture gets of somebody on a piece of furniture: his place and the file of his pose |
| `AiSection`, `SeatsSection` | The sections `ai` and `ai-furniture` of a save |
| `Tasks`, `Routes`, `Seats` | How the state is cut for a repair |

All but the last four are pure functions over plain data and know no store.

## The way

- A person crosses a side of a triangle at either end, a body's width from a corner of a wall, or in its middle. The search
  finds the cheapest row of such places. A test compares it with a slow search on 200 random grounds.
- **The cost** is the length in sixteenths of a unit, times 4 on ordinary ground, 3 on preferred ground and 16 in water. So
  preferred ground is taken when it is no more than a third longer, and water when the dry way is more than four times as
  long. It is a whole number, so no two systems judge it differently.
- Two ways of one cost are told apart by the numbers of the meshes, the triangles and the sides.
- The line is then pulled tight inside the triangles, and goes straight where that costs no more. On ordinary ground a way
  is 0.7 % longer than the shortest line in the middle of 200 random grounds, and 6.4 % at worst. It keeps 24 units from a
  corner of a wall.
- What is not joined at all is known without a search.
- All searches of one tick make 1,600 steps together. Whoever has made the fewest comes first. The rest goes on in the next
  tick: the place, the goal and the number of steps are state, and the search itself is not. The first tick after a load
  makes it again up to there, which takes up to a tenth of a second for the longest one.
  One of more than 200,000 steps is given up.

## The task

- The first task of the list whose schedule and whose conditions hold is done. A person looks again every 5 seconds, each in
  a tick of his own, and at once when a journey is done.
- A person has arrived when he is inside the radius, as seen from above and in height. So a place that is wider than a storey
  reaches the floors above and below it. A narrow one does not.
- Built are `Travel`, `Patrol` and `Wander`. A person without a task stands, and so does one who wanders where the place has
  no width. A task of another kind, one whose place nobody finds, one whose place is a reference that is gone with its
  plugin, and one with a condition that nobody can judge is left out by name in the event `chosen`, and the next one is
  taken.
- Whoever has to go to a cell goes to the middle of its largest mesh.
- Whoever wanders draws a point of the ground inside the radius from the tick, his own id and the task, as `nvsim-dialogue`
  draws a line. So there is no state of a random stream.

## Furniture

- **Whose place is it**: a task with the radius 0 near a reference, or near the linked one of the person, when that is a
  piece of furniture. On a patrol it is a marker at which somebody waits, or the only one. One with a width is an area, and
  nobody has to be on the piece.
- **Whoever is new is on it at once**, because his schedule has him there (claim C30, a hypothesis). Everybody else walks to
  the ground beside the mark and sits down there. When the next task is for another place he stands at the mark again and
  walks on from it.
- **One mark is for one person.** He takes the nearest one that is free and that the record switches on. When there is none,
  or the piece has no mark that anybody can read, he stays where he is, `gave_up` says which of the two it is, and he
  looks again after 10 seconds.
- **His pose** is the first one in the tree of the plugins whose conditions hold for him on this mark, so what a mod adds
  counts. Where he rests is the end of the animation with which one sits down there. Without a pose he stands at the mark.
- **Whoever falls down limp loses the mark** with `stores::seats::leave`, which puts him nowhere. This crate does not know who
  falls, so its caller says it, and whoever lies there has no task.
- The event `sat_down` has the place, the pose, and every record of the tree about which nobody could say whether it holds.
- Nobody sits down or gets up in the picture yet: he is on his feet in one tick and on the chair in the next. `Act` and the
  tree have what that needs.

## The walk

- `ai.decide` writes one wish for each person into the wishes of `nvsim-actors`, as a player does. **The mover runs after
  it**, so where a person is here is where the last tick left him.
- Whoever has not come 32 units nearer in a second looks for a new way. After 5 ways to one goal he gives up.
- Whoever gives up stands, the event `gave_up` names the reason, and he tries again after 10 seconds. On a patrol he goes on
  with the next marker.
- **In a cell that nobody attends a person stands still** and goes on from there later (claim C30). He does not catch up.
- At a door `Around::through` puts him behind it, from 64 units before the place to which his way leads him. A door holds, and
  nothing says how thick it is, so nobody could stand right in front of each. Where nobody can put him behind it, he gives up.
- When a plugin is gone, its people are not in a save any more, and whoever had a task, a marker or a door of it chooses
  again.
- Whoever takes a person out of the world calls `stores::tasks::forget`.

## Not here yet

Eating, sleeping and working at a thing are tasks of kinds that are left out by name, and nobody looks for a chair by
himself. Locked doors are walls, also for whoever has the key. Nobody jumps from a ledge, steps aside for another person or knows of
things that lie in the way. Large creatures take the ways of a person. Meshes are not switched or cut in play. A list of
levels as a template gives no tasks, and the marks of a task, its second place and its targets are not used. Where a door
leads only one way and the goal lies on the wrong side of it, the whole ground is searched before a person gives up.

## What it costs

`cargo bench -p nvsim-ai --bench walkers`, on 16 threads of a Ryzen 7 5800X3D that other builds kept busy (load 12):

| | Middle | 99 of 100 | Worst |
| --- | --- | --- | --- |
| A tick of 50 people who wander | 0.03 ms | 0.66 ms | 4.2 ms |
| The same with their bodies and the clock | 0.07 ms | 0.70 ms | 4.3 ms |
| 1,600 steps of a search | 1.1 ms | 2.8 ms | 4.8 ms |
| The longest way over 20,000 triangles, corner to corner | 115 ms | 147 ms | 191 ms |
| The grounds of 20,000 triangles, once at the start | 4.8 ms | 9.6 ms | 11.3 ms |

The worst tick is the first one, in which all 50 set out. The longest way takes 161,888 steps, so a person stands 102 ticks
before he goes: the search looks at nearly all of the ground, because preferred ground could be anywhere.
