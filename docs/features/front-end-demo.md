# The clickable design demo

Summary: the Vue front end of Raul, built as a clickable demo with mock data: every page and dialog of the design is shown, and the sidebar, the dialogs and the gallery work, but the actions only partly do what the real app does.

Raul's screens are one set of Vue components (`apps/raul-ui/`). The demo is the first build of that set: one HTML file that opens from disk, with made-up data. The same components will run in the desktop app and on the site.

## State

Partly built. The components of the design are in place: the shell with its sidebar and top bar, the pages Home, Installed, Collections, Load order, Versions, Game settings, Side by side, Distant land, Benchmarks, Stability, Doctor, Commands, System and Settings, the Setup steps, and the dialogs. Side by side, Benchmarks and Stability are a design only: no job of Raul answers them yet, and each says so above itself. The window of the desktop app leaves them out.

These work the way the desktop app will:

- **Home** shows what is wrong with the open profile and the page that fixes it. **Play** starts the game.
- **The top bar** opens another profile, and makes, copies, renames and deletes profiles. Its arrows, or Alt and the left or right arrow key, go back and forward through the pages.
- **The search** at the top, or Ctrl and K, finds pages, profiles, instances, commands, and the mods and plugins of the open profile. The arrow keys move through what it finds, Enter opens it, and Escape closes the search. It also starts the setup of another instance.
- **Installed** lists the mods with their switches, order, groups and conflicts, and installs a download with the questions of its installer.
- **Load order** lists the plugins and what is wrong with them, and sorts them with the reasons.
- **Distant land** builds the LOD, checks its files, and explains each setting. **Tale of Two Wastelands** opens from the menu of Installed.
- **Versions** saves the open profile under a name, opens a version again and deletes one, and goes back to the point where the profile was recorded as stable. The plan names the mods of a version that are gone.
- **Collections** has the mod lists that Raul carries, a collection of Nexus Mods or a list from a file. Get and install downloads what Raul may download, installs it, and names what you get yourself and which mods wait for your answers. The answers are kept for the open profile. The open profile is exported as a list.
- **The first setup** opens by itself on a computer without an Instance: it finds the game, asks what the Instance begins with, the engine and the package of Tale of Two Wastelands, and then shows its plan and does all of it in one run. A setup that stopped offers to go on or to start over.
- **Game settings** and **Settings** change the settings of the game and of Raul.
- **System** chooses the engine that plays the instance, gets and removes versions of nv-rs, updates Raul, shows the free space and the trash, filters the run logs, and makes the file for a bug report after it has shown what goes in.
- **Doctor** starts the job of `raul doctor` and shows its findings.
- **Commands** lists everything that `raul` can do from the window, with a form for the options of each command.

They talk to Raul's jobs, and in the demo a stand-in in the browser plays made-up runs of them, in a small made-up world: a change on one page is there on the next. A line at the bottom of the window says all the time that the data is made up. The three pages that are a design only show a profile without a single run ([src/mock.ts](../../apps/raul-ui/src/mock.ts)), and their buttons do nothing.

## How to use it

Open [the site](site.md) at Live demo, or run the package in its folder:

```
cd apps/raul-ui
pnpm install --frozen-lockfile
pnpm build
```

Then open `apps/raul-ui/dist/index.html` in a browser. The sidebar moves between the pages.

An example: open Installed, click Install mod…, choose Lantern Core and go on. Home then no longer says that a plugin needs it.

The first setup is at `index.html#first`: there the demo is a computer on which Raul runs for the first time.

Another one: open Commands, click `raul logs`, switch Follow on and press Start. The lines come in one by one until you press Cancel.

`dist/gallery/gallery.html` shows every shared component on its own; `dist/judge/judge.html` shows the new components to judge, each in a few versions.

## What happens

- A click on a sidebar item opens its page. A click on a dialog's close button closes it.
- On the Doctor page, Run all checks shows a bar with the check it is at, then the findings, problems first. Cancel stops it. The result stays when you go to another page and come back.
- A job stops at a point where it is safe to stop, so a cancel can take a moment. When the job has not stopped after ten seconds, or the cancel did not arrive, the page says that there is no answer yet. You can press Cancel again.
- On the Commands page, a click on a command shows its options. A field that is left empty is not sent, so the command uses its own value. A text or a path is sent as you typed it. A wrong or missing value is named at its field, in a list at the row of the value, and nothing starts.
- An option that takes several values has a row for each and one more for the next.
- Everything that changes something shows first what it would change, in one dialog, and does it after the yes. When something changed in the meantime, it is made again and shown again. The keyboard focus moves into the dialog: Tab goes through the lines and the buttons, Enter presses one, Escape closes it.
- A change that Raul can take back has Undo in the message that follows it.
- A mod or a plugin moves by dragging, or with Alt and an arrow key when its row has the focus.
- A setup, a build of the LOD, an install of a list or of Tale of Two Wastelands and the game go on while you look at another page.
- Game settings wait until Apply, which writes them in one change.
- When a command cannot be shown, for example one of a newer Raul, the others stay, and the page says how many are missing and why.
- A run ends as done, done with a problem found, done with a failed check, cancelled, or failed with the reason. The text of the result is the text that the command line prints.
- `raul my-helper clean` on the Commands page is a made-up tool. It shows that a tool added by a player gets a form too. It fails on a plugin called `broken.esp`.
- The data is the same each time the page loads, and results of runs are gone. Only the choices under Appearance stay.

## Limits and known faults

- The demo does not run an engine, a job or a check. Every run, finding and log line in it is made up.
- The Doctor page has no buttons that fix a finding: the job says in words what to do.
- A path is typed as text, in a form and on the pages. There is no button to browse for a folder yet.
- The key of Nexus Mods is saved with `raul account nexus-key set` in a terminal. The Settings page checks and removes it.
- A list that was saved cannot be deleted: no command of Raul does that yet.
- The setup makes the Instance that the settings of Raul name. When they name none, it says what to write into the settings file.
- The Load order page has no rules of your own but the lock of a plugin to its place.
- The made-up `raul logs` cannot count, and knows only the filters of the System page; it says so when you ask for another.
- The System page opens no browser: the address of the form for a bug report is there to copy.
- The screens hold no game content and no picture made from game data. The place pictures are drawn vector scenes.

## Where it lives

[raul-ui](../components/raul-ui.md) is the component overview. [ADR 0052](../adr/0052-raul-desktop-app-with-a-shared-web-front-end.md) is the decision. The commands on the Commands page come from `raul schema`. `pnpm verify` in the package runs every check, the tests and the builds, and `pnpm flows` does in a browser what this page promises.
