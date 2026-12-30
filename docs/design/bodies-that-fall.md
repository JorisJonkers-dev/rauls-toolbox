# Bodies that fall

Status: accepted by the owner's request of 27 December 2026 (ticket #733). The choices at the end can still be changed.

Who dies shall fall down limp, the way the weight and the hit take them, and stay lying there. This page says what a falling
body is, what of it belongs to the game and what only to the picture, and how it is worked out. It fills `physics.ragdoll` of
the [map of the engine](../research/engine-map-world-2026-12-24.md#falling-bodies-physicsragdoll), whose words count here: a
*falling body* has *parts* and *joints*, and it *comes to rest*.

## What the game owns, and what is only seen

| | Who works it out | Saved | Compared between machines |
| --- | --- | --- | --- |
| That somebody fell, with which speed and which push | the simulation | yes | yes |
| Where every part is, how fast it is, and whether the body rests | the simulation, in every tick | yes, bit for bit | yes, in steps |
| Where the person is for everybody who asks (scripts, the crosshair, other players) | the simulation: under the hip, as low as the lowest part | yes | yes |
| The way from the animation into the fall | each machine | no | no |
| The places between two ticks | each machine | no | no |
| Bones without a body: fingers, hair, a jaw | each machine, from the last pose of the animation | no | no |

**Why the whole fall is state and not only its end.** By D1 the simulation owns every value that a save, a script or another
player can observe, and a body that lies across a door is one. If each machine worked out its own fall and one of them told the
others the end, everybody would see bodies glide to their place. The movement of people is already the same on every system, bit
for bit, and the falling body uses the same arithmetic. So every machine works out the same fall from the same start, nothing
has to be sent, and a save in the middle of a fall goes on as if nobody had saved.

**The start does not come from the picture.** Which moment of a step somebody is in is known to each machine alone, and two of
them are never at the same one. So the fall begins with the pose of the skeleton file, turned to where the person looks: along
their way when they walk, or to a player who is so near that they notice them. The picture has them turned like that too, and it
goes over from the animation to the fall within 0.3 seconds. In that time the person already sinks, and the eye takes the two
for one movement.

**Whoever sits or lies is in a pose that every machine knows** ([places of people](../features/engine-people-on-places.md)): the
simulation has chosen the animation, and it is the same moment of it for all. So the fall of such a person begins with the bones
as the animation has them in its first moment. When that cannot be read, or nobody knows a pose for the place, they start like
somebody who stands there.

A body in such a pose is in its chair already: the pose has the thighs in the seat and the back in the rest, by a few units. So
its own chair only holds: a part goes no deeper into it, and is not brought out of it either. For a part that comes from outside
that is the same as every other thing does. A limit of half a second was tried first. Whoever still sat there after it was
thrown up by the whole of these units in one tick, so there is no limit. Which thing it is belongs to the state, and a save has
it.

```mermaid
flowchart LR
  hit["a death, a key, a script, a mod"] -->|"command fall: who, push, where"| fallen
  files["skeleton file"] --> limbs["Limbs: parts, joints, limits"]
  limbs --> step
  subgraph simulation
    fallen["store physics.fallen: every part"] <--> step["system physics.fall"]
    solids["solids of the cells"] --> step
    step -->|"moved"| place["place of the person"]
  end
  fallen --> picture
  anim["animation of this machine"] --> picture["picture: 0.3 s from one to the other"]
```

## The parts and the joints

They come from the file of the skeleton: [the spec](../../specs/nif/joints.md) says what stands there and how sure each claim
is. A part has the shapes, the weight, the middle of the weight and the friction of its body. A joint has the two parts, the
point that they share and how far they turn against each other: an elbow about one line between two angles, a shoulder within a
cone, within two angles towards one side, and with a twist. `Limbs` is made once for a skeleton and a size of a person. It
follows from the files alone, so it is no state. It is made before somebody dies, beside the game, for everybody around a player:
the [README of the game](../../crates/nvsim-game/README.md#what-holds-a-body) says how.

The solver does not take everything as it stands:

- **A part is as solid as a few balls** that fill its shape: two to seven along a capsule, up to nine in a flat box. A ball has
  one nearest point to everything, and it never catches on an edge.
- **The pose of the file is right.** Every animation begins there. One joint in eight has its two ends more than a unit apart in
  that pose, and one hinge in seventeen is out of its range. So the ends are brought to their middle, both lines of a hinge to
  one, and no joint is tighter than it is at rest. Otherwise a body that is only let go would jump.
- **Two angles are read the way that fits the animations best**, because no page says how they count: to which side a hinge
  grows, and which of two bones the plane of a joint is measured against. The spec has the counts. For the twist the counts
  decide nothing, and it is a guess.
- **No part is much lighter than what it has to hold.** A step goes over the joints one after the other, and between two parts
  of very different weight that settles nearly nothing: the light one goes back and forth between the heavy ones. So a part
  weighs at least a twentieth of the heaviest one, and at least half of all that hangs on it, where the heaviest of its
  neighbours does not count. The second changes nothing for people and hounds, but the joints of a made-up robot, eight heavy
  legs on one light body, opened by eight units without it.
- **No part is much easier to turn than what it has to turn.** It turns at least as hard as if half of its weight were as far
  from its middle as its joints are, and at least a tenth as hard as the second hardest one of its neighbours. Many bodies in
  the files are short pieces with joints far outside of them. In the falls of all real skeletons the widest joint in 97 of 100
  falls went from 2.9 to 0.8 units by these two rules, and the hip of one robot no longer trembles. A thin limb also has a
  little of the whole resistance about its own line, or it would whirl.
- **Every joint has a little room**, two degrees to each side. Some files have joints that cannot turn at all. Such a one is
  always beyond one of its ends, and what puts it right there puts it wrong at the other: a small creature trembled on its legs
  for twenty seconds.
- **What hangs on no joint goes with the bone above it.**

## The solver

It is position-based dynamics with small steps. These are its sources, and no code of any of them was used:

- M. Müller, B. Heidelberger, M. Hennix, J. Ratcliff: *Position Based Dynamics*, 2007. The places are put right, and the speed
  is what became of the place.
- M. Macklin, M. Müller, N. Chentanez: *XPBD: Position-Based Simulation of Compliant Constrained Dynamics*, 2016.
- M. Macklin and others: *Small Steps in Physics Simulation*, 2019. Many small steps with one round each hold better than one
  large step with many rounds.
- M. Müller, M. Macklin, N. Chentanez, S. Jeschke, T. Kim: *Detailed Rigid Body Simulation with Extended Position Based
  Dynamics*, 2020. Bodies that turn, how a push at a place moves and turns one, and the limits of joints.
- M. Macklin, M. Müller, N. Chentanez, T. Kim: *Unified Particle Physics for Real-Time Applications*, 2014, section 4.4. What a
  body begins a step with is put right without giving it a speed.
- Y. Saad: *Iterative Methods for Sparse Linear Systems*, 2003, chapter 4. What going over a list there and back does to the
  error.
- P. Dobrowolski: *Swing-twist decomposition in Clifford algebra*, 2015. What of a turn is a lean and what is a twist.
- C. Ericson: *Real-Time Collision Detection*, 2005. The nearest points.

It was taken because a joint that is pulled apart comes back by a way and not by a force. It needs no list of solved equations
from the tick before, so the state is only what is seen. And it is short enough to be read.

A tick has 5 to 24 steps: as many as it takes so that nothing goes further than half a unit in one, no part towards what it is
about to touch, and no end of a joint against the other end. A joint gives way only where a part is stopped hard, so a hard hit
is worked out finely, and whoever flies or sinks down costs little. In each step:

1. every part goes where its speed takes it, a little faster downwards than before;
2. once for each joint, from the hip outwards, it brings its two points together, then turns its parts back within their limits;
3. parts that must not go through each other are pushed apart softly;
4. every ball that is in something comes out by the nearest way, and friction takes back as much of its slide as the weight on
   it allows. What slides slower than 30 units a second sticks: its friction is half as strong again;
5. the same for each joint in the opposite order, back to the hip, and once more for the balls that touched something;
6. while the points of a joint are still more than a quarter of a unit apart, the last four again, at most eight times;
7. the speed of a part is the way that it went in this step, as far as that counts (see below). What comes out of something gets
   no speed from it;
8. the two parts of a joint lose some of the speed with which they turn against each other. That is the flesh, and it grows with
   the time that the body has been on the ground.

**Nothing gets energy from being put right.** One round does not settle all joints of a body. A person who folds up on their
feet presses knees, hips and back against their limits at once, and what one step leaves over the next one puts right. In the
papers that way back becomes a speed. But then what is left over is a pressed spring, as strong as the weight of the part over
the square of the step: when a hit cuts the tick from 6 into 11 steps, the same angle holds 3.4 times the energy, and the head
gets it. In the first version the head of a person who only let go flew up by it, with energy that would have lifted the whole
body by 125 units. So **a way back gives a part speed only out of the energy that the joints and contacts took from the body in
the same step**. The rest of the way it is only put right. Height is energy too: when such a way lifts the body out of the
ground, that is taken from what may be given back, and what is still owed goes on to the next step. No single push can add
energy by these rules, however many steps a tick has, and no speed has to be cut off.

The tests hold every fall against it (`limp/tests/energy.rs`): a person, a hound and a robot with eight legs fall on seven
grounds, let go, running, hit and thrown, to four sides. The energy of movement and height never rises within a tick by more
than what would lift the whole body by half a unit, and in a whole fall not by a unit, which is 14 millimetres. The [lane over
every original file](../features/game-data-lane.md) lets every skeleton of the player's own files fall in three ways and counts
the same.

What the rule takes away is the pressed spring that held the joints together, so each joint is now solved as a whole: the push
that brings its points together is worked out for all three directions at once, and its parts turn about the joint and not each
about its own middle.

**There and back.** The papers go over the joints in one direction. What one way leaves to put right depends on the order. Of 73
skeletons of real files 4 shook faster and faster in the air by it, where nothing touched them. The way back in the opposite
order makes the error one that only gets less, whatever the order was.

**A joint holds.** In 720 falls of the three made-up bodies no joint opened by more than 1.2 units, 17 millimetres, and in 97 of
100 by less than 0.7. That is the moment in which somebody is thrown on an edge. The three falls of each real skeleton are below
0.9 units in 97 of 100; the worst is 2.6, in a creature of 32 parts that is thrown. An angle was at most 14 degrees beyond its
limit, for a moment.

**The ground is never passed.** A triangle of the ground is solid all the way down, a plate from the side from which a ball
came, and a ball that is faster than its own size is tested along its whole way.

**It comes to rest.** When no part and no end of a part has gone further than at 8 units a second for a third of a second, the
body lies. What counts is the way that a part went and not its speed: a hand that is pressed against its joint has a little
speed all the time, and every step takes it back. In its first second on the ground nobody lies: who is tall and stands begins
to fall slowly. From then on the bound grows, to twice as much after four seconds more, and so on, while the flesh takes more
and more of the speed. A tick that is not calm takes away four that were, and not all of them: whoever creeps down a hill slips
now and then. So a hand that trembles under its body comes to an end, and nobody is stopped in the middle of a movement. In the
tests a person lies after 2.6 seconds in the middle and after 5 at most, a hound after 3 and 7. Every real skeleton lies within
eight seconds. A body that lies has no speed, its places are in steps of 1/64 of a unit and its turns in steps of 1/32,768, and
no tick changes it. It costs nothing but one look in every second at whether something still holds it: when the table under it
is gone, it falls on.

**What it costs.** One falling person takes 0.06 ms of a tick, five take 0.30, ten 0.61 and twenty 1.24, over the first two
seconds of the fall. The aim was 0.1 for one and 0.6 for ten. A hard hit costs up to three times as much for a tick. A hundred
who lie take 0.003 ms together. The [read me of the crate](../../crates/nvsim-physics/README.md#what-it-costs) has the table.

**The same on every system.** All arithmetic is addition, multiplication, division and roots of 32-bit numbers in a fixed order,
with the switches that `nvsim-physics` has for this already. No sine is taken in a tick. A test holds one hash of the exact bits
for Linux, macOS and Windows. Machines of a session compare in steps of 1/16 of a unit, like for a speed.

## The picture

`nvengine-actors` draws whoever is in the store from the parts and no longer from an animation. Each part gives the place of its
bone. A bone without a part keeps its place beside the bone above it, as the last pose of the animation had it. When the fall is
first seen, the picture notes how far each part was from it in the animation, and how it was turned against it. This is added to
the fall and fades within 0.3 seconds, so nothing jumps and each part has the speed of the fall at once. Between two ticks the
places are mixed too, as for people who walk. A machine that joins later, or loads a save, sees no way over: the body lies
there. In a frame the main world takes 0.01 ms more for one who falls than for one who stands, 0.02 for five and 0.06 for
twenty. Who lies costs what somebody who stands costs.

## How to let somebody fall

The command `fall` has who, a push in kilograms times units a second, and where it hit. Half of the push goes into the part that
is nearest to that place and half into the whole body. A second push on somebody who lies wakes the body. The event `fell` comes
once, in the tick in which the fall begins, and `rests` each time that the body comes to rest. Of whoever cannot fall, `stays`
is said once in the place of both. When the health of somebody is out, the game gives the same command without a push; a fight
that knows its hits gives one with it.

## A skeleton without bodies

Some skeleton files have none (the counts are in [skeleton-joints](../../specs/observations/skeleton-joints.md)). What the
original does with such a creature is not known here. In this engine **it falls over in one stiff piece**: a box around all of
its bones, of 60 kilograms, with the start of a turn over its longer side, because a box would stand like a chair. It slides,
rolls and comes to rest like every other body, and one that flew falls down. That looks like a statue, but nobody dead stands or
hovers there. When a skeleton cannot be read at all, whoever has it stays as they stand; that is said once in the report of the
start, and costs nothing from then on.

## A skeleton that nothing can move

A body that weighs 0 kilograms cannot be moved: `[documented]`, claim C8 of [solid-shapes](../../specs/nif/solid-shapes.md). A
skeleton whose bodies all weigh 0 **does not fall at all**. Whoever has it keeps their place, no box is put around the bones,
and the event `stays` says so. Its health is out all the same.

The files have such a weight only at a single body: 8 of the 12 skeletons with one body in New Vegas, and 6 of the 9 in Tale of
Two Wastelands. The other two marks of that body say the same, that it does not move at all and that it is fixed. No skeleton
has a body of 0 kilograms among others with a weight. If a mod has one, it falls with the others and weighs 2 at least.

## What a body adds to a save, and how long it stays

A part at rest takes 28 bytes, its place and its turn, and the whole body about 540 for a person of 18 parts. One that still
falls takes 24 more for each part, for its speeds. So a thousand dead people are about half a megabyte. A part at rest is in
steps that fit into 14 bytes, so half of that is possible when somebody needs it.

The bodies stay forever in this engine. The original clears them away with the cell:

- A cell expires when the player has been away for the hours of the setting `iHoursToRespawnCell`, which is 72: `[documented]`,
  claim C7 of [time-and-cell-reset](../../specs/world/time-and-cell-reset.md). A cell of an encounter zone that never resets
  keeps what it has: `[documented]`, claim C11 there.
- When it is loaded the next time, whoever died in it and has the mark *respawn* stands there alive again: `[documented]`, claim
  C15 there.
- Whoever has no such mark is gone, the body too: `[hypothesis]`, claim C16 there. The request
  [cell-reset-contents](../../specs/observations/cell-reset-contents.md) asks for it.

So the reset of cells (`nvsim-time` knows already when one is due) is the place where bodies go: it takes them out of the store
`physics.fallen`, and with it out of the save.

## What a body is not yet

- **Nobody stands up again.** A knockdown (`physics.ragdoll.knockdown`) needs an animation for it, and the store is ready: who
  is taken out of it is a person like before.
- **Bodies do not hold each other**, and people walk through them.
- **Nobody drags or carries one.**
- **No stiffness of a dying person**: the file of the game with poses for dead bodies is known by its type and not read.
- **Not everybody falls over.** Who has a wide foot or a heavy base keeps standing with the parts above it at rest: a robot of
  20 parts, and what stands on a base of 1,000 kilograms and more. Their files hold them that way.
- **Whoever stays moves on in the picture.** The animation of standing goes on for somebody who is dead and cannot fall, because
  no death is played yet.
- **Corners go into the ground**, because a part is as solid as its balls. At rest, the shapes of the files are less than a
  tenth of a unit deep in half of all falls, less than 2.5 units in 97 of 100, and 19 at most (27 cm).
- **Only one group of bodies falls.** Two files of each game have five groups that no joint holds together. The heaviest group
  falls, with 6 of 17 bodies in one and 5 of 16 in the other, and all other bones go with the one above them.
- No blood and no wounds.

## Choices that the owner can change

| # | Question | Chosen, because it is the easiest to change |
| --- | --- | --- |
| F1 | Does everybody see the same fall? | Yes, from the first moment to the last. Another answer would only take the store away |
| F2 | Does a body slide forever down a hill? | No. The longer it is on the ground, the more counts as lying (above), and in the tests everybody lies within seven seconds on a slope of 27 degrees, even when thrown down it |
| F3 | How long do bodies stay? | Forever, like every other thing. The original clears them away with the cell after three days ([above](#what-a-body-adds-to-a-save-and-how-long-it-stays)), and that belongs to the reset of cells |
| F4 | How strong are pushes? | As physics says. One number of the simulation makes all of them stronger: `Rules::pushes` of `nvsim-physics`, which is 1. The files give a weapon a number from 5 to 100 for it, mostly 10 to 30, and no unit (`[observed]`). That the original throws people further is a `[hypothesis]`; the request is [push-of-a-death](../../specs/observations/push-of-a-death.md) |
| F5 | Do people stop at a body that lies? | No, they walk through it, as they do through each other today |
| F6 | What does a player see who dies? | Nothing new: a player does not fall. It needs an eye beside the body and a menu first |
| F7 | When does the fall begin? | In the tick after the one in which the last health is gone. No death is played before it |
| F8 | What does a creature do whose skeleton has no bodies? | It [falls over in one stiff piece](#a-skeleton-without-bodies) |
