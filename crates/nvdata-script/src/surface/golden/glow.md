# What glows

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### MadeUpGetGlow

Returns how a "lamp" glows: the given one, or the reference the function is called on.

- **Name:** `madeUpGetGlow` in Luau, `made_up_get_glow` in Python, Ruby and Rust
- **Other old names:** `mugg`, `MadeUpGlow`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `lampRef` is given
- **Parameters:**
  - `lampRef` (`lamp_ref` in Python, Ruby and Rust): `form`, a lamp (`light`). It may be left out
- **Returns:** `float`
- **Permission:** `light.read`
- **Works:** yes, since version 2 of the table
- **From:** The older extender, The made-up extender since version 1.2 beta 3 ([page](https://docs.example.org/MadeUpGetGlow))

### MadeUpSetGlow

Lets somebody glow for the hours in a global.

- **Name:** `madeUpSetGlow` in Luau, `made_up_set_glow` in Python, Ruby and Rust
- **Called on:** somebody in the world (`actor`)
- **Parameters:**
  - `global` (`global_` in Python): `form`, a global variable (`global`)
  - `how`: `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** `light.write` and `actors.write`
- **Works:** yes, since version 1 of the table
- **From:** The made-up extender ([page](https://docs.example.org/MadeUpSetGlow))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- `MadeUpAsk`: The older extender. Its own page is not known here, [this one](https://docs.example.org/all) names it
- [`MadeUpZero`](https://docs.example.org/MadeUpZero): The made-up extender, The older extender
