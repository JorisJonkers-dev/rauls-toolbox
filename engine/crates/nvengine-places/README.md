# nvengine-places

What a place consists of beside things, people and the ground, on its way into the picture: light, water, plants, the far land, marks and emitters. It draws nothing and knows no renderer.

Role: `adapter`. The design is in [original-places.md](../../../docs/design/original-places.md), which says which group of work builds which kind.

Each kind has a folder of its own, so that several can be built side by side without a file that all of them change. These are there:

| Kind | Writes |
| --- | --- |
| [`clouds`](src/clouds/mod.rs) | `clouds` of the place: those of the weather, which [nvengine-sky](../nvengine-sky#the-clouds-of-the-weather) works out. It also reads how thick their pictures are, on another thread, and tells that crate. And it lets [lightning](src/clouds/lightning.rs) light the clouds |
| [`emitters`](#fire-and-smoke) | `emitters` of the place |
| [`falls`](#rain-and-roofs) | `falls` of the place: rain, snow, how wet the ground is, and the roofs |
| [`far`](#the-far-land) | `far_land`, `far_things`, `far_trees` and `near` of the place |
| [`glow`](#light-from-the-place) | `glows` of the place |
| [`light`](#the-light) | `light`, `fog` and `lamps` of the place |
| [`screen`](#the-look-of-the-screen) | `screen` of the place |
| [`plants`](#grass-and-trees) | `grasses` and `trees` of the place |
| [`time`](src/time/mod.rs) | `time` of the place: how long the game ran, by which everything moves that moves by itself. It stands still while the world rests, and the other kinds run after it |
| [`water`](#the-water) | `waters` of the place |
| [`wind`](#the-wind) | `wind` of the place |

## One kind of thing

A kind is a folder below `src/`, such as `src/water/`, and the build finds it. Its `mod.rs` has the function

```rust
pub fn register(app: &mut App)
```

which adds the systems of the kind. They run after the stage `Mirror` and before `Present`, as those of [nvengine-sky](../nvengine-sky) do. They read rows of the simulation, and write their own field of [`Place`](../nvengine-render#the-place) and no other one. What is too far away they leave out.

The rows are those of [nvsim-scenery](../../../crates/nvsim-scenery), [nvsim-world](../../../crates/nvsim-world), [nvsim-light](../../../crates/nvsim-light) and [nvsim-weather](../../../crates/nvsim-weather). A rule of the game belongs there and not here.

`cargo fmt` does not find these folders, because only made code names them: `rustfmt --edition 2024 <file>` does it.

## Fire and smoke

`src/emitters/` says which of the things around the camera give particles. Every thing of the scene whose model has a system of particles becomes an emitter with the id of the thing. So does every addon node in a model, with the model and the limit of the record that has its number. All nodes with one number share the limit evenly.

**The seed** is made from the id of the thing, so two fires are not alike and one fire is the same on every machine. **The age** hangs on `time` of the place, which goes with the steps of the game and rests while it does. What was placed or switched on while the game ran began then. All else has always burned: `[hypothesis]`.

The emitters are those of the things of the last frame. So they are there exactly when their model is seen, and what moves is one frame late. A thing that is gone, switched off or too far away has none, and when it comes back it goes on as if it had never been away.

## A lamp in the hand

`light::carried` gives the light of a lamp of the plugins at a place where no reference has it, such as that of the wrist computer. Whoever hangs it into `Place::lamps` takes it away too, and does so after the stage `Mirror`, because the lamps of the simulation are written in it.

## The far land

`src/far/` follows the camera through the files of far land that a game has. [nvengine-wgpu-far](../nvengine-wgpu-far) draws it. The head of [`mod.rs`](src/far/mod.rs) says what whoever draws can count on.

**Which block.** `View::choose` is a function of plain values: the cell of the camera, the near cells, how far the player wants to see, and the blocks that are there. It gives a list in one order on every machine. Land is finer the nearer it is. The block of a square gives way to the four finer ones when the square is near enough and all four are there. A block that lies wholly under the near cells is not in the list, and one that lies under them in part is marked, because it is cut there. Which way the camera looks is no value of it, so a turn changes nothing.

**What is in memory.** `View::needed` says which blocks have to be loaded from there, the most important one first. The coarser land over a finer block is always among them. So while a finer block is on its way, or when its file cannot be read, the coarser one is seen and there is no gap. Up to eight blocks are on their way at one time and up to eight go in one frame. A block that does not fit into the memory any more is not loaded, and neither is anything behind it in that order. How large a block is with its pictures is known when it is there, so for a moment up to eight blocks can be over the limit.

| Setting | Says | Default |
| --- | --- | --- |
| `far.land` | How many cells away the finest land is seen. Each coarser level is seen twice as far, the coarsest one to the end of the world | 8 |
| `far.things` | How many cells away far things are seen, and three times as far those that are marked for it | 20 |
| `far.trees` | How many cells away far trees are seen | 24 |
| `far.memory` | The most memory of the graphics card, in megabytes: meshes, and each picture once | 350 |

All of them count while playing. The numbers, and that the finer land is the nearer one, are choices of this engine. How the game chooses is not known.

**Whose files.** `nvsim-scenery` says of which worldspace they are: one can take the far land of its parent. In a room nothing of it is seen, and the blocks stay in memory for the way back. A worldspace without files has no far land. The run log says so once and names `raul lod generate`, which makes them. It says the same of one that has files but no list of far trees. The resource `FarLand` has every file that is left out, with its reason and the mod that it is from.

| What | Tag |
| --- | --- |
| A worldspace that takes the far land of its parent has the same positions as the parent | `[hypothesis]` |
| The blocks for very far are seen further than the others, and what is in one is in the other block of its square too | `[documented]`, rows `fnv-lod-object-block-names` and `fnv-lod-folders` of the [provenance records](../../../notices/lodwright-rs/README.md). How much further is a choice of this engine |
| The picture of far trees, by the name of the worldspace | `[documented]`, row `xedit-tree-lod-files` |

## Rain and roofs

`WeatherStorm` of [nvengine-sky](../nvengine-sky#rain-snow-and-lightning) says how much falls. This kind adds what of it the place knows.

- **How wet the ground is** follows from how long it rains. It takes 20 seconds until it is as wet as the shower is dense, and 180 seconds until a wet ground is dry. Rain that is there from one frame to the next is that of another place or of a saved game, so who comes there finds the ground wet at once. So does who waited.
- **The roofs** are asked of the simulation, which knows the solid shape of everything around: `RunningGame::roofs_around` gives a handle, and a thread beside the game looks down at each of 256 by 256 points. It looks again when the camera went 16 metres, or when other cells are there. Until it is ready the last ones hold. Nothing is looked at as long as it is dry.

A program that lets it rain by itself, without a weather, writes `falls` of the place and keeps it.

## Light from the place

`src/glow/` gives a thing the light that its place says it has: a window by day, a beam of the sun, the glow around a lamp. A placed thing can name a lamp or a region, and then what asks for a light from outside in its model shows that one: [claim C23](../../../specs/light/rooms-and-lamps.md).

**A lamp** gives its colour and its strength, also when it is switched off. Whether that is so in the game is not known. It can be brighter than white, as a third of those are that a beam names. What is seen of that is for whoever draws.

**A region** gives the light of the sun in its weather at this hour, also in a room: claim C38 there. So a beam through a window is orange in the evening, and at night it has the light of the moon. Of several weathers the likeliest one of the region counts. That is a choice of this engine, and nearly all regions that are named have a single one.

A thing that names nothing is not in the list. Whoever draws knows what its model asks for.

## The light

`src/light/` shows the light of a room, the fog of a room or of the weather outside, and the lamps around the camera, from the rows of [nvsim-light](../../../crates/nvsim-light). What the numbers of a record mean is in [rooms-and-lamps.md](../../../specs/light/rooms-and-lamps.md), and most of it is a `[hypothesis]`.

**The room.** It is the one in which the camera is, in the same frame in which the camera comes through a door. A room that states no light and one that behaves like the outside write nothing, so there the light of the sky counts. The two numbers for the directed light say where it goes, so 270 is a light from straight above.

**The sky of the original** and its light are `WeatherDome` of [nvengine-sky](../nvengine-sky#the-sky-of-the-original). They go into `dome` and `light` of the place, and a room takes both away.

**The fog outside** is that of the weather, which [nvengine-sky](../nvengine-sky#the-fog-of-the-weather) works out as `WeatherFog`. A weather without fog leaves alone what a program has put there.

**The lamps.** The number that a placed lamp has for its radius is added to the radius of its lamp, and the fade multiplies the number of the colour, not the light: a fade of 2 shows a wall with twice the number. Every lamp of a room is in the scene when it is on, and outside every lamp of the cells that are shown and of one more all around. None is ever left out because there are too many. Only the lamps that are other ones now are written again. One that is switched off is out in the frame that shows its tick.

**A lamp with a model** shines from the node that the model has for it, such as over the rim of a burning barrel, and that is a `[hypothesis]`: claim C36 of [rooms-and-lamps.md](../../../specs/light/rooms-and-lamps.md). [`model.rs`](src/light/model.rs) reads the place of that node, once for each model. Until the file is there the lamp shines from its foot. When an animation turns that node, the light does not go along yet.

**Flicker and pulse** are functions of the time of the game and of the id of the lamp. So a lamp looks the same on every machine and after a load, and it rests while the game does. They are in [`flicker.rs`](src/light/flicker.rs), which the request `lamp-flicker` will change and nothing else.

**Where the light of a lamp ends.** With `graphics.lamp-shadows`, which whoever draws it declares, [`walls.rs`](src/light/walls.rs) gives each lamp a map of what is around it: how far something is in 62 by 62 directions. Where a thing ends it looks 13 times within each of them and goes on along that edge, so a board that is thinner than one direction is in all of them that it goes through. `WallsState::map` in `nvengine-render` says where. The simulation knows the solid shape of everything, and `RunningGame::walls_around` gives a handle to it, or the models that nobody has read yet. A thread beside the game reads those, so that no frame opens a file, and looks, once for each lamp and again only when something there was moved, four lamps at a time and the nearest to the camera first. No frame waits for it: a lamp shines through everything until its map is there, and then its shadows come in within half a second. Without the setting nobody looks, and nothing of this costs anything.

| Such a lamp goes on shining through everything | Why |
| --- | --- |
| One with something nearer than 30 centimetres on more than half of its sides | Many a lamp in a room is not one that is seen, but light that somebody put there, and some of them are in a wall or below a floor |
| One that moves, until it rests | Its map would be another one in every frame |
| One of whose light on the floor less than a tenth gets there without a wall between, and one with no floor in its reach | `[hypothesis]`: it was put there for the other side of the wall, because nothing beside it is lit. The floor is where people walk, at the middle of a body. In 930 rooms of the games 51 lost more than a tenth of their light without this rule, and with it 17 do `[observed]`, by a count from the files, in which light ended right at the first shape |
| One from which looking takes longer than a second | A mod can have any model. The run log names the lamp |
| A spot with the mark for a shadow | The backend draws that one, with people in it |

A thing of less than two metres that comes nearer than 30 centimetres holds the lamp, and does not count. [nvsim-game](../../../crates/nvsim-game) says which things stop light. Light also goes a little way into a large thing: half a metre into a wall and one and a half into a ceiling, but never out on the other side. The solid shape of a wall often goes straight over its windows, which lie deeper, and that of a ceiling runs flat below its beams. They would be black otherwise `[observed]`, in pictures of three halls. All these numbers are choices of this engine.

| Setting | Says | Default |
| --- | --- | --- |
| `graphics.light-distance` | How many metres away lamps still give light. A lamp gets darker on the last fifth of the way and never goes out at once. With 0 every lamp gives light | 0 |

What is a choice of this engine: that a colour of a record is stored like one of a texture, the speed and the depth of flicker and pulse, that a falloff exponent of 0 or less counts as 1, that a spot without an angle has one of 90 degrees, and that a fog whose far end is not behind its near one is none.

## The look of the screen

`src/screen/` shows the image space of the room or the worldspace in which the camera is, with what the weather changes of it. [nvsim-light](../../../crates/nvsim-light) says what the records mean, and [image-spaces.md](../../../specs/weather/image-spaces.md) has the claims, of which most are a `[hypothesis]`.

- **By the time of the day.** `WeatherNow` of [nvengine-sky](../nvengine-sky) says which weathers are on and at which times of the day, each with its share. Every one of them names a modifier, and the look is the mean of what they make of it. So nothing jumps between two times or two weathers. Where a weather names none for noon or midnight, that of the day or the night counts.
- **A place without an image space** has no look, and then the picture stays as it is.
- **Not here yet**: a modifier that a script or an effect switches on. Its record is read, and nothing of the simulation says which ones are on.

## Grass and trees

`src/plants/` lets grow the grass of the cells around the camera, and puts the trees of the shown cells into the scene.

**Grass.** Where it grows is a function of [nvsim-scenery](../../../crates/nvsim-scenery). It is called on other threads, for the cells that come within the distance of the setting and 12 metres more, and six at one time. A cell that is 40 metres past the distance loses its grass, so a way back over a border grows nothing again. Whoever draws grass declares the settings `graphics.grass-distance` and `graphics.grass-density`. Without one nothing grows.

**Trees.** A placed tree of a tree record has the size of its record, and one of two pictures:

1. The picture of its kind, which `TreeForm::picture` of [nvsim-scenery](../../../crates/nvsim-scenery) names. Every tree of both games has one.
2. Without one, the part of the picture of the far trees that shows its kind. It is found by the id of the record and by the place, because the file of the far trees has both.

The picture of a whole tree is darker than its leaves, because the tree program drew it with a light and shadows of its own: 1.5 to 4.9 times for the twelve kinds of both games `[observed]` (the pictures in the archives, read on 2026-12-27). The scene lights it again. So `bright.rs` compares both pictures on another thread, and the tree gets 0.8 of the brightness of its leaves, up to four times that of its picture.

A tree with neither is left out and named once in the run log, and in `Plants::trees_without_picture`. A room can have trees too.

## The wind

`src/wind/` tells the scene how the wind of the weather blows. Its strength is the speed in the record of the weather, from nothing to the most that a record can state. While one weather goes and another one comes, it is between both. The direction is that of [nvsim-weather](../../../crates/nvsim-weather), which has a new one from one tick to the next, so here the wind takes some seconds to turn. In a room there is none.

What is a choice of this engine: that the wind turns within some seconds, and that it is that of the player with the lowest id when several are in one worldspace.

## The water

`src/water/` shows the water of the cells around the camera and that far away. Where water is says `water_of_cell` of [nvsim-world](../../../crates/nvsim-world), and how a kind of it looks `WaterForm` of [nvsim-scenery](../../../crates/nvsim-scenery). What the fields mean is in [water.md](../../../specs/records/water.md), and most of it is a `[hypothesis]`. Here the numbers become metres and the axes of the scene, and nothing else is decided.

**Cells beside each other with the same water have one sheet**, in as few rectangles as they fit in, because each sheet is drawn by itself: Bevy puts none of the things together that bend what is behind them. The view over the lake of New Vegas had 40 such draws with a sheet for each cell, a third of all that was drawn, and has 29 now. Sheets of one kind and one picture of waves share the look, so a lake has no seam. A cell whose land lies above its water all over has no sheet: nearly every cell of the two games has the mark for water, and hills are full of it. A cell without a land record keeps its water.

**When something is done.** The cells of the shown square are asked when the camera comes into another cell, and only those that are new in the square. In all other frames nothing is, whatever the size of the world. Cells stay two farther than they are shown, as the ground does.

**A room** has its water as a square that goes 8 cells to each side of the cell of the camera, because no record says how large a room is.

**The far water** is that of all other cells of the worldspace whose water is over their land. When a game starts, all of them are looked at once and put together in the same way: 767 cells of New Vegas are 87 rectangles, and 3,217 of Fallout 3 are 385 [observed] (`specs/observations/water-of-the-files.md`). The square of the near cells is cut out of them, so no water is there twice. A cell that says nothing has the far height and the far kind of its worldspace. A cell without land is left out, and so are a worldspace and a cell that say that they have none.
