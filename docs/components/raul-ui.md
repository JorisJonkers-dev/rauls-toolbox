# raul-ui

The Vue front end of Raul ([ADR 0052](../adr/0052-raul-desktop-app-with-a-shared-web-front-end.md), decision 68 of [PLAN.md](../PLAN.md)). It is one Vite package in `apps/raul-ui/`, not a crate. It has three builds: the clickable demo with mock data, the judge page and the component gallery. The desktop shell and the site build come with Tasks #63 and later.

## What is in the package

| Folder | Holds |
| --- | --- |
| `src/ui/` | The shared components, `Ui*.vue`, exported from `src/ui/index.ts` and shown in the gallery |
| `src/parts/` | Parts that read the state: lists, jobs, runs, the game settings rows, the toasts and the menu layer |
| `src/dialogs/` | The dialogs, by the type of the open dialog (`DIALOGS` in `src/dialogs/index.ts`) |
| `src/pages/` | The pages drawn by Vue (`PAGES_VUE`); a page not in the map is not drawn |
| `src/setup/` | The Setup steps drawn by Vue (`STEPS_VUE`) |
| `src/gallery/`, `src/judge/` | The gallery and the judge page; each has its own entry HTML file |
| `src/bridge.ts` | The state the components read and the document's click and input handlers. New code: the mock stand-in for the service interface |
| `src/mock.ts` | The mock state: one profile, one collection, a finished setup. New code |
| `src/legacy.ts` | The shapes of the state and the models, as types. The contract the mock and the service share |
| `src/shell.ts`, `src/tour.ts`, `src/App.vue`, `src/main.ts` | The app shell, the Play button and sidebar data, the guided-tour hook |
| `scripts/check-components.ts` | `pnpm check`: every shared component is exported, shown in the gallery and used; class names are the component's own |

## Rules that hold

- A component draws what the state holds and runs actions with `data-act` and `data-arg`. It does not call the desktop shell.
- Only `src/bridge.ts` reads the state. A page calls `G` and `act()` from there.
- The package holds no game art, no picture made from game data and no screenshot. Icons are drawn in code; the UI font is named, not bundled.
- The package is self-contained: nothing outside `apps/raul-ui/` is read by a build or a check.

## Commands

In `apps/raul-ui/`, with pnpm (the lock file is `pnpm-lock.yaml`):

```
pnpm install --frozen-lockfile
pnpm build        # vue-tsc, then the demo, judge and gallery builds into dist/
pnpm check        # the component rules
pnpm lint         # eslint; pnpm lint:css for the styles; pnpm verify runs them all
```

`pnpm build` writes `dist/index.html` (the demo), `dist/judge/judge.html` and `dist/gallery/gallery.html`, each one file.

## Known limits

- The mock stands in for the state of the demo. Most actions do nothing yet; see [the feature page](../features/front-end-demo.md).
- Node is not pinned by the repository's `mise.toml`, so the build uses the Node on the machine. Vite 8 needs Node `^20.19.0 || >=22.12.0`.
