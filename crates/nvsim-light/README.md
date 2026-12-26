# nvsim-light

The light of every room of a game: what a cell and its template say of it, and the lamps that hang there. New Vegas and Fallout 3 have the same records for it, so nothing here asks which game is played.

Role: `domain`. No file, no clock, no process, and nothing is drawn. The claims are in [rooms-and-lamps](../../specs/light/rooms-and-lamps.md), and the code names the claim that it follows.

| File or folder | Holds |
| --- | --- |
| `src/room_light.rs` | `RoomLight`: the ten values of a room, and which of them a template gives by the nine marks |
| `src/forms/cell.rs` | `CellLight`: what a cell states, its template, and its marks |
| `src/forms/template.rs` | `Template`: ten values that many rooms share |
| `src/forms/lamp.rs` | `Lamp`: radius, colour, marks, falloff, angle and fade |
| `src/forms/placed.rs` | `OwnLight`: the own radius of a placed lamp, and the source of its glow |
| `src/stores/rooms.rs` | What play has set of cells and templates, `Rooms`, which says what counts now, and the functions that set something |
| `src/stores/lamps.rs` | The same for lamps and for the radius of a placed one: `Lamps` |
| `src/changed.rs` | `Changed`: the numbers and the marks that play has set of one form |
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

## In a save

The section `light` holds what play has set, by names that outlast a load order. What belongs to a plugin that is missing sleeps and is back with it. A bond between a room and a template needs both ends: while one is missing, the room follows the template of its plugin. A game can go on without a damaged section, and every light is then as its plugin has it.
