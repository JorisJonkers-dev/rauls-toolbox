# Raul's window

Summary: a window (`raul-desktop`) with the pages of Raul over the same jobs as the commands, to be built from source today: its pages work on your own Instance, from the first setup over the mods and the load order to LOD and playing.

The window opens the front end of Raul (`apps/raul-ui/`) and runs its pages on the jobs of `raul`. Nothing in it is made up: what it shows
is what the commands say.

## State

Partly built. It has the pages that work on the jobs:

- **Home** says whether the open Profile is ready to play, and what is in the way. **Play** in the bar at the top shows what a start does, and then starts the game.
- **Installed** has the mods of the Profile: install, switch on and off, order, and which files of one another replaces.
- **Collections** gets and installs lists of mods: those that Raul carries, a collection of Nexus Mods, or a list from a file.
- **Load order** has the plugins, and sorts them.
- **Versions** saves the Profile under a name and opens a version again.
- **Backups and saves** lists the [backups](backups.md) of the Profile's lists, its [saves](saves.md) and the backups of those, makes new ones and puts one back.
- **Game settings** has the settings of the game that Raul knows, for this Profile.
- **Distant land** builds the [LOD](lod-generation.md) and shows what of it is there.
- **Doctor** runs the checks of [`raul doctor`](doctor.md) and shows what they found, and which commands can start now. A finding has a button to the page that helps
  with it, and a command that waits for something has one for what comes first.
- **Commands** lists everything that Raul can do from a window, with a form for the options of each command.
- **System** has the engines, the updates of Raul, the trash, the run logs, and the file for a bug report.
- **Add-ons and tools** has the small mods that Raul makes for yours and the [tools and data files](pinned-tools.md) that it fetches, each with its version and where it stands.
- **Settings** has the folders of the game, the free space, the stores that sold the game, to which you [sign in](store-sign-in.md), and the account of Nexus Mods, for which it [saves the key](nexus-key.md). Under More are how the
  window looks, whether Raul [backs up a Profile](backups.md) before a change, and whether it looks for a new version when the window opens.

On a computer without an Instance the window opens the first setup. It finds the copies of Fallout: New Vegas and Fallout 3, offers a
name and a folder for the Instance, asks what goes in, shows the plan, and makes the Instance once you agree
([what a setup does](setup-pipeline.md#what-happens)). For Fallout 3 it offers the game's own engine only, and asks nothing about Tale
of Two Wastelands.

Three pages of [the design demo](front-end-demo.md) have no job yet and show invented data, so the window leaves them out: Side by side, Benchmarks and Stability.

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

In that shell GTK does not find the settings of its folder dialog, so a folder is typed. With `export XDG_DATA_DIRS="$GSETTINGS_SCHEMAS_PATH:$XDG_DATA_DIRS"` it does.

On Windows the window uses WebView2, which is a part of Windows 11, and on macOS the web view of the system.

An example: open the window, press Run all checks, and read the problems, worst first. Then open Commands, choose `raul logs`, switch Follow on and
press Start. The lines come in until you press Cancel or close the window.

Ctrl K opens the search. Type the first letters of a page, a mod, a plugin, a Profile or a command, and press Enter. Type `keys` there for a list of the keys.

The window reads the same settings file as `raul`, and the first setup adds the Instance to it.

## What happens

**Commands and the window together.** You can use `raul` in a terminal while the window is open. Whoever changes an Instance first has it; the other one
is told that it is in use and by what. What only reads is never in the way of a change, such as the questions that the window asks by itself and the plan
that it shows you. An Instance that you add in a terminal is known to the next thing you start in the window.

**A command that changes something.** It first makes a plan, which changes nothing, and the window shows it: what will change, and what it asks you to choose.
Raul does what the plan lists once you agree, and refuses it when the Instance has changed since then. A change that can be taken back has Undo in the message
that says it is done.

**When something else comes first.** Some commands need another one before them: sorting and building LOD read the plugins of a Profile in its Staging tree, which a
Profile that was never put together does not have. The window then says so and has a button for what comes first. It shows what that would change, does it after your
yes, and then asks again about the change that you wanted. The pages Load order and LOD offer it too, in the place of what they cannot show yet.

**When Play is refused.** The window says why, and has the button that helps beside the reason: for an engine that cannot play, the one that goes back to the game's own engine,
which then asks about Play again; for anything else, the Doctor. Nothing is started and nothing is changed until your yes.

**What is gone, and how it comes back.** A backup, or a set of saves, that you put back first keeps the state before as a new backup, so putting that one back undoes it. Only a save that came back with it stays. A save that you delete goes
to the trash of the Instance. Undo does not bring it back, and the window says so before your yes. Old backups that you remove are gone for good, and it says that too.
A mod list that you saved and delete under Collections stands there under Deleted lists, with a button that puts it back.

**Your answers to installers.** The menu of a mod on Installed has the answers that its installer got from you: other answers install the mod again in its place, and Undo takes that back.
An open list under Collections has those that you gave for its mods, and drops them when you want the ones of the list again.

**Which Instance.** The window opens the current Instance and its active Profile, as a command does that names neither. The only Instance is the current one. The bar at the
top changes the Profile, and with several Instances also the Instance. `raul config set instance <name>` does the same.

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

**Its size** is at least 800 by 560 points, and every page fits into that. It is kept when you close the window, and whether it filled the screen. Where it stood is not. The size is in `window/size.json`, in the folder that also has the
run logs (`$XDG_STATE_HOME/nvmod`, on Windows `%LOCALAPPDATA%\nvmod`).

**A link** opens in your browser when it begins with `http` or `https`. Any other link opens nothing.

**The run log.** The window writes one log for as long as it is open, and `raul logs` calls it `window`. It says which command started and how it ended, also when
the window cut it off. The options that you gave are not in it.

**What a page may do.** It can ask what Raul can do, start a command and cancel it, hand over the key of Nexus Mods and what you type to sign in to a store, and ask you for a folder. Of that folder it gets the path, and it cannot look into it. A plan is only applied when this window made it. A page has no access to
the net, to files or to other programs, it loads nothing from outside, and the web view keeps nothing between two starts. It has no developer tools.

**Choosing a folder.** The button in a field for a folder opens the dialog of your system. What you choose goes into the field, and nothing else happens until you go on. You can always type the path in its place. On Linux
it is the dialog of GTK 3; under Wayland it may open beside the window and not on top of it. Where the settings of that dialog are not installed, the window opens none, says so, and you type the path.

## Limits and known faults

- A page that is loaded again, from the menu of the web view, loses its results. What it had started is asked to stop, but for the game.
- A file is typed: there is no button to look for one. A folder can be chosen, but not on the page Commands, where a field does not say which of the two it wants.
- A tool that was fetched cannot be removed: Raul has no command for that.
- Programs that you start with `raul run` have no page of their own. Their commands are on the page Commands.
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
needs the shell above with `xvfb-run` added, and that `export` for the test of the folder dialog. Outside of Nix, `WebKitWebDriver` is a package of its own.

```sh
cargo nextest run
xvfb-run -a cargo nextest run --features window --test window --run-ignored only
```

`cargo xtask check raul-desktop` runs the first line with format and Clippy, and `cargo xtask check --changed` does it when a change
reaches the window. [The CI](../ci.md#which-systems-run-where) runs the first line for a pull request, on Linux. The merge
queue runs both lines and builds the window for Linux, macOS and Windows.
