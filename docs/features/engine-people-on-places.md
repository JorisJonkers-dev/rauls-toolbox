# People who are at their places

Summary: a person whose task is at a chair, a bed or another piece of furniture sits or lies there from the moment that a game begins.

Many people of a game have no more to do than to be at a place: a guest on a chair, a dealer behind a table, somebody tied up. Their
[task](../../specs/actors/tasks-of-a-person.md) names a piece of furniture. The engine puts them on it, in the pose that the files of the
game have for it. It does so for every plugin, so an original game, a mod and a made-up world go the same way.

## State

Partly built.

- **Built**: the marks of the furniture, the choice of the pose, and that somebody is on his mark. So do the tasks to sleep, to eat
  and to use something whose place is a piece of furniture, named or linked: they end on a free mark of it like a travel does.
- **Missing**: that somebody is seen sitting down and getting up, and a sleep that looks for a bed by itself or an eat that looks for
  a seat and food.
- **What is a guess**: nearly everything that the original does with these files. The claims tagged `[hypothesis]` in
  [the marks of furniture](../../specs/nif/furniture.md), [the poses](../../specs/actors/idles-of-a-person.md) and
  [the tasks of a person](../../specs/actors/tasks-of-a-person.md) (C32, C33) are the list. So is
  that the place of somebody who has died there is free at once; it is asked for in
  [furniture-of-the-dead](../../specs/observations/furniture-of-the-dead.md). The rules for the tasks to sleep, to eat and to use
  something are asked for in [actor-task-sleep-eat](../../specs/observations/actor-task-sleep-eat.md).

## How to use it

There is nothing to switch on. Whoever has such a task at the hour at which you come near is on his place. To begin a world, see
[a first walk](engine-first-walk.md).

A mod changes it as in the original: with a task at another piece of furniture, a model with other marks, or a record of an animation
with other conditions.

## What happens

- **Who is new is there at once.** At the first moment in which a player is near, he is on the mark. Later he walks to his place and is on it
  when he has come to it.
- **One mark is for one person.** The nearest free mark counts that the record of the piece switches on.
- **When no mark is free**, he stays where the plugin has put him, and looks again after ten seconds. A task to sleep, to eat or to use
  something whose piece has no mark that can be used — no model that can be read, or all of its marks switched off — is left out, with its
  reason; a journey to such a piece gives up and looks again, as when no mark is free.
- **The pose** is the first one of the plugins whose conditions hold. A condition that the engine cannot answer counts as "no".
- **Without a pose** he stands at the mark. So does everybody who should lean on a wall: the files ask for the step of his task there,
  and no page that can be read says what its numbers mean.
- **Nobody waits for it**: the models of all furniture and the animations for it are read while the game is made.
- **A save has it**: whoever sits when a game is saved sits there after it is loaded.
- **Whoever dies there** [falls down](engine-falling-bodies.md), and in the same moment his mark is free. The others at a bench keep theirs.
- **When his next task is elsewhere** he stands beside the piece again and walks there.
- **To sleep, to eat, to use something.** A task of one of these kinds whose place is a piece of furniture, named or the linked
  reference, ends on a free mark of it like a travel does: at once when the cell loads, whatever the radius the task names, and one
  person to each mark. When the task ends, by its hours or by a condition, he gets up, the mark is free and the next task begins.
- **A piece that is switched off** is left alone: the task is not taken while it is off, and somebody on it gets up. The first
  marker of a patrol is the same. Any other marker that is switched off still says where a task has its place.
- **A piece that was moved** is found at its new place. Moved while somebody is on it, he gets up when its mark is more than 16 units from
  where it was when he took it; a nudge of a unit, which physics can give the piece, is no move and leaves him sitting.
- **Two people and one bed**: the second gives up, with the reason that the mark is taken, and takes the bed when the first gets up.
- **A place that is no piece of furniture** is left out, with its reason.

## Limits and known faults

- Nobody is seen sitting down or getting up.
- A pose is chosen once, when somebody sits down. The small movements in between, such as a drink, are not there.
- Somebody far from every player goes on only when a player is near again.
- What somebody holds or uses at his place is not there; no food is eaten.
- A sleep that looks for a bed by itself and an eat that looks for a seat and food are left out: the rule by which one is chosen is
  unknown. It is asked for in [actor-task-sleep-eat](../../specs/observations/actor-task-sleep-eat.md) and
  [actor-task-wander](../../specs/observations/actor-task-wander.md).

## Where it lives

- Who goes where, and which pose: [`nvsim-ai`](../../crates/nvsim-ai/README.md#furniture).
- The marks and the ways in the files of a game: [`nvsim-game`](../../crates/nvsim-game/README.md#where-people-sit), with the readers of
  [`nvdata-nif`](../../crates/nvdata-nif/README.md#where-people-sit).
- The picture: [`nvengine-actors`](../../engine/crates/nvengine-actors/README.md#who-sits-lies-or-leans).
- Rows of the catalogue: `actors_ai.routines.furniture`, `actors_ai.routines.use_the_place`, `actors_ai.routines.eat_and_sleep` and
  `animation.marks.furniture_marks`.
