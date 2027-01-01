# The demo town

Summary: make Tamarisk Junction, a made-up desert town of the 1950s with its plugin, archive and views, from code alone (`cargo run -p nvdev-town -- write`).

A town to look at, walk through and measure the engine with, for whoever has no game at hand. Tamarisk Junction is a road stop on
County Road 7 with two blocks of houses along Alder Street, long left to the sun and the rain, and a small city behind the hole
at the end of that street. Everything in it is made by code: its plan, its shapes, its materials and its name. Nothing comes from a
game, and nothing is made after a place, a model or a sign of one.

It is written as the files that a game has, a plugin and an archive, so the engine opens it as it opens a game.

## State

Partly built. The plan of the town, the desert around it, the weathers, the files, the houses, the streets, the poles with their wires and
lamps, the road stop, the cars, yards and furniture, the city, the street of tomorrow, and the people with their clothes are there.

## How to use it

In a checkout:

```sh
mise exec -- cargo run -p nvdev-town -- write
```

That writes three files into `.synth/town/`, which Git does not see:

| File | Holds |
| --- | --- |
| `Town.esm` | The world with its land, cells and weathers, every kind of thing, where each one stands, the rooms, and the people |
| `Town.bsa` | The models, those that are seen from afar, and the pictures of the materials |
| `views.json` | Nineteen views to look at: where the eye is, what it looks at, the hour and the weather |

Open the folder with the example `town_walk` of `nvengine-app` to walk through it.

| Words after `write` | Do |
| --- | --- |
| a folder | Writes there. It is made when it is not there. |
| `--kit <name>` | Only this kit. It can be given more than once. |
| `--pixels <number>` | The longer side of each picture: a power of 2 from 16 to 4096, 1024 without the word. Fewer pixels are faster to make. |
| `--seed <number>` | Another number makes another town with the same plan: other boards are missing and other walls are stained. |

### The people need one more step

