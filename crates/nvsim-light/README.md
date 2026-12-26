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
| `src/marks.rs`, `src/numbered.rs` | The marks by number, and the names of the single numbers |

## Rules of this domain

- **A damaged record costs its own light and never the room.** The cell and the reference are forms of [`nvsim-world`](../nvsim-world/README.md), so a room whose light is damaged is there without a light, a reference to a damaged lamp stands there and does not shine, and a room whose template is damaged or missing has its own values. The report of the start names the record.
- **A number that is not finite is damage.** Nobody could reckon with it.
- **The light of a cell outside is not read.** It comes from the weather.
- **A value that a record can leave out is nothing here, and not 0.** Whoever draws takes a value of its own then. A script that asks gets 0.
- **An unknown bit is no mark.**
