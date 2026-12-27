# nvsim-light

The light of every room of a game: what a cell and its template say of it, and the lamps that hang there. New Vegas and Fallout 3 have the same records for it, so nothing here asks which game is played.

Role: `domain`. No file, no clock, no process, and nothing is drawn. The claims are in [rooms-and-lamps](../../specs/light/rooms-and-lamps.md), and the code names the claim that it follows.

| File or folder | Holds |
| --- | --- |
| `src/room_light.rs` | `RoomLight`: the ten values of a room, and which of them a template gives by the nine marks |
| `src/forms/cell.rs` | `CellLight`: what a cell states, its template, its marks, and the image space of a room |
| `src/forms/template.rs` | `Template`: ten values that many rooms share |
| `src/forms/lamp.rs` | `Lamp`: radius, colour, marks, falloff, angle and fade |
| `src/forms/placed.rs` | `OwnLight`: by how much the light of a placed lamp goes farther than that of its lamp, and the source of its glow |
| `src/screen.rs` | `Look`: the colours, the glow and the eye of a place, what a modifier changes of them, and what lies between two times of the day. The claims are in [image-spaces](../../specs/weather/image-spaces.md) |
| `src/forms/image_space.rs` | `ImageSpace`: the look that a record states, in each of the three lengths of the record |
| `src/forms/image_space_modifier.rs` | `ImageSpaceModifier`: its factors and sums with their curves. Nothing says yet which ones a script has switched on |
| `src/forms/world_screen.rs` | `WorldScreen`: the image space of a worldspace, or that of its parent |
| `src/stores/rooms.rs` | What play has set of cells and templates, `Rooms`, which says what counts now, and the functions that set something |
| `src/stores/lamps.rs` | The same for lamps and for the radius of a placed one: `Lamps` |
| `src/changed.rs` | `Changed`: the numbers and the marks that play has set of one form |
| `src/near.rs`, `src/stores/near.rs` | The system `light.near`: the light of the rooms in which a player is, and every lamp near a player |
| `src/rows/` | Both of them as rows, for whoever draws |
| `src/commands.rs` | The types of the commands and the events of this domain. There is none of either yet: only a script changes a light |
| `src/bridge.rs` | `ScriptLight`: what a script gets of this crate |
| `src/functions/`, `src/args.rs` | The bodies of the script functions, one file for each file of the catalogue |
| `src/section.rs` | The section `light` of a save |
| `src/marks.rs`, `src/numbered.rs` | The marks by number, and the names of the single numbers |

## Rules of this domain

- **A damaged record costs its own light and never the room.** The cell and the reference are forms of [`nvsim-world`](../nvsim-world/README.md), so a room whose light is damaged is there without a light, a reference to a damaged lamp stands there and does not shine, and a room whose template is damaged or missing has its own values. The report of the start names the record.
- **A number that is not finite is damage.** Nobody could reckon with it.
- **The light of a cell outside is not read.** It comes from the weather.
- **A value that a record can leave out is nothing here, and not 0.** Whoever draws takes a value of its own then. A script that asks gets 0.
- **An unknown bit is no mark.**
- **What play sets is beside the form, number by number.** Only what was set is kept. Everything else is as the plugins have it, also those of the next session.
- **A value of a template or a lamp is set for every place at once.** A room gives its light to nobody, except to a template that copies it.
- **Whether a lamp is switched on is not here.** A lamp is a placed reference, and `nvsim-world` switches every one of them.

## Rows for whoever draws

`RoomRow` has the light of every room in which a player is, with all that its template gives already in it. `LampRow` has every lamp in the cells near a player: its values with the radius that it has there, where it hangs, how it is turned, whether it shines, and the source of its glow. Near is what `nvsim-world` calls near: the cells around each player outside, and the whole cell inside.

- **A row is made again in the tick in which something of it changes**: a value, a mark, a template, a switch, a place, or a player who goes into another cell. A row that stays as it is is not touched, so nobody is told of it.
- **A lamp that is off has a row** that says so. So switching one on changes a row and adds none.
- **A room without a light has a row** without one. Whoever draws chooses what is seen then.
- **A room that is like the outside says so.** Its row has the light that the room and its template state, because the light of the weather is not joined yet.
- **Nothing here is saved.** A load works it out again from where everything is. So the section `light` is restored after every section that puts a reference somewhere or takes one out of the world.
- **Nobody draws these rows yet.**

`cargo bench -p nvsim-light --bench near` measures one tick of the system after one change. The numbers are from a desktop with an 8-core x86-64 processor that did other work as well.

| What happens in the tick | Lamps near | In the middle | 99 of 100 below |
| --- | --- | --- | --- |
| Nothing | 1,000 | 2.3 µs | 2.6 µs |
| One lamp is switched | 1,000 | 3.4 µs | 34 µs |
| One lamp gets a radius of its own | 1,000 | 3.4 µs | 4.4 µs |
| One lamp moves | 1,000 | 4.0 µs | 5.1 µs |
| A value of the room is set | 1,000 | 3.2 µs | 4.4 µs |
| A value is set of the lamp that hangs in all 1,000 places | 1,000 | 0.74 ms | 4.3 ms |
| Outside, a player goes into the next cell of 22,500 | 50 | 0.28 ms | 3.7 ms |

Making the list of 46,000 lamps by their cells, once at the start, takes 14 ms. The high numbers on the right are those of a machine that did other work.

## Script functions

Every row of `catalogue/jip_light.toml` and `catalogue/johnnyguitar_light.toml` has its body here. A body goes through the capability `light` of [`nvsim-script`](../nvsim-script/README.md#capabilities), and `ScriptLight` calls the functions of `src/stores/`.

- **The two extenders count the numbers of a light in their own ways**, and a template in another way than a cell. Each file has the list of its pages.
- **Reading a cell gives the value of the cell itself**, also where its template counts.
- **A form that is not there, a number that is not there and a mark that says nothing of the light are errors** with the reason. Nothing is changed then. No page says what an extender does there.
- **Of the marks of a cell a script sets those that say something of its light**: 7, and 8 to 16. It reads 0 to 16.
- `GetLightAmountAtPoint` and `GetActorLightAmount` have no row. They ask how bright it is somewhere, and nobody works that out.

## In a save

The section `light` holds what play has set, by names that outlast a load order. What belongs to a plugin that is missing sleeps and is back with it. A bond between a room and a template needs both ends: while one is missing, the room follows the template of its plugin. A game can go on without a damaged section, and every light is then as its plugin has it.