Their bodies and faces are worked out from a free model of a human (MakeHuman's base mesh, CC0 1.0), which is not in this
repository. Bring it once, 10 MB, before the town is written:

```sh
mise exec -- cargo run -p nvdev-town -- fetch
```

It goes to `.synth/sources/`, and each file is checked against its digest. This is the only command here that reaches the net. Without
it the people are round stand-ins with the same names and clothes, and `write` says so.

### On the site

The page "Live demo" of [the site](site.md) shows the town and other made-up worlds as the engine draws them. Every picture is
drawn by a command, in `apps/raul-ui` of a checkout:

```sh
node scripts/pictures.ts all           # every picture
node scripts/pictures.ts junction      # one of them; the page says the name below each
```

It needs mise, a graphics driver for Vulkan, DirectX 12 or Metal, and `cwebp` and `img2webp` of libwebp, on the path or named in
`CWEBP` and `IMG2WEBP`. It writes the town when there is none, which fetches the model of the people, builds the examples that
draw and writes each picture into `public/pictures/` in two sizes; the flight and its first picture have one size. The
script keeps `LD_LIBRARY_PATH` and `VK_DRIVER_FILES`, and no other variable, from cargo: the programs that draw get both. The list of the pictures with their texts
and the words for each program is `apps/raul-ui/src/site/pictures.ts`. Look at every picture before you keep it.

## What happens

- **The same seed gives the same bytes on every system.** So a picture of the town from today can be compared with one from
  last month.
- **What is wrong is named before anything is written**: two kits with the same numbers, two things with one editor id, a thing in
  the town that nobody makes, a shape with a hole in its numbers. Then no file is written.
- A view whose room nobody has built yet is left out, and the program says which one.
- A game in the town begins at noon on 10 May.

### The houses

Thirteen houses stand along Alder Street, on both sides of Second Street, and three of them can be entered: those on the lots 5,
10 and 14. Of a fourteenth only the footing and the chimney are left. They follow three plans of the 1950s:

- a small one with one storey, its gable to the street and a porch over half of its front;
- a wider one with one storey, a low roof and a porch along the whole front;
- one with two storeys and a small porch before the door.

Each is built of about a hundred pieces on a grid of four feet: walls and windows, corners, gables, roofs, gutters, chimneys,
porches, steps, doors, and what people hung on them. Inside there are papered walls, a kitchen with tiles, ceilings and floors.

A house has one of four states, and each side can have its own:

| State | How it looks |
| --- | --- |
| Kept | Faded paint, whole windows |
| Worn | Paint that peels, a board that hangs, a broken pane, a stain below a window |
| Broken | Boards are gone, windows are nailed shut, plaster has come down to the laths |
| Ruined | One sees through the walls, and part of the roof lies on the ground |

The south block is kept or worn, and the north block is broken or ruined.

### The road stop

- **Dot's Diner**, a long low building of ribbed steel with round corners of glass blocks. It can be entered: a counter with stools,
  booths, and a pass to the kitchen.
- **Pallas Gasoline**, a filling station with an office, two bays with a pit in one, and a canopy over two pumps.
- Signs of glass tubes on pylons and roofs, two billboards, the water tower with the name of the town, and a shelter where the bus stopped.

A tube or a lamp that burns also gives light, and one on a broken piece is dark.

### Cars, yards and rooms

Four bodies of cars lie on flat tyres, on their axles or burnt out, thirteen in all. Fences, mailboxes, washing, swings, drums and
sheds stand in the yards, and what a family left is a list for each lot. The three houses that can be entered have furniture. Between
them lie rubble, drifts of sand, paper, tins and dry plants, more of them where a lot is ruined.

### The desert

The town lies in a desert after the Mojave, 800 metres from side to side:

- **The ground** has six kinds: earth, paler earth where plants grow, a skin of dark stones on old flats, gravel, sand with ripples,
  and mud that dried and split. Water and wind say what lies where.
- **Three washes** are dug into it. They come from the mountains and from the rocks, go below the county road through its two
  culverts, and end at the dunes. One bank is steep and the other flat, with bars of gravel and dried pools in the bed.
- **Dunes** up to eight metres high lie in the south-east, with a slow side to the wind, a sharp crest, and a steep side behind it. Some
  of the sand lies on the county road.
- **Rocks**: swells of granite with piles of round boulders, ledges, and ten table mountains. Their cliffs are made of hard and soft
  beds with joints through them, and what broke off lies on the slope below, from the size of a fist to that of a car.
- **Beyond the land** a plain goes on to three ranges of mountains, each bluer than the one before it. Nobody can walk there.
- **Plants**: barrel cactus, cholla, prickly pear, beavertail, Joshua tree, yucca, creosote and burrobush, each young, grown, old and dead.
  They stand where they would: thick along a wash, Joshua trees in groves, each cactus in gardens of its own, few on the flats and none
  on a road. Between them small bushes and dry grass grow by themselves on the paler earth.

The same seed gives the same desert.

### The city

Three blocks along Meridian Avenue, north of the hole in which Alder Street ends, as people of about 1950 dreamt of the time to come:

- the **tower**, fifteen storeys of stone fins with bronze between them, set back twice, with a globe on its crown. Seen from the town it
  stands in the middle of the street;
- **Hotel Perihelion** with its name on the roof, whose lobby can be entered: a desk with a box for each key, two lifts of which one stands
  open, a chandelier that hangs aslant;
- the cinema **Vesper** with its marquee and an upright sign that flickers, the **Tamarisk Trust**, a parking house with open decks, shops
  on the ground floors, and houses of flats and offices behind them;
- the **Brindle Grocery** in the house whose corner goes round, which can be entered too;
- a square with a dry fountain and a statue, a bus that got no further, lamps, wires, two bridges between the houses that broke in the
  middle, and wrecks.

From the west to the east the houses are worn, kept, worn and broken. One lost its corner, and one sees the paper on the walls of its
rooms; in another the floors hang from their steel. A fire went through some windows of the tower. At night a few windows, three street
lamps and two signs have light.
### The people

Twelve people live here, six women and six men from 27 to 72 years. All of them are invented. Each has a face of numbers, as an editor
would give it, hair, eyes, hands with fingers, something to do, and an outfit that nobody else wears. Clothes are cut and sewn for
three weights of a body and both sexes, hang by their own weight, and are kept, worn or ruined, as the houses are.

### The street of tomorrow

What people of about 1950 thought every street would soon have, long broken. It stands in the town and in the city, where a place tells
what happened:

- a **coach** of fluted steel stopped between the diner and the road. Its door is open and one can walk through it. The bags of those who
  waited stand in a row, a ball and books were left inside, and by the kettle and the lamp at its last bench someone lives there now. A
  **telephone booth** beside it leans, and its receiver hangs on the cord;
- the **bus** of the city lies on its side in the desert before the first houses, with sand against its roof;
- **stops** with a wing for a roof along Meridian Avenue: one still has light, one hangs, and one has its tip on the ground;
- booths at the corners, and two **telephones with a picture**, eggs of steel with a stool. On the glass of one rings of light still move;
- **cars of tomorrow**: one with tall fins below a bubble of glass, one whose hood is open over a machine that nobody can explain and that still
  glows, and one that floated and lies on its belly;
- **machines**: cold Sunup, a box for *The Meridian Call*, parking meters, a street clock that stopped, a robot that swept Alder Street until its
  cells were empty, robot policemen at two crossings, a rocket for children before the grocery, and lamps with rings;
- **signs**: a comet and an atom of glass tubes of which about half still burn, posters, and before the hole a board that shows the city as it was to be.

### A new kit

A kit is a folder below `crates/nvdev-town/src/kits/` with a `mod.rs` that has `pub fn kit() -> &'static dyn Kit`. The build finds
it, and no list names it. The words that it is written in are in `crates/nvdev-town/src/kit.rs`.

## Limits and known faults

- A house costs more than the plan of the town gives it: from 38,000 to 54,000 triangles and not 18,000. The engine does not
  draw far models yet, so it draws all that is loaded as if one stood before it, also what is behind a house. Thirteen of the nineteen
  views have more than the 1,000,000 triangles of the plan, and ten more than its 2,000 things. The most are 3.51 million and 9,827.
- From farther away than about 240 metres the city is not drawn at all.
- The rooms do not know the hour: the light in them, and the day behind the panes, are the same at night.
- A lamp cannot say that it burns only in the dark: those that burn at night burn by day too.
- The road stop has up to a fifth more things to draw in a view than the plan gives it, and a car up to 16,000 triangles and not 12,000.
- The weathers are in the files, and [the sky of the engine](engine-sky.md) does not read them yet: each view has a clear sky, also
  those in dust and in rain.
- The engine does not follow the records of people yet, from a person to face, hair and clothes: the views name their files.
- People have no far model, so each costs up to 25,000 triangles from any distance. A skirt goes with the legs and does not swing.
- Nothing moves in the wind. The kits say of washing, wires and hanging lamps how they swing, and `write` makes no
  [file with marks](wind-marks.md) of it yet, because it is not settled where such a file lies.
- The far models are for things that are seen from the other end of the town. The land is loaded up to about 400 metres from the eye.
  Beyond that one sees a coarse form of it, with the cliffs, that belongs to the desert.
- The desert has more to draw than the plan foresees, because the plan has no row for it: up to 170,000 triangles and 360 things in a
  view. The things of one view and those of another differ much, as its Joshua trees are seen from far away.
- The small bushes and the grass that grow by themselves are drawn only by an engine that reads the records of grass.
- No moon shines on the town at night. Its light is the one that the weathers give the night, so one sees the way and few colours. An
  engine that does not read that light from the weather draws open ground much darker.
- The town is no quest and no story. Nobody in it speaks.

## Where it lives

- The crate: `crates/nvdev-town/`, with its [README](../../crates/nvdev-town/README.md). `src/map/` says where everything is, `src/kits/`
  holds the kits, and `src/write/` makes the files.
- The materials: `crates/nvdev-materials/`.
- The tests: those beside the code, and `crates/nvdev-town/tests/folder.rs`, which reads every file back with the readers of the
  engine.
