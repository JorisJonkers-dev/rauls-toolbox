# Profiles

Summary: keep several lists of mods side by side, and change between them with `raul profile select`.

A page of an example. It has one of everything that a page can hold.

## State

Partly **built**. What _does not_ work yet stands under [the limits](#limits-and-known-faults).

## How to use it

```sh
raul profile create "A second one"    # an empty Profile, <name> in quotes
raul profile select "A second one"
```

1. Make a Profile.
2. Choose it:
   - with the command, or
   - in the window.

| Command | Does |
| --- | --- |
| `raul profile list` | Lists them |
| `raul profile delete` | Moves one to the trash; see [another page](trash.md) and [a file of the project](../adr/README.md) |

> A quote holds text of its own.

---

## Limits and known faults

- HTML is text: <b onclick="alert(1)">not bold</b>, and [no link](javascript:alert(1)).
- The project is on [GitHub](https://github.com/JorisJonkers-dev/rauls-toolbox).
