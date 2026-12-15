# The clickable design demo

Summary: the Vue front end of Raul, built as a clickable demo with mock data: every page and dialog of the design is shown, and the sidebar, the dialogs and the gallery work, but the actions only partly do what the real app does.

Raul's screens are one set of Vue components (`apps/raul-ui/`). The demo is the first build of that set: one HTML file that opens from disk, with made-up data. The same components will run in the desktop app and on the site.

## State

Partly built. The components of the design are in place: the shell with its sidebar and top bar, the pages Home, Installed, Collections, Load order, Versions, Game settings, Side by side, Distant land, Benchmarks, Stability, Doctor, System and Settings, the Setup steps, and the dialogs. The data behind them is a mock ([src/mock.ts](../../apps/raul-ui/src/mock.ts)), and the actions are thin: navigation and closing a dialog work; most other buttons do nothing yet. Task #63 replaces the mock with the typed service interface, and the demo then shows what the real program does.

## How to use it

Open the demo file, or run the package in its folder:

```
cd apps/raul-ui
pnpm install --frozen-lockfile
pnpm build
```

Then open `apps/raul-ui/dist/index.html` in a browser. The sidebar moves between the pages. `dist/gallery/gallery.html` shows every shared component on its own; `dist/judge/judge.html` shows the new components to judge, each in a few versions.

## What happens

- A click on a sidebar item opens its page. A click on a dialog's close button closes it.
- Every other button, field and menu item is drawn but does nothing in the demo. A change of a value is not kept.
- The data is the same each time the page loads: one profile named "Demo profile", one collection of made-up mods, a finished setup.

## Limits and known faults

- The demo does not run an engine, a job or a check. A progress bar or a check list shows the mock data, not a real run.
- The keyboard shortcuts and the test situations panel show the mock data only.
- The screens hold no game content and no picture made from game data. The place pictures are drawn vector scenes.
- The page for the site (Home, Progress, Roadmap, Guide, Live demo, Download) is not built yet.

## Where it lives

[raul-ui](../components/raul-ui.md) is the component overview. [ADR 0052](../adr/0052-raul-desktop-app-with-a-shared-web-front-end.md) is the decision. The checks are `pnpm check` in the package and `pnpm build`.
