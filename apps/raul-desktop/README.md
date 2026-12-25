# raul-desktop

Raul's window: the front end of `apps/raul-ui` in the web view of the system, over the jobs of `raul-jobs`. It is built with Tauri
([ADR 0052](../../docs/adr/0052-raul-desktop-app-with-a-shared-web-front-end.md)).

It is a workspace of its own with its own lock file, so that nobody needs the libraries of a web view to build or check the command line.
Without the feature `window` nothing of Tauri is compiled.

| Part | What it does |
| --- | --- |
| `calls`, `calls/` | What a page may ask for, and the answer |
| `machine`, `machine/` | The real machine behind the jobs: locks, programs, downloads, folders |
| `closing` | What closing the window means for a run that is going on |
| `link` | Where a link leads: to a page of the window itself, or to the player's browser |
| `only` | One window at a time |
| `size` | The size of the window, kept from one time to the next |
| `log` | The run log of the window |
| `src/main.rs` | Connects these to a Tauri window. It is as thin as it can be, because a test of it needs a screen |

`capabilities/` holds the rights that Tauri gives the page, and `tests/rights.rs` holds them to the few that it needs.
[The page of the window](../../docs/features/desktop-window.md) says how to build, run and test it.
