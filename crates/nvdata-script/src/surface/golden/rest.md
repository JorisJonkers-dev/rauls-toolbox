# What is left

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### madeUpCount

Returns how many values it was given.

- **Name:** `madeUpCount` in Luau, `made_up_count` in Python, Ruby and Rust
- **Parameters:**
  - up to 15 more values, each `madeValue` (`made_value` in Python, Ruby and Rust): `any`
- **Returns:** `int`
- **Permission:** none
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The made-up extender ([page](https://docs.example.org/madeUpCount))

### MadeUpEnd

Ends what was made up.

- **Name:** `madeUpEnd` in Luau, `made_up_end` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The made-up extender ([page](https://docs.example.org/MadeUpEnd))

### MadeUpTake

Takes a thing out of a list and returns it.

- **Name:** `madeUpTake` in Luau, `made_up_take` in Python, Ruby and Rust
- **Parameters:**
  - `from` (`from_` in Python): `form`, a list of forms (`form_list`)
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** yes, since version 1 of the table
- **From:** The made-up extender (`observation:made-up-take`)
