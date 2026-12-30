# The demo town

Status: accepted by the owner's request of 26 December 2026, Task #699 of the epic #698. A number marked "aim" is not measured
yet. A size has its source and says how sure it is. Every name of a type or a crate is a proposal until its package brings it,
but for those marked `today`.

The owner asked for houses, light poles, street lights, streets, people and clothes that look much more real, as if built with
the tools of the two games, so that the demo is much more real. Today's made-up village (`nvengine-testkit` `today`) is boxes
in plain colours, made for tests, and it stays. This page says what the town is, of which kits it is built, how it becomes
files, what it may cost, how a picture of it is judged, and who builds what.

## The rules

1. **In the style of the two games, and nothing from them.** No model, picture, map, name, brand, sign or place of a game is
   rebuilt, and nobody looks at one to build a kit. The look is the American suburb and the desert road stop of the 1950s,
   aged by weather and two centuries. Every size comes from a public source or is a choice of ours, and says which.
2. **It goes the way of the original files.** The town is a plugin and an archive in the formats of the games, read by the
   readers that read a game. A kit that needs something the engine cannot draw does not go around it: it files a ticket, and
   the same work serves the original files.
3. **Made by code.** Only the shape of the human body comes from outside, under CC0, by a fixed address and digest, and it is
   never committed. Nothing that the town writes is committed either.
4. **A kit is a folder.** Nobody keeps a list of kits, so builders never meet in one file. The test worlds stay as they are.

## Where it lives

A crate of its own in the root workspace: **`crates/nvdev-town`**, role `support`. Why there:

- The family `nvdev-` may use every other family but the engine (`xtask/src/deps.rs` `today`), so it can use the writers of
  `nvdata-nif`, `nvdata-dds`, `nvdata-face` and `nvdata-testkit`, the layouts of `nvdata-records` and the materials of
  `nvdev-materials` (#700). No testkit of one family could. It is never shipped ([where-things-go.md](../where-things-go.md)).
- Not in `nvdev-synth`: that makes installs of any size for the tests of the tools and holds a hash of its bytes. The town is
  one fixed place, large, and changes with every look at a picture.
- Not in the engine: `nvengine-testkit` is linked into every test of the engine. The town is opened as a folder.
- `build.rs` finds every folder below `src/kits/` with `nvbase-discover` `today`, as `nvengine-wgpu-screen` finds its effects.
  The interface is in `src/kit.rs`, the map in `src/map/`, the way to the files in `src/write/`.

`cargo run -p nvdev-town -- write <folder>` writes the game folder (default `.synth/town/`, which git ignores). The engine
opens it through `Play::of_plan` `today` with the example `town_walk` (package T8), which links nothing of this crate.

## The town

Tamarisk Junction: a county road through the desert, a road stop where a street leaves it, and two blocks of houses along that
street, which ends in a hole full of water. The south is kept best and the north is ruined, so one walk shows every state.
Metres, X to the east, Z to the south (the axes of `nvengine-world` `today`), the junction at 0, 0.

```
 Z -245   . . . . . ( the sinkhole, water ) . . . . .        north: ruined
 Z -217   [ 9][10*]        |  A  |        [13][14*]          * can be entered
          [11][12 ]        |  l  |        [15][16 ]
 Z -144   -----------------+  d  +-----------------
 Z -134   ====== Second Street (X -90 to +90) ======     o   o = pole, every 38 m on the east side of Alder
 Z -125   -----------------+  e  +-----------------
          [ 1][ 2 ]        |  r  |        [ 5*][ 6 ]
          [ 3][ 4 ]        |     |        [ 7 ][ 8 ]
 Z  -52   -----------------+  S  +-----------------
 Z  -48   [ the station  ] |  t  | [ the diner* ]  [tower]
 Z   -8   ----------------- +   + ------------------
 Z    0   ========== County Road 7 (X -220 to +220) ==========   poles every 76 m on its north side
          X -60 ...  -12    0    +12 ... +50      +75
```

| Lots | Hold | State |
| --- | --- | --- |
| 1 to 8 | Seven houses (plans A, B, C); lot 5 is the finished house of T1 and can be entered; lot 3 is a playground | kept to worn |
| 9 to 16 | Five houses, two of them (10, 14) open; lot 12 only a foundation and a chimney; 15 burnt; 16 empty with a wreck | broken to ruined |
| Road stop | Filling station west of the street, diner east of it, the water tower behind the diner, two billboards on the road | worn |

A lot is 60 by 100 feet (15 by 25 modules). **Names**, all our own: Tamarisk Junction, Alder Street, Second Street, County
Road 7, Dot's Diner, Pallas Gasoline, Sunup (a soda), Orrin & Sons Hardware. A sign has no other text but traffic words.

## The city

The owner asked on 27 December 2026 for "a proper city, with a lot of the retro-futurist post-apocalyptic custom renders" (#731).
It stands behind the sinkhole: Alder Street breaks off at the hole, and on its other side is what the street once led to, three
blocks in a row along Meridian Avenue, as people of about 1950 dreamt of the time to come. Seen from the town the tower stands in the
middle of the street, over the hole. In the kit `city` everything is counted in modules (M, 4 feet) from the middle of the
avenue, which is at Z -268 M (-326.8 metres), X to the east and Z to the south.

```
 Z -46  [ back row: flats 7 ]     [ offices 6 ]     [ flats 8* ]        * = storeys
 Z -24  ---- service lane ------------------------------------------
        [brick 5  ]a[ HOTEL 8 ]|  W |[ the TOWER   ]|  E |[ BANK 3 ][ parking ]
 Z  -8  [fell     ]a[Perihelion]| e  |[ 5, 11, 15   ]| a |[        ][ house 5 ]
 Z   0  ===================== Meridian Avenue =====================   X -79 to +79
 Z   8  [shops ][ CINEMA    ]| s  |[  the square  ]| s  |[GROCERY 4][brick 6  ]
 Z  30  [  4   ][ Vesper    ]| t  |[ dry fountain ]| t  |[ round   ][floors   ]
        --------+-------------     ( the edge of the street, broken )     hang
 Z  46                          ( the sinkhole )            then Alder Street, the town
        X -67  -49      -31    -15        0       +15     +31      +49      +67
```

- **Streets**: 9 M between the kerbs as in the town, and a walk of 3.5 M on each side, so 16 M from wall to wall. Nothing grows there:
  the walk goes to the walls.
- **Blocks**: 36 M wide in the west and the east, 30 M in the middle. `a` is an alley of 4 M with fire escapes. North of the avenue a
  block is 24 M deep, south of it 22 M.
- **Storeys**: a ground floor of 4 M (16 feet), upper floors of 3 M (12 feet), and of 9 feet in the hotel and the flats.
- **State**: from the west to the east worn, kept, worn, broken; the brick house in the north-west lost its corner, and in the one in the
  south-east floors hang from their steel. The tower has lost panes and a part of its crown, and it stands.
- **Rooms**: the lobby of the hotel and the grocery.
- **Names**, all our own: Meridian Avenue, Hotel Perihelion, Vesper (the cinema), Tamarisk Trust (the bank), Brindle Grocery, Linden
  Radio, Odell Shoes. Beside them only words such as `HOTEL`, `PARKING` and `TONIGHT`.
- **From afar** each building has a far model, a flat front with dark windows. The engine shows it nowhere yet: what is loaded, about 240
  metres in each direction, is drawn as it is near, and beyond that it wants blocks of far things, which nobody makes for the town. Some
  windows and the sign of the cinema are lamps, so they are there at night.
- **What nobody sees** is not in a block: the upper sides of sills, ledges and frames that lie higher than 4.2 metres.

Pieces of the kit `city`. An upper wall is one piece from the ground floor to the roof, 6 M wide, and the same wall stands in several
buildings in another state and with another seed.

| Pieces | Size in M | What |
| --- | --- | --- |
| `brick_6x<floors>_<a, b, c>`, `flat_…`, `office_…`, `hotel_…`, `shaft_…` | 6 wide, all floors | A wall with real windows: a hole, a sill, a frame, a pane, and a dark room or a curtain behind. `shaft` is the stone of the tower and the bank, with fins |
| `<wall>_blind_…`, `rear_6_<wall>` | 6 wide | The sides to which nobody looks |
| `<wall>_torn_…`, `floors_torn_…`, `heap_city_…` | 6 to 12 | Where a corner fell: broken edges, floors that hang, bent steel, and the rubble at its foot |
| `round_office_6x3`, `round_shop_6` | 6 by 6 | The corner of concrete and glass that goes round |
| `shop_6_<kind>`, `portal_6_<kind>` | 6 by 4 high | Ground floors: windows, doors, boards, letters over the door; and a front of stone with three tall openings |
| `edge_6_<kind>`, `edge_corner_<kind>`, `roof_<size>`, `tank`, `stairhouse`, `mast_6`, `crown` | | Cornices, roofs and what is on them |
| `escape_4_brick`, `blade_…`, `marquee`, `board_…`, `letters_…`, `light_<wall>` | | What people hung on the walls, and windows that are lit |
| `deck_…`, `skybridge_…` | | The parking house, and the bridges between the houses |
| `walk_6_<a, b, c>`, `walk_corner`, `trench_1`, `lane_…`, `alley_…`, `lot_…`, `square_30x24` | | The ground between the houses. The roads are those of the kit `streets` |
| `fountain`, `statue`, `kiosk`, `standard`, `standard_light`, `wires_16`, `bus`, `bus_shelter`, `booth` | | The square and the street. The statue is ours: two blades of bronze around a globe with a ring, and one of them broke |
| `lobby…`, `sconce`, `daylight_6`, `grocery`, `shelves_3`, `counter_3`, `leaves_…` | | The two rooms and their doors |

**Blocks.** The pieces are how the city is built and not how it is drawn. Everything of one house that stands still becomes one model,
`block_hotel` for example, and so do the walks round a block of houses, one arm of a street, and what lies along it. The model has one part
for each material, so the card gets one order for each material of a house and not one for each window. A lamp that burns, a door, a tree
and what one can open or take stay things of their own. The plan of the kit (`plan.rs`) does it, and a builder of a house does not notice.

## The street of tomorrow

The owner asked for "a lot of the retro-futurist post-apocalyptic custom renders, broken bus stops, buses, cars, phone booths" (#732).
The kit `retro` is what a street of about 1950 thought the next one would have, long after it stopped. It stands in the town and in the city,
where a place tells what happened, and it makes nothing a second time that another kit has: the city has its own bus, shelter and booth.

| Pieces | What | What tells something |
| --- | --- | --- |
| `coach_9`, `coach_seat_1`, `coach_light`, `coach_cells_1` | A coach of fluted steel, 35 feet long, with a dome over its second half and fins at its tail. Its door is open and one can walk through it to the last bench | It stopped between the diner and the road. The bags are in a row beside the door and one is open; a ball, books and an open case lie inside. It has had no current for years, but someone lives on its last bench: two cells of a car with a wire give light to one lamp, a kettle stands beside them, and a chair stands outside |
| `bus_8`, `drift_9` | The bus of the city, round as a loaf, with one large lamp in its nose. Below it are its frame, axles, springs, engine, pipe and tanks. The sand is a mound that sinks into the ground below a film without an edge | It lies on its side in the sand beside the city, its roof to the town. Bags and a child's wagon lie before it |
| `stop_4`, `stop_2`, `stop_bench_2`, `stop_post`, `stop_light` | A shelter with a wing for a roof, a plate on one post with a round seat, a bench, a sign, a lamp. In a worse state a wing hangs, and in the worst its tip is on the ground | Four along the avenue, from one with light to one that fell |
| `booth_1`, `booth_1_leans`, `telephone`, `telephone_hangs`, `booth_light` | A booth with a door that folds and a crown with rings; its apparatus with the receiver on its hook or on its cord | One beside the coach leans, and the receiver hangs |
| `videophone_1`, `videophone_light` | An egg of steel with a stool, in which one saw whom one spoke to | Rings of light still move on the glass of one, and nobody is on the line |
| `car_comet_5`, `car_arrow_5`, `car_glider_5`, `car_tail_light`, `car_engine_light` | One with tall fins under a bubble of glass; one with two bubbles, wings, and a machine below its hood that nobody can explain; one that floated on two fans and lies on its belly | The machine still glows before the bay of the station, and who looked under the hood left the tools there |
| `drinks_1`, `news_1`, `parking_meter`, `street_clock`, `sweeper_1`, `police_box_1`, `rocket_ride_2`, `ring_lamp` with the lamps of four of them | What wanted a coin, kept the time, swept, gave orders and gave light | The one that swept Alder Street stands where its cells were empty; a rocket for children waits before the grocery |
| `neon_comet_4`, `neon_atom_2`, `poster_1_<rocket, atom, glass>`, `poster_stand_2`, `board_6_tomorrow` | A comet and an atom of glass tubes, of which some still burn; posters; the city as it was to be, on steel sheets | The board stands before the hole, and behind it one sees the city as it is |

- **Names**, all our own: Mesa Arrow (the coaches), Comet Room (a bar), Nova Cleaners, Hello Glass (the telephone with a face), Little Dipper (the
  rocket), The Meridian Call (the newspaper). Beside them the words `TELEPHONE`, `COLD`, `POLICE` and `TOMORROW`, and the soda Sunup.
- **Where they are**: the kit puts those of the town (`retro/place.rs`). Those of the city are in the plan of the kit `city` (`city/future.rs`), so
  what stands still is a part of the blocks of its streets and costs no draw call of its own. Without the kit `retro` they are left out.
- **What one can use** says so: benches and the saddle of the rocket are seats, and the machines and the apparatus hold things. Their sounds come later.

## The kits

Pieces snap on a grid, as a level editor builds: a house is forty to seventy placed pieces and not one model, so a builder of
a house and a mod author do the same thing. The **module is 4 feet (1.2192 m)**: three stud spaces of 16 inches and the width
of a sheet of plywood, so doors, windows and lots fall on it. A **storey is 9 feet (2.7432 m)** from floor to floor.
Pieces turn in quarter turns. The origin of a piece is its lower left corner on the grid, outside face on the line.

**States.** Every piece exists as `Kept`, `Worn`, `Broken` and `Ruined`. A state changes the wear of its materials (0.15, 0.4,
0.7, 0.95 for #700) and the shape: boards missing, glass out, a roof that sags, a wall with a hole. The sockets stay, so a
ruined wall fits where a kept one stood.

**Names.** A file is `meshes\town\<kit>\<piece>_<state>.nif`, its far model the same with `_far`, its editor id
`Town<Kit><Piece><State>`. A piece name is `<what>_<width in modules>[_<variant>]`: `wall_2_window`, `roof_4_gable_left`.

| Kit (folder) | Pieces | Ids |
| --- | --- | --- |
| `houses` (T1) | `wall_1`, `wall_2`, `wall_2_window`, `wall_2_window_boarded`, `wall_1_door`, `corner_out`, `corner_in`, `gable_6`, `gable_7`, `roof_2`, `roof_2_eave`, `roof_ridge_2`, `roof_end`, `porch_2`, `porch_post`, `porch_rail_2`, `steps_1`, `foundation_2`, `foundation_corner`, `chimney`, `floor_2x2`, `ceiling_2x2`, `inner_wall_1`, `inner_wall_1_door`, `door_leaf`, `stair_1`, `gutter_2`, `downpipe`, `awning_2`. Three plans: A 6 by 8 modules, one storey with a gable; B 7 by 10 with a porch along the front; C 6 by 8 with a second storey | 0x01_0000 |
| `streets` (T2) | `road_1`, `road_4`, `cross_4`, `cross_3`, `dead_end`, `kerb_corner`, `drive_3`, `walk_1`, `highway_4`, `shoulder_4`, `ditch_4`, `line_centre`, `line_edge`, `line_stop`, `line_cross`, `drain`, `manhole`, `hydrant`, `sign_post`, `sign_stop`, `sign_speed`, `sign_name`, `rail_3`, `culvert` | 0x02_0000 |
| `poles` (T3) | `pole_35`, `pole_40`, `crossarm`, `transformer`, `guy`, `wire_span` (made for each pair of poles), `service_drop`, `light_arm`, `light_steel`, `beacon`, `lamp_porch`, `lamp_canopy` | 0x03_0000 |
| `roadstop` (T4) | `diner_*` (wall, corner round, window band, door, roof, counter, booth, stool), `station_*` (office, bay, bay door, canopy, post, island, pump, air post), `sign_pylon`, `sign_roof`, `billboard`, `tower`, `shelter` | 0x04_0000 |
| `things` (T5) | `car_sedan`, `car_pickup`, `car_van`, `fence_picket_2`, `fence_link_2`, `mailbox`, `bin`, `line_washing`, `swing`, `shed`, furniture, `heap_*`, `drift_*`, marks, `tree_dead_*`, `bush_dry_*`, `weed_*` | 0x05_0000 |
| `city` (#731) | See [the city](#the-city) | 0x09_0000 |
| `retro` (#732) | See [the street of tomorrow](#the-street-of-tomorrow) | 0x0a_0000 |
| `people` (T6) | Two bodies in three weights, head, eight hairs, three beards, eyes; twelve people | 0x06_0000 |
| `clothes` (T7) | Sixteen garments in three states, twelve outfits | 0x07_0000 |

The map, the land, the weathers and the cells have the ids below 0x01_0000. A kit has 65,536 ids; a test refuses a clash.

### Real sizes

**Read** means that the page was opened and says it. **Extract** means that a search gave the sentence of the named page, and
the page itself refused to be opened on 26 December 2026. **Choice** means that no page was read: it is a common size, held by
this plan, and the builder of the kit opens the named document before the piece is final. No size came from a game.

| What | Size | Source | Sure |
| --- | --- | --- | --- |
| Studs, and so the module | 16 in apart; 48 in | USDA Agriculture Handbook 73, *Wood-Frame House Construction* (1955), a work of the US government | choice |
| Ceiling; floor to floor | 8 ft; 9 ft | the same | choice |
| Outer door; inner door | 3 ft by 6 ft 8 in; 2 ft 6 in by 6 ft 8 in | the same | choice |
| Window with two sashes | 2 ft 8 in by 4 ft 6 in, its head level with the doors | the same; a measured drawing of the Historic American Buildings Survey for each plan | choice |
| Boards of a wall | 5 in of each to be seen | the same; `nvdev-materials` has this number `today` | choice |
| Roof | 6 in 12 on plans A and C, 4 in 12 on B; eaves 18 in | the same | choice |
| Porch; step | 6 ft deep; 7.5 in up, 10 in forward | the same | choice |
| Foundation above the ground | 18 in | the same | choice |
| Lot; house | 60 by 100 ft; 24 by 32 ft and 28 by 40 ft | drawings of the Historic American Buildings Survey | choice |
| Lines on a road | 4 to 6 in wide; a broken line is 10 ft long with 30 ft between | [MUTCD, part 3](https://mutcd.fhwa.dot.gov/htm/2009/part3/part3b.htm), section 3A.06 | extract |
| Stop line; crossing | 12 to 24 in wide, 4 ft before the crossing; lines of 6 to 24 in, at least 6 ft apart | the same, sections 3B.16 and 3B.18 | extract |
| Stop sign; speed sign | 30 by 30 in; 24 by 30 in | [MUTCD, table 2B-1](https://mutcd.fhwa.dot.gov/pdfs/11th_Edition/Chapter2b.pdf) | extract |
| Lower edge of a sign | 7 ft in a town, 5 ft on a rural road; 1 to 2 ft from the face of the kerb | [MUTCD, part 2](https://mutcd.fhwa.dot.gov/htm/2009/part2/part2a.htm), sections 2A.18 and 2A.19 | extract |
| Sidewalk; strip between it and the kerb | 5 ft; 5 ft | [FHWA, table 9-3](https://www.fhwa.dot.gov/publications/research/safety/pedbike/05085/chapt9.cfm) | extract |
| Street: lanes, parking, kerb, crown | 2 by 11 ft and 2 by 7 ft, so 36 ft (9 modules) between kerbs; kerb 6 in; 2 % | the road design documents of the FHWA | choice |
| County road | 2 lanes of 12 ft, shoulders of 6 ft | the same | choice |
| Pole in the ground | a tenth of its length and 2 ft: 6 ft of a pole of 40 ft | [RUS bulletin 1728F-810](https://www.rd.usda.gov/media/file/download/uep-bulletin-1728f-810.pdf); 6.0 ft for 35 and 40 ft in RUS bulletin 1753F-152 | extract |
| Pole; crossarm | 35 and 40 ft, 0.30 m thick at the ground and 0.19 m at the top; 8 ft, 3.5 by 4.5 in | [RUS bulletins 1728F-700](https://www.rd.usda.gov/sites/default/files/UEP_Bulletin_1728F-700.pdf) and [1728F-804](https://www.rd.usda.gov/sites/default/files/UEP_Bulletin_1728F-804.pdf) | choice |
| Span; sag; wire over a street | 125 ft in the town, 250 ft on the road; 2 % of the span; at least 18 ft | RUS bulletin 1728F-804 | choice |
| Street light | 30 ft high, about 120 ft apart; its arm 6 ft | [FHWA](https://highways.dot.gov/sites/fhwa.dot.gov/files/2022-09/StreetLightingPedestrianSafety.pdf) for height and distance; the arm is a choice | extract |
| Canopy, pump island, diner | by the module and the doors above | [Preservation Brief 46](https://www.nps.gov/orgs/1739/upload/preservation-brief-46-gas-stations.pdf) of the National Park Service names the types and gives no size | read |
| Storeys in a city | 12 ft in a house of offices, 9 ft in a hotel, 16 ft on the ground | Prudential Building, Buffalo, [HABS NY-5487](https://www.loc.gov/pictures/collection/hh/): 13 storeys in 167 ft, so nearly 13 ft each; the rest is a choice | extract |
| The tower: a broad foot, then two steps back; piers that go through from the foot to the edge, 8 ft apart, with windows and dark panels between | 5 storeys, then 11, then 15, each 12 ft | Richfield Oil Building, Los Angeles, HABS CA-1987, twelve storeys with a mast. Its drawings could not be opened, so nothing was measured from them | choice |
| Coach; bus | 96 in wide, at most 35 ft long with two axles and 12 ft 6 in high. Ours are 35 ft and 33 ft long | The policy of 1946 on the size of vehicles, as the FHWA tells it in its [study of truck size and weight](https://www.fhwa.dot.gov/reports/tswstudy/Vol2-Chapter2.pdf), volume 2, chapter 2 | read |
| Booth; its door | 36 by 36 in and 7 ft to its crown; two leaves of equal width | The door is that of US 2,208,166; the size is a choice | choice |
| A shelter of the future | 16 ft long, a bench for two or three, the low edge of its wing at 7 ft 6 in | No page with a size was found | choice |
| Cars of tomorrow; machines of the street | 17 ft long and 6 ft 5 in wide; a parking meter 4 ft 11 in high, a street clock 15 ft | No page with a size was found | choice |

The MUTCD says of itself that it is in the public domain ([its questions](https://mutcd.fhwa.dot.gov/knowledge/faqs/faq_general.htm),
extract), and so is what the Historic American Buildings Survey made (National Park Service, extract). Federal pages refused
most direct reads that day, so half of this table is a choice: **each kit's first step is to open its documents and correct
the table in its own change.** The grid does not move with that: 4 and 9 feet stay.

## The interface

All of `src/kit.rs`. A kit gives pieces and puts them on the map; `write` makes files of them. Metres; a piece looks along -Z.

```rust
pub const MODULE: f32 = 1.2192; // 4 ft
pub const STOREY: f32 = 2.7432; // 9 ft
pub enum State { Kept, Worn, Broken, Ruined }
impl State { pub const fn wear(self) -> f32; } // 0.15, 0.4, 0.7, 0.95
/// `src/kits/<name>/mod.rs` has `pub fn kit() -> &'static dyn Kit`. `build.rs` finds it.
pub trait Kit: Sync {
    fn name(&self) -> &'static str;                    // the folder
    fn ids(&self) -> u32;                              // the first of its 65,536 ids
    fn pieces(&self, with: &With) -> Vec<Piece>;
    fn place(&self, map: &Map, town: &mut Town);       // reads the map only, never another kit
    fn budget(&self) -> Budget;                        // a test holds it
    fn bodies(&self) -> Option<&dyn Bodies> { None }   // only `people` answers
}
pub struct With<'a> { pub seed: u32, pub bodies: &'a dyn Bodies }
impl With<'static> { pub fn plain() -> Self; }         // the stand-in bodies: tubes with the same bones
pub struct Piece {
    pub name: Name, pub kind: Kind,
    pub near: Vec<Part>,
    pub far: Vec<Part>,            // empty: not seen from afar
    pub solid: Vec<Solid>, pub sockets: Vec<Socket>, pub sways: Option<Sway>,
}
pub struct Name { pub kit: &'static str, pub piece: String, pub state: State }
impl Name { pub fn file(&self) -> String; pub fn far_file(&self) -> String; pub fn editor_id(&self) -> String; }
pub enum Kind {
    Static, Door, Lamp(Lamp), Holds /* a container */, Seat, Taken /* a thing to carry */, Pushed /* physics moves it */,
    Plant(Plant), Body { female: bool }, Head { female: bool }, Hair, Eyes, Worn { covers: Covers, layer: u8 },
}
pub struct Part {
    pub surface: Surface,
    pub at: Vec<[f32; 3]>, pub normals: Vec<[f32; 3]>, pub uv: Vec<[f32; 2]>,
    pub tint: Vec<[u8; 4]>,        // dirt and shade at each vertex; empty is white
    pub triangles: Vec<[u32; 3]>,
    pub skin: Option<Skin>,
}
/// One order of `nvdev-materials`; `write` makes each different one once and names its two files.
pub struct Surface { pub kind: nvdev_materials::Kind, pub wear: f32, pub seed: u32, pub colour: Option<[u8; 3]>, pub glows: bool }
pub struct Skin { pub bones: Vec<&'static str>, pub weights: Vec<[(u8, f32); 4]> }
pub enum Solid { Box { centre: [f32; 3], half: [f32; 3], yaw: f32 }, Hull(Vec<[f32; 3]>), Mesh(Vec<[f32; 3]>, Vec<[u32; 3]>) }
pub struct Socket { pub name: &'static str, pub at: Frame }   // "door", "lamp", "wire_0", "seat"
pub struct Frame { pub at: [f32; 3], pub yaw: f32 }           // a person is 1.8 m, as the made-up one `today`
pub struct Lamp { pub colour: [u8; 3], pub radius: f32, pub flickers: bool, pub burns: bool }
pub enum Sway { Cloth { fastened: [f32; 3] }, Hangs { from: [f32; 3] }, Line { ends: [[f32; 3]; 2] } } // wind-and-plants.md
pub struct Budget { pub triangles: u32, pub drawn: u32, pub texture_mib: u32 }  // in the worst view
pub struct Map { /* made by `Map::tamarisk()`; data of T1 */ }
impl Map {
    pub fn height(&self, x: f32, z: f32) -> f32;
    pub fn streets(&self) -> &[Street];
    pub fn lots(&self) -> &[Lot];
    pub fn pole_line(&self) -> &[Frame];                         // in order, so a wire joins two neighbours
    pub fn spots(&self, of: Spot) -> Vec<Frame>;                 // Light, Sign, Wreck, Bench, Person, Billboard, Tree
    pub fn views(&self) -> &[View];
}
pub struct Street { pub name: &'static str, pub county: bool, pub line: Vec<[f32; 2]>, pub state: State }
pub struct Lot { pub number: u8, pub holds: Holds, pub corner: [f32; 2], pub size: [f32; 2], pub front: Frame, pub state: State }
pub enum Holds { House { plan: char, open: bool }, Diner, Station, Tower, Playground, Empty }
pub struct View { pub name: &'static str, pub eye: [f32; 3], pub looks_at: [f32; 3], pub hour: f32, pub weather: Weather,
    pub room: Option<&'static str>, pub shows: &'static str }
pub enum Weather { Clear, Haze, Overcast, Dust, Rain }
pub struct Town { /* what `write` reads */ }
impl Town {
    pub fn put(&mut self, piece: &Name, at: Frame, space: Space) -> Placed;      // `at.at[1]` counts from the ground
    pub fn put_free(&mut self, piece: &Name, at: [f32; 3], turn: [f32; 3], scale: f32, space: Space) -> Placed;
    pub fn room(&mut self, name: &'static str) -> Space;                         // a new inner cell
    pub fn leads(&mut self, door: Placed, to: Placed);                           // two doors lead to each other
    pub fn person(&mut self, who: Person, at: Frame, space: Space);
    pub fn record(&mut self, raw: nvdata_testkit::plugin_file::RecordSpec);     // what `write` has no word for yet
}
pub struct Person { pub name: &'static str, pub race: &'static str, pub female: bool, pub age: f32, pub weight: f32,
    pub face: Face, pub hair: &'static str, pub hair_colour: [u8; 3], pub eyes: &'static str,
    pub wears: Vec<&'static str>, pub does: Does }
pub struct Face { pub shape: Vec<f32>, pub shape_uneven: Vec<f32>, pub colour: Vec<f32> }  // as long as `npc_.json` says
pub enum Does { Stands, Sits, Leans, Walks { to: [f32; 2] }, Works }
pub trait Bodies: Sync { fn body(&self, female: bool, weight: f32) -> Body; }
pub struct Body { pub surface: Part, pub bones: Vec<Bone> }
impl Body { pub fn covered(&self, by: Covers) -> Vec<u32>; pub fn weights_at(&self, point: [f32; 3]) -> [(u8, f32); 4]; }
```

`Covers` is the set of slots of the layout `armo.json` `today`. `Plant`, `Bone`, `Spot`, `Space` and `Placed` are small and
T1 writes them. A kit that needs a word that is not here adds nothing to `kit.rs`: it uses `Town::record` in its own folder
and says so in its report, and T1 takes the word in afterwards.

## The way to the files

| What | Becomes | Read by, `today` unless a package is named |
| --- | --- | --- |
| The land of the map, the textures of its ground | A worldspace, its cells, land, texture sets | `nvdata-land`, drawn (#422) |
| A `Static` piece, placed | A static and a reference with place, turn and size | drawn |
| `Solid` | The solid shapes in the file of the model, as the made-up village has them | `nvdata-nif`, `nvsim-physics` |
| `far` | A far model beside the near one, and the mark "seen from afar" on its reference | package V5 of original-places.md |
| `Door`, `leads`, `room` | Doors, inner cells, and where each door leads | #525 |
| `Lamp` | A lamp record with colour, radius and flicker, and its model; a glowing part | #676, #605 |
| `Holds`, `Seat`, `Taken`, `Pushed` | Container, furniture, a thing of its kind, a movable static | drawn; used as in the made-up village |
| `Plant` | Tree and grass records | #677 |
| `Sway` | The mark that says what the wind moves | #690 of wind-and-plants.md |
| Weathers of the views | Five weathers and a climate | packages V2 and V3 |
| The sinkhole | Water in its cell | #657 |
| `Person` | A person with race, sex, face, hair, hair colour, eyes and what it has; a placed person | **T9** |
| `Body`, `Head`, `Hair`, `Eyes` | Race with its models for each sex, head parts, hair and eye records; the three files of a face | **T9**; `nvdata-face` reads the files |
| `Worn` | Clothes with slots and a model for each sex, skinned to the bones | **T9** |
| `View` | `views.json` beside the plugin: our own file, which no game has | T8 |

One plugin (`Town.esm`), one archive, one seed; the same seed gives the same bytes. The engine counts 70 units to a metre
`today`, and `write` is the one place that turns metres into units.

### People as records

**What is there.** Every record of a person decodes: `nvdata-records` has layouts for the person, the race, hair, eyes, head
parts, clothes and their add-ons. `nvdata-face` reads and writes the three files of a face. `nvdata-nif` reads and writes
skeletons, skins and animations (`Figure`, `Motion`). The engine draws a skinned, animated person of several models
(`nvengine-assets`, `nvengine-actors`, `nvengine-render-wgpu/src/figures.rs`).

**What is missing** is the middle, and it is missing for the original games as well: `Play::of_plan` gives nobody files, so
every person of a game is a plain figure today. Package **T9** brings it:

1. Forms for race, hair, eyes, head parts, clothes and add-ons, and the look of a person. `Person` of `nvsim-actors` has
   stats, behaviour and template only.
2. The rule of who wears what: one garment for a slot, and which parts of the body it hides.
3. The resolver from a person to `FilesOfPeople` (`nvengine-actors/src/pose/files.rs`), through sex, race and template.
4. The shapes of a face moved on the head, its colours on the skin, the colour of the hair.

How skin, hair and eyes take the light is #613. Until T9 lands, `town_walk` gives the people of the town their files by name
from `views.json`, as `first_walk` does for its village, so T6 and T7 see their work at once.

**The body.** `LICENSE.md` of [MakeHuman](https://github.com/makehumancommunity/makehuman/blob/master/LICENSE.md) (read 26
December 2026) gives its assets under CC0 1.0 and names them: the base mesh and proxies, targets and modifiers, textures,
clothes, poses and expressions. Its code is AGPL. It makes no claim on what is exported. Assets of others from its
repositories have licences of their own.

- **Taken**: the base mesh and the targets, at the tag `v1.3.0`, commit `1f508f6083b2f823dab15de924b3bde72e08d77c`. A target
  shifts vertices, as a shape of a face file does in `nvdata-face`, so the first becomes the second.
- **Not taken**: skeletons, weights, hair and skins, which the licence file does not name; clothes, which we make; assets of
  others; and no line of code, which is not opened.
- **Not confirmed**: where exactly the base mesh lies in the repository, and whether the targets are plain files there or
  fetched by its own script. T6 looks first, and stops with `needs-owner` if the files lie behind another licence.
- **How**: an address and a SHA-256 for each file in `crates/nvdev-town/src/kits/people/source.toml`, fetched through
  `nvbase-fetch` into `.synth/sources/` only when somebody asks (`-- fetch`), checked against the digest, never committed.
  Without them the kit gives the stand-in bodies and says so, and every test passes offline.
- **Record**: a row in `ports/sources.toml` (tier A, assets only), `notices/makehuman/` with the text of CC0 and the list of
  the files, and a ledger entry of kind `direct` with the commit, `license = "CC0-1.0"` and the files as `upstream_path`.

**Clothes** lie on the body in layers: 1 on the skin, 2 shirt and trousers, 3 coat, apron and belt, 4 hat, scarf, goggles. A
garment is panels on the surface of the body, lifted by its layer, takes its weights from the body below and so moves with
the bones, and names the parts of the body that it hides, so no skin comes through.

## Materials

**From #700, all of them.** A `Surface` is one order: `Order::new(kind).wear(w).seed(s).colour(c).size(n).make()` `today` on
its branch gives colour and bumps with the shine, as the two files that the readers take, and `kind.facts()` says how many
metres a tile covers. 36 kinds exist as rough stand-ins already, so no kit waits. A kit asks for wear and never paints wear
into a model: so colour, bumps and shine age together.

**Photographs under CC0: not for the first town.** A photograph has one age and its own light in it, and the town needs every
material in four states that fit each other. They would help most where code is weakest (bark, the weave of cloth close up,
the pores of skin), so the door stays open: a `photos.toml` in a kit with address, SHA-256, licence and credit, fetched like
the body into `.synth/sources/`, off unless asked for, never committed (`cargo xtask guard` refuses a picture outside its
list in any case), with a notice under `notices/`. ambientCG and Poly Haven both give everything under CC0 (their licence
pages, read 26 December 2026); neither promises that an address stays, so the digest decides. The town without them is the
town of the pictures: what the README shows is made without any fetched picture, so everybody gets the same.

## Views

`views.json` holds them; `town_walk` (T8) goes through them with Page Down and Page Up, sets the hour and the weather of
each, and flies along all of them in 90 seconds as the tour. They are the pictures of the demo, and the pictures by which
the kits are judged.

| # | Name | Where and at what | Hour, weather | Shows |
| --- | --- | --- | --- | --- |
| 1 | `junction` | From the road towards the station and the diner, eye height | 12:00, clear | Road stop, county road, lines, signs |
| 2 | `alder-north` | In the middle of Alder Street, looking north | 17:30, clear | Long shadows, poles and wires into the distance, kerbs |
| 3 | `house-front` | Three metres from the porch of lot 5 | 8:00, haze | Peeling paint, boards, glass: the materials from near |
| 4 | `house-inside` | The front room of lot 5 | 14:00, clear | Light through boarded windows in dust, furniture |
| 5 | `diner-dusk` | Across the street from the diner | 19:30, clear | Tubes that glow, street lights that come on |
| 6 | `station-night` | Under the canopy | 23:00, clear with a moon | A lamp that flickers, a wreck at the pump, shadows of lamps |
| 7 | `ruins-dust` | Second Street, looking at lots 12 to 15 | 15:00, dust | Wind in wires, signs, cloth and dry grass |
| 8 | `sinkhole-dawn` | At the edge of the water | 6:00, clear | Houses and poles mirrored in water |
| 9 | `people` | At the counter of the diner, two metres from three people | 12:30, overcast | Faces, hair, clothes, hands |
| 10 | `tower` | From the water tower over everything | 18:30, clear | Far models, the line of poles to the horizon: the worst case for the cost |
| 11 | `rain-night` | The crossing of Alder and Second | 21:00, rain | Wet asphalt, lit windows, a street light that flickers |
| 12 | `back-yard` | Behind lot 7 | 10:00, clear | Fence, washing in the wind, a wreck under a dead tree |
| 13 | `dunes-evening` | On a crest of the dunes in the south-east, looking north | 16:00, clear | Sharp crests in a low sun, ripples, mountains at the horizon |
| 14 | `wash-noon` | In the wash south of the county road | 12:00, clear | A dry bed with banks, gravel and bushes along it |
| 15 | `grove-night` | West of the city, looking at the cliffs | 21:00, clear | Joshua trees before the stars, and whether one sees the way |
| 16 | `avenue` | In the middle of Meridian Avenue at its west end, looking east | 15:00, clear | The whole city: the worst case for the cost of a street |
| 17 | `square` | Beside the fountain, up at the tower | 14:00, clear | Stone, bronze and light brick, broken windows in groups |
| 18 | `cinema-night` | On the crossing in the west, looking at the cinema and the hotel | 22:30, clear | A sign that flickers, lit windows, street lamps |
| 19 | `hotel-lobby` | In the lobby of the hotel, at its door | 14:00, clear | Columns, a chandelier, two lifts, what guests left |

## What it may cost

All aims, for the worst view (10). The time is that of the machine on which it is measured, a Radeon RX 7900 XTX with a Ryzen 7
5800X3D, at 1920 by 1080 with the preset Ultra: 500 frames a second. So half of them take at most 2.0 ms and 99 of a hundred at
most 3.0 ms. The small machine of [original-places.md](original-places.md#limits) keeps its 16.6 ms. What is counted holds at 2560
by 1440 for the middle machine there, a card with 8 GB; T8 measures at both sizes and corrects this table. Far is beyond 60 m; small
things are not drawn beyond 40 m.

| Kit | One piece, near | Far model | Triangles in view 10 | Drawn objects | Textures |
| --- | --- | --- | --- | --- | --- |
| `houses` | 150 to 600; a house 18,000 | 300 a house, one model | 110,000 | 450 | 12 kinds, 130 MiB |
| `streets` | 400 a piece of four modules | 2 | 60,000 | 250 | 8 kinds, 85 MiB |
| `poles` | pole with arm 1,400; a span 400 | pole 8 | 60,000 | 150 | 4 kinds, 45 MiB |
| `roadstop` | diner 30,000; station 25,000; sign 5,000 | 400 each | 70,000 | 200 | 8 kinds, 85 MiB |
| `things` | car 12,000; a small thing 100 to 800 | car 150; small things none | 250,000 | 600 | 10 kinds, 105 MiB |
| `people` and `clothes` | body and head 14,000; hair 3,000; clothes 8,000 | 1,500 from 25 m | 200,000 for eight people | 60 | 40 sheets of 1024, 110 MiB |
| `city` (#731) with what `retro` gives it | an upper wall of five storeys 1,500 to 2,500; a building 15,000 to 30,000 (aims) | a wall 40, a building 600 | 12,000 from afar; in the city itself 1,000,000, and the town is not in that view ([measured](#what-the-town-costs)) | 60 from afar; 400 in the city | 56 surfaces with those of the other kits, 153 MiB |
| `retro` (#732) in the town | coach 38,000; bus 32,000; a car 6,000 to 12,000; a booth 3,000; what stands at a kerb 500 to 4,000 | coach and bus 230, a car 144, the rest at most 324; what is small none | 5,000; at most 60,000, before the diner | 64 | 14 surfaces, 40 MiB, all of them shared |
| Land and plants | as #422 and #677 | | 150,000 | 100 | 6 kinds, 65 MiB |
| **Sum** | | | **900,000** | **1,810** | **625 MiB** |

A kind of material is two pictures of 2048 by 2048, 512 points to a metre where a tile covers 4 m: 5.3 MiB for the colours
and 5.3 MiB for the bumps with the shine, with all their sizes. Limits: 1,000,000 triangles, 2,000 drawn objects, 700 MiB.
`Kit::budget` holds a kit's row. No test adds them up yet. Lamps that throw a shadow: at most four in one view.

### What the town costs

Measured on 27 December 2026 with a Radeon RX 7900 XTX at 1920 by 1080 with ultra, the town with every kit but the people and pictures of
512 pixels. The last column is the same town without the desert.

| View | Frames in a second | Half within | 99 of 100 within | Of it the card | Draw calls | Drawn objects | Triangles | Without the desert |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| `alder-north` | 255 | 3.94 ms | 4.24 ms | 3.66 ms | 351 | 8,236 | 2,957,552 | 286 |
| `sinkhole-dawn` | 258 | 3.87 ms | 4.28 ms | 3.59 ms | 405 | 9,744 | 3,311,275 | 304 |
| `back-yard` | 256 | 3.90 ms | 4.16 ms | 3.62 ms | 375 | 7,723 | 3,347,126 | 281 |
| `junction` | 312 | 3.18 ms | 3.78 ms | 2.59 ms | 224 | 5,781 | 2,215,033 | 334 |
| `avenue` | 323 | 3.09 ms | 3.64 ms | 2.12 ms | 78 | 1,039 | 1,823,833 | 346 |

- **Thirteen of the nineteen views have more triangles than the limit, and ten more drawn objects.** The table above counts far models beyond
  60 metres. They exist, and the engine does not use them for what is loaded. It draws every piece near, also behind the houses.
- **In the city the desert is a third of it**: 680,000 of the triangles of the avenue. A creosote bush has up to 5,700, and 34 large ones
  have 170,000.
- **With far models beyond 60 metres** the avenue would have 680,000 triangles of the city, and the worst place, the edge of the hole,
  900,000. The row of the city in the table counts that way. The first aim, 350,000, was a guess and is not met.
- **Most triangles of the city are small things near the ground**: the roads have 190,000, nine cars and a bus with what stands around them
  180,000, the litter 99,000, and all houses together about 490,000.
- **The files** have 517 MiB at 512 pixels.

#### With the street of tomorrow

Measured on 28 December 2026 on the same machine in the same way, without `retro` and with it. Each number is the mean of two runs of three
seconds a view, one in each order; in one of the two with `retro` other programs were at work during `junction`.

| View | Frames in a second | Half within, ms | 99 of 100 within, ms | The card, ms | Draw calls | Drawn objects | Triangles |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `junction` | 310 to 305 | 3.16 to 3.22 | 4.71 to 5.03 | 2.55 to 2.65 | 224 to 230 | 5,781 to 5,865 | 2,215,033 to 2,289,769 |
| `alder-north` | 255 to 246 | 3.92 to 4.05 | 4.21 to 5.06 | 3.69 to 3.76 | 351 to 353 | 8,236 to 8,263 | 2,957,552 to 2,994,289 |
| `diner-dusk` | 360 to 351 | 2.71 to 2.77 | 3.67 to 4.01 | 2.42 to 2.49 | 283 to 287 | 6,185 to 6,244 | 2,280,047 to 2,334,483 |
| `sinkhole-dawn` | 261 to 252 | 3.83 to 3.96 | 4.22 to 4.33 | 3.60 to 3.69 | 405 to 411 | 9,744 to 9,827 | 3,311,275 to 3,386,339 |
| `back-yard` | 259 to 250 | 3.87 to 4.00 | 4.16 to 4.43 | 3.63 to 3.74 | 375 to 383 | 7,723 to 7,815 | 3,347,126 to 3,506,572 |
| `avenue` | 313 to 310 | 3.15 to 3.17 | 4.42 to 4.45 | 2.12 to 2.21 | 78 to 80 | 1,039 to 1,112 | 1,823,833 to 1,956,999 |
| `square` | 320 to 324 | 3.12 to 3.06 | 3.65 to 3.55 | 1.71 to 1.75 | 66 to 66 | 530 to 558 | 1,251,194 to 1,352,310 |
| `cinema-night` | 430 to 435 | 2.30 to 2.29 | 2.91 to 2.70 | 1.27 to 1.29 | 41 to 43 | 502 to 541 | 1,001,794 to 1,061,945 |

- **It costs at most 0.14 ms of a frame**, 3.5 in a hundred, at the three views that were slowest before. In the city it is not more than what
  two runs differ by. No frame of them took longer than 8 ms.
- **The city itself has 999,660 triangles** at its worst place, the edge of the hole, where it had about 904,000. That is its whole row, and
  what comes next has to take the place of something.
- **All that is in that view** counts 1,298,000 triangles with far models beyond 60 metres, and counted 1,194,000 before: the desert has 265,000
  of them and the small things 26,000. So the view was over the limit without this kit too. Far models in the engine (#769) and a lighter
  desert (#777) are the way below it.
- **Still thirteen of the nineteen views** have more triangles than the limit, and ten more drawn objects.
- **The files** have 579 MiB at 512 pixels.

## How a picture is judged

A made-up scene looks false for a few reasons, and each has an answer and a number.

| It looks false when | Against it | The number |
| --- | --- | --- |
| A surface has one flat colour | Every surface is a material of #700 with wear; `tint` darkens corners and the foot of a wall | No part without a `Surface`; #700 measures its own flatness |
| Edges are sharp and new | Outer edges are bevelled by 5 to 15 mm and worn in the bumps; broken states break the outline | No outer edge of a near model under 100° without a bevel |
| A tile repeats | Three variants a piece; the seed of a `Surface` changes by place; marks and dirt lie over the joins | The same variant beside itself: under 1 in 10 |
| Things float or sink | `put` counts from the ground; everything has a foot, a shadow and dirt where it stands | Every piece touches the ground or a piece, to 1 cm |
| The ground is clean | Sand in gutters, drifts at walls, weeds in cracks, paper, leaves, stains | 150 small things in a view |
| There are no small things | Gutters, downpipes, meters, wires to each house, house numbers, nails, hinges | 20 kinds of small part on a house |
| All lines are straight | Poles lean 0 to 4°, fences sag, roofs dip, kerbs break, wires hang | No straight edge over 20 m; no two poles at one angle |
| Everything is one age | States go from south to north, and vary in a lot: a new board in an old wall | Three states in every view |
| People are stiff | They lean, sit and work; weight on one leg; heads turn; no two alike | No two people in one pose or one outfit |
| Light is even | Each view has its hour; lamps differ in colour and a third are dead | Each view has a part in shade and a part in light |

**Rounds.** The builder of a kit looks at its own pictures and corrects, at least three rounds, before it hands over: `town_walk
--around <piece>` for a piece, `--view <name>` for its views. Each round goes through the table and writes one line for each
row that was false, with what was changed; the three lists are in the text of the pull request. Pictures stay out of the
repository, but for those that the owner picks for `docs/pictures/`. Until T8 has its first part, a kit is judged by its
tests alone, so T8 starts with T1.

## The work

Nine packages, each one builder and one folder. T1 hands its first part, the interface above, over alone and first; T2 to T7
start from that commit and need nothing else of each other. T8 and T9 are in the engine and start at once.

| Package | Brings | Where | Needs | Ticket text |
| --- | --- | --- | --- | --- |
| T1 | The crate, the interface, the map, the folder, the houses, one finished house | `crates/nvdev-town/` | none | `i-town-core.md` |
| T2 | Streets, kerbs, lines, signs | `src/kits/streets/` | T1 part 1 | `i-town-streets.md` |
| T3 | Poles, wires, street lights, lamps | `src/kits/poles/` | T1 part 1 | `i-town-poles.md` |
| T4 | Diner, filling station, signs, water tower | `src/kits/roadstop/` | T1 part 1 | `i-town-roadstop.md` |
| T5 | Cars, yards, furniture, rubble, plants | `src/kits/things/` | T1 part 1 | `i-town-things.md` |
| T6 | Bodies, heads, hair, skin, twelve people as records | `src/kits/people/`, `notices/makehuman/`, `ports/` | T1 part 1 | `i-town-people.md` |
| T7 | Clothes in layers, twelve outfits | `src/kits/clothes/` | T1 part 1 | `i-town-clothes.md` |
| T8 | `town_walk`: views, tour, pictures, numbers | `engine/crates/nvengine-app/examples/town_walk/` | none | `i-town-walk.md` |
| T9 | From the records of a person to its picture, for the town and the games | `nvsim-actors`, `nvengine-actors` | none | `i-town-records.md` |

Nine, because the engine needs two: T8 is how anybody sees the town, and T9 is owed to the original files in any case.

## Choices that can still change

| What | Now | Why it is easy to change |
| --- | --- | --- |
| Who gets the town | Whoever builds from source: `nvdev-` is never shipped, and a release carries no written town | A release with the maker or with the folder is a rule for the owner (rule 1 of LEGAL.md bars files of a game, and these are our own) |
| The names | Tamarisk Junction and the brands above | One list in the map; the owner knows the games and strikes what is too near |
| Photographs | None | A `photos.toml` in one kit |
| The body | MakeHuman's base mesh and targets under CC0 | `Bodies` is a trait; the stand-in works without |
| The grid | 4 feet, 9 feet a storey | Two constants, but every piece follows them: change before T1 part 4 |

## Sources

Read or searched on 26 December 2026; what each gave is in the table of the sizes. No page of or about a game was opened.

- US Federal Highway Administration: the [Manual on Uniform Traffic Control Devices](https://mutcd.fhwa.dot.gov/), and its
  publications on sidewalks and street lighting at the addresses in the table.
- USDA Rural Utilities Service, bulletins 1728F-700, 1728F-804, 1728F-810 and 1753F-152: <https://www.rd.usda.gov/>.
- [Historic American Buildings Survey](https://www.loc.gov/pictures/collection/hh/), Library of Congress; *Wood-Frame House
  Construction*, Agriculture Handbook 73, USDA Forest Service, 1955; Preservation Brief 46, National Park Service.
- [MakeHuman](https://github.com/makehumancommunity/makehuman), `LICENSE.md` at `v1.3.0`;
  [ambientCG](https://docs.ambientcg.com/license/) and [Poly Haven](https://polyhaven.com/license), their licence pages.
- The street of tomorrow, searched on 27 December 2026. Nothing was measured from these, and no piece is a copy of what one shows: they say
  what such a thing had. Patents of the United States: coach and bus 2,415,460 and 2,563,917; booths 2,208,166, 2,438,891 and 3,063,496;
  a telephone with a picture 1,805,594, 2,420,198 and 2,895,005; a car below a bubble 2,596,309; one that floats 3,078,938; a machine that sells
  bottles 2,570,516; a box for newspapers 2,895,639; a meter for parking 2,118,318; a clock with light 1,851,688; a sweeper 2,300,280; boxes to
  call the police 438,361 and 2,214,101; a rocket to ride 2,723,854; a street lamp 2,267,669; signs of glass tubes 2,102,243 and 2,135,484.
  Photographs of a journey by coach in September 1943, Farm Security Administration and Office of War Information, Library of Congress,
  LC-DIG-fsa-8d33316 and LC-DIG-fsa-8d33439. Both kinds are in the public domain.
