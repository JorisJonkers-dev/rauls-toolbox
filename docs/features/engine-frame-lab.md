# The frame lab

Summary: measure how fast the engine draws a town or your own game as it is played, and find what stutters or hangs (`cargo run --release -p nvengine-app --example frame_lab -- quick --town <folder>`).

The program for whoever makes the engine faster. It plays: it stands, turns quickly, opens a menu, lets a day go by, walks over the
borders of cells and goes through a door. Time is real, no frame is held back, and nothing waits for the graphics card that would
not wait in play. The other example that has numbers, [`town_walk --numbers`](engine-town-walk.md#the-numbers), waits for the card in
every frame, so it says what a frame costs and not how fast it comes.

What it prints is times and counts. No picture, no word and no file of a game is in them.

## State

Built, as an example for whoever works on the engine. See [Limits](#limits-and-known-faults).

## How to use it

In a checkout, in the folder `engine`, and close what else needs the processor or the card:

```sh
# The made-up town, which needs no game.
mise exec -- cargo run --release -p nvengine-app --example frame_lab -- quick --town ../.synth/town
# A Tale of Two Wastelands installation: the folder of the game, with the installed files over it as a mod.
mise exec -- cargo run --release -p nvengine-app --example frame_lab -- quick --game <folder> --mods <folder> --places <file>
```

The second is the main case, because it has the most of everything: two games in one, with the scripts, the people and the things
of both. Write [a file with places](#a-file-with-places) for it once, and every run after that takes about a minute. Then:

1. Keep a copy of the program before a change. Then change something, and build it.
2. Run the copy with `--baseline`, and right after it the new program without the word.
3. Read the last line. It says `as fast as the baseline`, or what got better and what got worse.

After a change in `nvengine-app` it is built again in about a minute, and after one further down in some more. The folder of
a game is only read. The two suites are:

| Suite | Does |
| --- | --- |
| `quick` | Each place once, in less than a minute with everything. |
| `soak` | Far ways one after another and a walk, again and again for ten minutes or for `--minutes <number>`. In each round a new game begins, one is loaded in the pause, and one continues from the first screen. It also says whether the engine needs more and more memory, its own and that of the card. It refuses to begin when the shell has settings for the allocator of the system. |

Words after that change the run:

| Words | Do |
| --- | --- |
| `--town <folder>`, `--game <folder>` | A written town, or the folder of a game. |
| `--mods <folder>` | Puts the folder of a mod over the game. The word can come again, and the last folder wins. |
| `--places <file>` | The places of the suite. Without it the lab has places in the town, and looks for some in a game, which takes a while. |
| `--only <word>` | Only the places with this word in their name. |
| `--seconds <number>` | So long at each place. |
| `--in-turn` | The render world draws after the main world. Without it both work beside each other, as in a window, and a frame takes as long as the slower one. |
| `--many-threads` | Many threads go through the steps of the game, and not one. To compare the two, run the lab with it and `--baseline`, and then without. |
| `--size`, `--quality`, `--style`, `--set <name>=<value>` | As in [the walk through a town](engine-town-walk.md). Without them it is 1920x1080, `ultra` and `enhanced`. |
| `--baseline` | Later runs are compared with this one, unless it was not quiet. |
| `--results <folder>` | Where the reports of all runs stay. Without it that is `raul-lab/frames` in the folder for the state of programs (`$XDG_STATE_HOME`, or `~/.local/state`). |

Build it in the profile `release`. The profile for development runs the engine's own code several times slower, so its numbers say
nothing.

### A file with places

A line is what the player does, a name, and where. What follows `#` is a remark.

```text
stand street  --view junction
turn  corner  --view junction --seconds 4
walk  hills   --at 0000003C 1200 -5300 800 --look 90 --hour 16 --speed 12
come  door    --view house-inside
```

`--view` is a view of a town. `--at` has the number of a worldspace or a room and a place in the units of the game, `--look` a
direction in degrees and `--hour` the hour of the day.

| Word | The player |
| --- | --- |
| `stand` | Stands and looks. |
| `turn` | Turns round once in 1.6 seconds, again and again. |
| `walk` | Goes straight ahead over the ground, 12 metres in a second or `--speed`. |
| `menu` | Opens and closes the pause: once for half a second and once for more than a second, because the game has more to do after a longer rest. |
| `hours` | Stands while 6 hours go by in a second, or `--speed`. |
| `come` | Is at the place of the line before, and comes to this one at once, as through a door. What is loaded then is in the frames. |
| `load` | Stands there, saves the game and loads it again, as from the pause. The place lasts until all is there, a minute at most. |
| `begin` | Leaves the game for the first screen, and half a second later begins a new one there. The time until all is there counts from then. The place lasts until then, a minute at most. |
| `continue` | Saves the game and leaves it for the first screen, and half a second later continues it there. The rest is as with `begin`. |

## What it says

Three tables: the frames of each place, the parts of a frame, and the passes of the card. All times are in milliseconds. A frame of 2
is 500 frames in a second.

| Column of the first table | Is |
| --- | --- |
| Half within, 99 of 100, the worst | How long the frames were. The first says how fast the engine is, the other two whether it stutters. |
| Main world, render world, the card | What each of the three worked on the frame in the middle. They work beside each other, so a frame is about as long as the slowest of them, and only that one is worth making faster. Beside the time of the card stands how fast it ran, because a card that has less to do runs slower: an RX 7900 XTX at 1,550 MHz with 240 frames in a second, at 2,000 with 310 and at 2,950 with 1,000. |
| Without a tick, with one | See below. |
| A tick | One step of the game's rules, scripts and people, on average. |
| Over 3 ms, over 8 ms, stutters | How many frames were so long, and how many were much longer than those before them. |
| Cells | How many came near or were left. |
| All there | After how many milliseconds everything was loaded for somebody who came, and the loading screen was gone. |
| Behind the loading screen | How many frames showed nothing but the loading screen, and the worst of them. No other column counts them. When one took more than 100 ms, nothing moved on the screen for so long and the program looks as if it hangs. The run is `TOO SLOW` then, and a line names the cause. |
| Others | How many threads of the processor other programs had meanwhile. Above two the numbers say little. |

The second table has the parts of the main world (input, ticks, loading, menus and so on) and of the render world, each with the frame in
the middle and the one that 99 of 100 do not pass. Its last row has the draw calls: how often the engine told the card in one frame to
draw something, for the picture, the shadows, the reflections and the water. Each of them takes the render world about a microsecond.

The game makes 60 ticks in a second whatever the frames do. At 100 frames in a second most of them have a tick, and at 400 only a
few, so the frame in the middle of all jumps when the engine gets faster. That is why the first table also has the frame in
the middle of those without a tick and of those with one.

Below them is a line for each of the worst stutters, such as this one:

```text
frame 2113 took 41.0 ms instead of 1.9: reading files (reading files 38.2), 2048 KiB read; 25 cells 12 ms before; before it 1.9 1.9 2.0 1.9 1.9
```

A stutter is a frame that took twice as long as the one in the middle of the last 128, and at least 2 ms longer. The cause is what
took more than usual in it, when that is at least a third of the delay:

| Cause | Is |
| --- | --- |
| ticks | The game made a tick that was too long. |
| reading files | The main thread read files meanwhile. |
| loading | The main world took in textures or meshes. |
| the main world | It did something else. |
| making pipelines, uploading, the render world | The same for the render world: new pipelines, new textures and meshes, or something else. |
| the card | The card was late and somebody waited for it. |
| other programs | The system gave the processor to another program. Such a run says little. |
| unknown | Nothing of this has a third. |

A late frame need not be the fault of the engine: its threads can be ready while no processor is free, because another program or
another thread has them all. So the verdict says how many of the frames over 8 ms had a thread that waited for a processor for half
a millisecond or more, and how many of them would not be late without that. They still count. Below the stutters stand the longest
of them with the thread that waited:

```text
lake: 4 over 8 ms (4 of them waited 0.8 to 2.0 ms for a processor, and 3 would not be late without that)
  frame 812 took 9.4 ms; for a processor waited the main world 0.0, the render world 1.9, one of the pool 0.2
```

Of the pool that works for both worlds only the thread that waited longest counts, because its threads wait beside each other. The
row `waited for a processor` of the second table has what is usual. Only Linux counts it; elsewhere the verdict says that nobody
knows it.

To know which systems a cause was, build the lab with the feature `systems`. Then every line of a stutter ends with the systems that
took 2 ms or more by themselves while its frame went on, the four longest first:

```sh
mise exec -- cargo run --release -p nvengine-app --features systems --example frame_lab -- quick --town ../.synth/town
```

```text
...; slow systems: prepare_view_targets 312.0 (at most 0.4 with the processor), extract_meshes 2.6
```

The time with the processor is there from 20 ms on, on Linux. When it is much shorter than the system, that system waited: for a
driver, for a file or for another thread. Listening makes every frame longer, so do not compare the times of such a build.

The last line is the verdict. It has the slowest place, the worst frame, and what changed since the baseline:

```text
TOO SLOW: 143 frames in a second at street, half within 7.01 ms (2), 99 of 100 within 9.80 (3), the worst 41.0 at door (8); ...
```

`MORE AND MORE` stands before a memory that does not stay. That is so when it grew by more than a tenth and 300 MB since the second
round. For games that began or were loaded at a place it is 400 MB since the third one, or 100 MB since the tenth. So an engine that
keeps a whole game is found at the next one, and one that keeps a little after some more. Thirteen of each take six minutes in a
large game:

```sh
frame_lab soak --only anew --minutes 6 --game <folder>
```

It says `STOPPED` when the system had stopped the whole program for more than a second, as with `kill -STOP`. The lab waits as much
longer then, and leaves out the frame in which that was. A program that gets no processor at all for a second looks the same.

It says `THE ALLOCATOR IS SET` when the shell has a variable such as `MALLOC_ARENA_MAX`. A player has none. It changes how much memory
the engine takes, and how long a game takes to begin, to load and to leave. The usual ways take the same time with it. Take it away for
a run that counts:

```sh
env -u MALLOC_ARENA_MAX -u MALLOC_TRIM_THRESHOLD_ <the lab>
```

It begins with `NOT QUIET` when other programs had more than two threads of the processor at a place, and then the numbers say
little. The first table has that for every place.

It begins with `CARD FULL` when the graphics card had no room for what the processor writes for it. Without resizable BAR the
processor sees only 256 MiB of the card, all programs together, and when they are full a frame can take six times as long. So the lab
marks a run that began with more than half of them taken by others, and one that filled them. Close a browser or a game then, and
measure again. Below the first table stands how much was taken before the engine began, and the most at a place:

```text
The processor sees 256 MiB of the memory of the card. 87 of them were taken before the engine began, and 118 at most, at people.
```

The line after it says in how many of its first frames the engine made room for the commands of a frame. When it says that no room
was made, the first frames with something new take 2 to 5 ms longer, so do not compare such a run with others:

```text
Room for the commands of a frame was made in the first 20 frames.
```

The numbers in brackets are what the engine has to reach at 1920x1080 with `ultra` on the graphics card RX 7900 XTX. The exit code
is 0 when it does, nothing is slower than the baseline and no error was logged, 2 when not, 3 when the engine hung, and 1
when it could not be measured.

### Changes

A run with `--baseline` is kept for its suite, places, size, settings and card. Every later run of the same is compared with it. The
time at a place is cut into six slices, and a slice is compared with the same slice of the baseline. How much the differences
of the slices differ from each other says how much is chance, and only what is more than that, and more than 5 in 100, is told. So
two runs of one build, one right after the other, say `as fast as the baseline`, and one that is a tenth slower is `WORSE` with the
numbers before and now. The
last line has how many numbers changed and the greatest change of each kind, and above it stands every one. A run that was not
quiet, or had no room on the card, is never kept as a baseline.

The times of the card are compared only where it ran at the same clock in both runs, within a tenth. At another clock the same work
takes another time, so the lab says that it does not compare them. An engine that becomes faster gives the card more to do, so
expect this after every good change.

### When it does not go on

A thread watches the frames. When one does not end for 10 seconds in play, or 30 on the way to a place, it says in which part of the frame
the engine is and what the system knows about its threads, writes that into the report and ends the program. Time in which the
system had stopped the whole program does not count.

The folder of a run has these files:

| File | Has |
| --- | --- |
| `stability.json` | How the run ended, and how often the engine warned. It is written again every two seconds while the run goes on, so one that somebody kills, or that the system ends, has left a report with the place where it was. |
| `benchmark.json` | The numbers of each slice of each place. |
| `stutters.txt` | Every stutter with what each part of its frame took. |
| `stops.txt` | Only when a frame took more than 100 ms: what every thread of the program did meanwhile, in ten looks that are 10 ms apart, with the part of the frame in which both worlds were. A thread that waits for the disk names the file, which can be one of your game, so keep it to yourself. At the end it says what the whole machine did meanwhile: memory that went to the disk, waiting for the disk, and the memory of the card. A program with the feature `systems` also names the system in which each thread was. |
| `warnings.txt` | What the engine warned of. In a run with your own game that can have names from it, so keep it to yourself. |

## What can make a frame late

Every place in the engine that can make a frame late, with what it costs, when it happens and what holds it in bounds today.
A number is measured only where the repository or the ticket says so; the rest is not measured. (#765, part 1.)

| What | Where | Cost | When | Held in bounds by |
| --- | --- | --- | --- | --- |
| A tick of the game | `engine/crates/nvengine-loop/src/game.rs`, in the `Step` stage of every frame | 0.2 to 0.4 ms on average with #763 and #773 [measured, #765 comment: a TTW installation, quiet machine]; 3.8 ms in Novac before #763 and #773 [measured, #765] | Every frame that has a tick due; 60 ticks in a second | Nothing yet. The ticket waits with a thread of their own until a tick takes more than 1 ms in the middle or 3 ms in 99 of 100; the lab watches those two limits now (`ticks ...` in the last line). |
| A tick reads a model or works out solids itself | `crates/nvsim-game/src/models.rs` (`Models::solid`), `crates/nvsim-game/src/ground.rs` (`Ground::contents`) | Many times the rest of the tick [not measured; `nvengine-loop` README] | The first ticks after a start or a load, and after a jump nobody expected | The `ahead` thread (`engine/crates/nvengine-loop/src/ahead.rs`) makes them before, nearest first; `Simulation::made_in_ticks` counts what came too late. The loading screen covers the first ticks. |
| The first list of who is where | `crates/nvsim-game/src/ground.rs` (`Index::of`) | Hundreds of milliseconds in a large game [measured in #773: 585 to 659 ms in one tick of a TTW installation] | A game starts or is loaded | Made while the game loads, not in its first tick; the loading screen covers it. The system `world.who-is-where` then looks at the end of every tick, also while the world rests, so a store never says `full` in play. |
| Rows of the game come into the picture | `engine/crates/nvengine-loop/src/deltas.rs` (`Deltas::start`, `Deltas::more`) | A million references at once would stand still for two seconds [not measured; `nvengine-loop` README] | The first frame of a game, after a load, and as things change | `Deltas::start` has at most 2,000 rows of a kind, `Deltas::more` at most 20,000 in each frame after (`IN_A_FRAME`, `FIRST` in `deltas.rs`). |
| What comes with a cell | `engine/crates/nvengine-world/src/portion.rs` (`Portion`), `engine/crates/nvengine-world/src/near.rs` | A place far away brings thousands of things at once [not measured] | A cell comes near a player | The `Portion` gives each frame a time limit; all who take something in share it, the nearest first, and everyone has at least a fourth (`EACH`). Bytes on their way to the card are limited to 4 MiB in a frame (`AT_ONCE`), at 1600 bytes in a microsecond [`BYTES`; measured on an RX 7900 XTX with a Ryzen 7 5800X3D: 86 ms for 138 MB]. |
| A journey far away | `engine/crates/nvengine-app/src/arrive/journey.rs` (`Journey`), `engine/crates/nvengine-app/src/arrive.rs` | The first tick after a jump takes 13 to 44 ms [not measured; #765 comment]; a journey far away has four or five frames of 60 to 190 ms [not measured; #765 comment] | Fast travel, a door, a new game | The loading screen: `Journey` asks `is_ready_for` in every frame and sends the player when the `ahead` thread has made the place (16 cells in a piece); after `PATIENCE` (5 s) he goes all the same. |
| Files of a session are read whole | `engine/crates/nvengine-loop/src/played.rs` (`PluginFiles::for_a_session`) | 1 GB takes 0.6 s on a Ryzen 7 5800X3D, 5 s without SHA-256 in the processor [measured; `nvengine-loop` README] | A session begins | On another thread, and never for a player alone. |
| A save is written | `engine/crates/nvengine-loop/src/saves.rs` (`Saves::save`) | The copy of the state [not measured; README: "costs the frame the copy and no more"] | The player saves | The copy is in the frame, the write to the disk on a thread. One save at a time; a second is refused. |
| Saves are listed | `engine/crates/nvengine-loop/src/saves.rs` (`Saves::list`) | One read for each save [not measured; README] | At the start and after everything that changes a save | On a thread; `Saves::list` is what the last look found and never waits. |
| A pipeline is made at first sight | `engine/crates/nvengine-render-wgpu/src/shaders.rs` | Not measured | The first time something is drawn that needs a new pipeline | The loading screen waits for them (`StillToCome::shaders`); `Arrive` keeps it until they are ready. |
| Textures and meshes go to the card | `engine/crates/nvengine-assets/src/loader.rs` (`Loads::load`), `engine/crates/nvengine-world/src/portion.rs` (`Portion::on_the_way`) | 1600 bytes in a microsecond [measured, see above] | New things come into view | The `Portion` limits the bytes of a frame (`AT_ONCE` = 4 MiB). |
| A menu opens | `engine/crates/nvengine-ui-bevy/src/engine_menus.rs`, `engine/crates/nvengine-ui-bevy/src/menus/` | Not measured | The player opens a menu | Nothing special; the lab has a `menu` step in its suites and counts them (`Happens::Menu`). |
| The mirror applies what a tick changed | `engine/crates/nvengine-mirror/src/run.rs`, `engine/crates/nvengine-mirror/src/history.rs` | Not measured | Every frame with changes | One tick after the other, removals first; the rows come in the portions of `Deltas` above. |

## Limits and known faults

- The picture goes to memory and not to a window, so the time to show it is not measured, and neither is what the desktop does.
- A place of `quick` is seen after everything there is loaded. Only `come`, `walk`, `load` and `begin` have loading in their frames.
- The recorder has the time of each pass only of the last frames of a place, and not for every stutter.
- A stutter is one by reading files when the main thread read them. When a system on another thread did and the main thread waited
  for it, the stutter is one of the ticks or of the main world.
- The clock of the card, and how much of its memory the processor sees, are known on Linux only, and only when its driver says it.
- What the threads read and how long they waited for the processor is known on Linux only. Elsewhere a stutter by reading files is one
  of the ticks or of the main world.
- Another program that draws on the same card makes frames longer, and the lab cannot see it. It only sees how much memory is taken.
- Baselines are for one machine. Nothing compares two machines.
- A baseline is good for the runs right after it. Two pairs of runs with the same engine, 45 minutes apart, differed by 8 to 16
  in 100 at most places, and the lab had called three of the four quiet. The cause is not known. So do not trust a small difference
  to a baseline from earlier in the day.

## Where it lives

- [`nvengine-app`](../../engine/crates/nvengine-app): the clock, the causes and the watch are in `src/frames`, and any program with the
  engine can add them. The lab is `examples/frame_lab`.
- The reports are those of [`nvdiag-contract`](../../crates/nvdiag-contract), and
  [`nvdiag-core`](../../crates/nvdiag-core) compares them.
