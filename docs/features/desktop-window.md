# Raul's window

Summary: a window (`raul-desktop`) with the pages of Raul over the same jobs as the commands, to be built from source today: Doctor and Commands work on your own Instance.

The window opens the front end of Raul (`apps/raul-ui/`) and runs its pages on the jobs of `raul`. Nothing in it is made up: what it shows
is what the commands say.

## State

Partly built. It has the two pages that already work on the jobs:

- **Doctor** runs the checks of [`raul doctor`](doctor.md) and shows what they found.
- **Commands** lists everything that Raul can do from a window, with a form for the options of each command.

The other pages of [the design demo](front-end-demo.md) still show invented data, so the window leaves them out until they run on the jobs.

There is no download. The window can only be built from source, it has no installer and no package, and it does not update itself. It was tried on
Linux. For Windows and macOS only a compiler check was made.

## How to use it

Build the page first, then the window:

```sh
cd apps/raul-ui
pnpm install --frozen-lockfile
pnpm build:desktop
cd ../raul-desktop
cargo run --features window
```

On Linux this needs the development files of WebKitGTK 4.1, GTK 3 and libsoup 3, and `pkg-config`. With Nix, this shell has them:

```sh
nix-shell -p webkitgtk_4_1 gtk3 libsoup_3 pkg-config
```

On Windows the window uses WebView2, which is a part of Windows 11, and on macOS the web view of the system.

An example: open the window, press Run all checks, and read the problems, worst first. Then open Commands, choose `raul logs`, switch Follow on and
press Start. The lines come in until you press Cancel or close the window.

The window reads the same settings file as `raul`. Without an Instance in it, Doctor says that none is set up.

## What happens

**Commands and the window together.** You can use `raul` in a terminal while the window is open. Whoever changes an Instance first has it; the other one
is told that it is in use and by what. An Instance that you add in a terminal is known to the next thing you start in the window.

**A command that changes something.** It first makes a plan, which changes nothing. Raul does what the plan lists, and refuses it when the Instance has
changed since then. The pages do not show the plan yet, so the Commands page cannot start a command that has one: it says that the command has to be
planned first.

**Closing the window.**

| What runs | What happens |
| --- | --- |
| Nothing | The window goes. |
| A command that changes nothing | It is asked to stop. The window goes at once when it has stopped, and after two seconds at the latest. |
| A command that changes something | It is asked to stop at a safe point, and the window waits for it. Its title says so, and nothing new starts. |
| The same, and it does not stop | After ten seconds the title says that. Close the window again to end it where it is. The next command can open the Instance, and `raul instance undo` takes back what was half done. |
| The game, or a program started with `raul run` | It goes on, and so does the window, whose title says that it closes when the game ends. Close the window again to stop the game. |

Ctrl-C in the terminal that started the window counts as closing it, and so does the signal that a Linux system sends to programs when it shuts down (SIGTERM).

**One window.** A second start brings the window that is open to the front, and ends.

**Its size** is kept when you close it, and whether it filled the screen. Where it stood is not. The size is in `window/size.json`, in the folder that also has the
run logs (`$XDG_STATE_HOME/nvmod`, on Windows `%LOCALAPPDATA%\nvmod`).

**A link** opens in your browser when it begins with `http` or `https`. Any other link opens nothing.

**The run log.** The window writes one log for as long as it is open, and `raul logs` calls it `window`. It says which command started and how it ended, also when
the window cut it off. The options that you gave are not in it.

**What a page may do.** It can ask what Raul can do, start a command and cancel it. A plan is only applied when this window made it. A page has no access to
the net, to files or to other programs, it loads nothing from outside, and the web view keeps nothing between two starts. It has no developer tools.

## Limits and known faults

- A page that is loaded again, from the menu of the web view, loses its results. What it had started is asked to stop, but for the game.
- The Play button does nothing yet. It says so.
- When you add an Instance while the window is open, the log shows its folder by its path until the window is opened again. The home folder is always replaced.
- `raul update` in the window is about the window's own program, and a build from source gets no updates.
- On Windows a release says nothing when it cannot open its window, because it has no terminal to say it in. The reason is in the run log.
- A second start while the window waits for a command to end only shows that window, which closes afterwards. Start it again then.
- A second start cannot always bring the open window to the front: under Wayland the desktop may refuse it.
- Not tried: the Steam Deck, screens with several scales, and Wayland without X.

## Where it lives

`apps/raul-desktop/`: `src/main.rs` is the only file that knows Tauri. [ADR 0052](../adr/0052-raul-desktop-app-with-a-shared-web-front-end.md) has the decisions and the
measurements, and [raul-ui](../components/raul-ui.md) the front end.

The tests run in that folder. The first line needs neither a screen nor the libraries of the web view. The second opens real windows on a virtual screen, on Linux only, and
needs the shell above with `xvfb-run` added. Outside of Nix, `WebKitWebDriver` is a package of its own.

```sh
cargo nextest run
xvfb-run -a cargo nextest run --features window --test window --run-ignored only
```
