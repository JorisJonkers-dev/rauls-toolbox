# nvdata-land

The ground of a cell: what the records LAND, CELL and WRLD of a plugin of Fallout: New Vegas say about it. The far view
tool (`lodwright-core`) reads through it, and the engine is meant to.

Every function takes the payload of one subrecord, already inflated, and returns plain values. The crate reads no file
and walks no groups, and `FormID`s stay as the plugin stores them.

| Module | Does |
| --- | --- |
| `heights` | The heights of a cell from `VHGT`. |
| `layers` | Normals, vertex colours, base textures and additional layers with their opacities. |
| `land` | `LandReader`: a whole `LAND` record from its subrecords in order. |
| `cell` | `CellFields`: the flags, the place on the grid and the water height of a `CELL`. |
| `world` | `WorldFields`: the parent of a `WRLD`, what it takes from it, its default heights and its corners. |
| `write` | The writer of the same subrecords, for tests (feature `writer`). |

A subrecord that cannot be read is refused with an error that names it and says how much was wrong. One record holds at
most 256 additional layers, so that a hostile one cannot ask for unbounded memory.

## Role

`domain`. It computes over bytes: no file, process, environment or clock access.

## What it takes from the claims

The claims are those of [`specs/records/cell-world-land.md`](../../specs/records/cell-world-land.md). `[documented]`
with "Oblivion" means that only the public pages on Oblivion say it; that New Vegas does the same is then
`[hypothesis]` (claim C27).

| Claim | Tag | What the code does with it |
| --- | --- | --- |
| C1 | `[documented]` | `XCLC` is two signed 32-bit numbers and a word of hide bits. |
| C2 | `[documented]` | `CELL_UNITS` is 4096. |
| C4, C5 | `[documented]` | The bits of the flag byte of a cell, and `XCLW` as a float. |
| C6 | `[hypothesis]` | The largest float is no water height of its own. |
| C8 | `[documented]` | `VHGT` is a float, 33 rows of 33 bytes and 3 unused bytes. |
| C9 to C12 | `[documented]`, Oblivion | The bytes are signed differences from the south-west corner, in steps of 8; neighbours share edges. |
| C13, C14 | `[documented]` | `VNML` and `VCLR` are three bytes for each of 33 by 33 points. |
| C15, C18, C19 | `[documented]`, Oblivion | Red, green, blue; the 17 by 17 grid of a quadrant; the order of the layers. |
| C16, C17 | `[documented]` | `BTXT`, `ATXT` and `VTXT`, and that a `VTXT` belongs to the `ATXT` before it. |
| C22 to C25 | `[documented]` | `WNAM`, `PNAM` and its bits, `DNAM`, `NAM0` and `NAM9`. |

How a byte of a normal stands for a direction, which quarter a hide bit hides and what a child worldspace takes from
its parent are open; the spec names a request for each. The crate keeps the values as they are stored.

## Where it came from

Moved from `lodwright-core` and `lodwright-testkit` (ledger `ports/ledger/lodwright-rs/lodwright-land.toml`). The
`// source: <id>` comments name rows of [the provenance records](../../notices/lodwright-rs/README.md).
