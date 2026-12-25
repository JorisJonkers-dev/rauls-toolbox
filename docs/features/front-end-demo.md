# The clickable design demo

Summary: the Vue front end of Raul, built as a clickable demo with mock data: every page and dialog of the design is shown, and the sidebar, the dialogs and the gallery work, but the actions only partly do what the real app does.

Raul's screens are one set of Vue components (`apps/raul-ui/`). The demo is the first build of that set: one HTML file that opens from disk, with made-up data. The same components will run in the desktop app and on the site.

## State

Partly built. The components of the design are in place: the shell with its sidebar and top bar, the pages Home, Installed, Collections, Load order, Versions, Game settings, Side by side, Distant land, Benchmarks, Stability, Doctor, Commands, System and Settings, the Setup steps, and the dialogs.

Two pages already work the way the desktop app will:

- **Doctor** starts the job of `raul doctor` and shows its findings.
- **Commands** lists everything that `raul` can do from the window, with a form for the options of each command.

They talk to Raul's jobs, and in the demo a stand-in in the browser plays made-up runs of them. A line at the bottom of the window says all the time that the data is made up. The other pages show a made-up state ([src/mock.ts](../../apps/raul-ui/src/mock.ts)), because their jobs do not exist yet. There, navigation and closing a dialog work; most other buttons do nothing.

## How to use it

Open the demo file, or run the package in its folder:

```
cd apps/raul-ui
pnpm install --frozen-lockfile
pnpm build
```

Then open `apps/raul-ui/dist/index.html` in a browser. The sidebar moves between the pages.

An example: open Commands, click `raul logs`, switch Follow on and press Start. The lines come in one by one until you press Cancel.

`dist/gallery/gallery.html` shows every shared component on its own; `dist/judge/judge.html` shows the new components to judge, each in a few versions.

## What happens

- A click on a sidebar item opens its page. A click on a dialog's close button closes it.
- On the Doctor page, Run all checks shows a bar with the check it is at, then the findings, problems first. Cancel stops it. The result stays when you go to another page and come back.
- A job stops at a point where it is safe to stop, so a cancel can take a moment. When the job has not stopped after ten seconds, or the cancel did not arrive, the page says that there is no answer yet. You can press Cancel again.
- On the Commands page, a click on a command shows its options. A field that is left empty is not sent, so the command uses its own value. A text or a path is sent as you typed it. A wrong or missing value is named at its field, in a list at the row of the value, and nothing starts.
- An option that takes several values has a row for each and one more for the next.
- A command that changes something asks once more before it starts. The keyboard focus moves to the question: press Tab and Enter to go on.
- When a command cannot be shown, for example one of a newer Raul, the others stay, and the page says how many are missing and why.
- A run ends as done, done with a problem found, done with a failed check, cancelled, or failed with the reason. The text of the result is the text that the command line prints.
- `raul my-helper clean` on the Commands page is a made-up tool. It shows that a tool added by a player gets a form too. It fails on a plugin called `broken.esp`.
- On the other pages, every other button, field and menu item is drawn but does nothing in the demo. A change of a value is not kept.
- The data is the same each time the page loads, and results of runs are gone: one profile named "Demo profile", one collection of made-up mods, a finished setup.

## Limits and known faults

- The demo does not run an engine, a job or a check. Every run, finding and log line in it is made up.
- The Doctor page has no buttons that fix a finding: the job says in words what to do.
- The form takes a path as text. It has no button to browse for a folder yet.
- The made-up `raul logs` cannot filter or count; it says so when you ask.
- The keyboard shortcuts and the test situations panel show the mock data only.
- The screens hold no game content and no picture made from game data. The place pictures are drawn vector scenes.
- The page for the site (Home, Progress, Roadmap, Guide, Live demo, Download) is not built yet.

## Where it lives

[raul-ui](../components/raul-ui.md) is the component overview. [ADR 0052](../adr/0052-raul-desktop-app-with-a-shared-web-front-end.md) is the decision. The commands on the Commands page come from `raul schema`. `pnpm verify` in the package runs every check, the tests and the builds, and `pnpm flows` does in a browser what this page promises.
