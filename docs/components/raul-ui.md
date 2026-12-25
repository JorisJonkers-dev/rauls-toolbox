# raul-ui

The Vue front end of Raul ([ADR 0052](../adr/0052-raul-desktop-app-with-a-shared-web-front-end.md), decision 68 of [PLAN.md](../PLAN.md)). It is one Vite package in `apps/raul-ui/`, not a crate. It has five builds: the page of [Raul's window](../features/desktop-window.md), the clickable demo with mock data, the judge page, the component gallery and [the site](../features/site.md). The shell around that page is `apps/raul-desktop/`.

## What is in the package

| Folder | Holds |
| --- | --- |
| `src/ui/` | The shared components, `Ui*.vue`, exported from `src/ui/index.ts` and shown in the gallery |
| `src/parts/` | Parts that read the state: lists, jobs, runs, the game settings rows, the toasts and the menu layer |
| `src/dialogs/` | The dialogs, by the type of the open dialog (`DIALOGS` in `src/dialogs/index.ts`) |
| `src/parts/change.ts`, `reads.ts`, `opened.ts` | What the pages share: the change that is asked for, with its plan; the answers of the jobs that read; the open Instance and Profile |
| `src/pages/` | The pages drawn by Vue (`PAGES_VUE`); a page not in the map is not drawn |
| `src/setup/` | The Setup steps drawn by Vue (`STEPS_VUE`) |
| `src/gallery/`, `src/judge/` | The gallery and the judge page; each has its own entry HTML file |
| `src/service/` | The one interface to Raul's jobs, and what a page needs of it: `useJobs()`, `useRun(job)` and the form of a job |
| `src/service/jobs.json`, `jobs.gen.ts` | What `raul schema` prints, and the types made from it. Both are generated and committed |
| `src/service/desktop.ts` | The jobs behind the window: the only file that knows the desktop shell |
| `src/service/mock/` | The jobs in a browser without Raul: made-up runs, each written against the generated types |
| `src/made-up.ts` | What the screens without a job read and run. A file that imports it shows something that is not real |
| `src/site/` | The site: its frame, its pages and parts, its look (`site.css`), and made-up data for the checks (`example/`) |
| `src/bridge.ts`, `src/mock.ts`, `src/legacy.ts` | Behind `made-up.ts`: the click and input handlers, the made-up state, and its types |
| `src/shell.ts`, `src/App.vue`, `src/main.ts` | The app shell: the sidebar with what runs behind a page, and the keys that work on every page |
| `flows/` | The flows of the demo and of the site in a browser: the checks, the driver of the browser and the server |
| `scripts/check-components.ts` | Part of `pnpm check`: every shared component is exported, shown in the gallery and used; class names are the component's own |
| `scripts/gen-types.ts`, `schema-types.ts` | `pnpm types`, and the other part of `pnpm check`: `jobs.gen.ts` fits `jobs.json` |
| `scripts/site.ts` | Puts the data of the site into its page: the folder in `SITE_DATA`, or the made-up data; and the demo next to it |
| `scripts/guide.ts`, `markdown.ts` | Make the guide from the Markdown of the repository: a tree of texts, never HTML. Notes of a release go the same way |
| `scripts/check-site.ts`, `site-rules.ts` | Reads a built site and refuses whatever would ask another host for something, and a link to a file that is not there |
| `scripts/test.ts` | `pnpm test`: runs every `*.test.ts` with the test runner of Node, loaded through Vite |

## The service

`RaulService` ([src/service/types.ts](../../apps/raul-ui/src/service/types.ts)) has five functions:

| Function | Does |
| --- | --- |
| `describe` | Gives the jobs that the window may show, each with its parameters |
| `start` | Starts a job by name and gives the id of the run. Its events go to a callback: started, progress, parts of the result, and one finished |
| `plan` | Asks a job that changes something what it would change. Gives no run for a job without a plan |
| `apply` | Does what a plan says. Raul refuses a plan that is out of date |
| `cancel` | Asks a run to stop. Its last event then says how it ended |

What carries it is a `Wire`: the mock, or the desktop shell in the window. The entry file connects one with `connect()`, once and before the first page is drawn. Only the build with `--mode demo` may connect the mock, and the one with `--mode desktop` connects the window; `main.ts` stops in any other. A wire says whether its jobs are made up (`madeUp`), and then the footer says so on every screen.

What a wire gives has no type, so the service checks it:

- An event that this build does not know is left out. An end that it cannot read ends the run as a fault of Raul, so that no page waits for ever.
- Each start listens to its own run only. What an earlier run still sends, and anything after the end, is dropped.
- A job whose description cannot be read is left out of the list, and the Commands page says how many and why.
- What the outcome of a completed job holds is not checked. The generated types say what it is.

A job that this build has types for has a typed request and outcome. A job that it only learns of from `describe`, such as a tool that a player added, takes any object and gets the generic form.

When a job is added or its request or outcome changes:

1. `cargo xtask ui-schema` in the repository writes `jobs.json`. With `--check` it only compares, and CI does so for every change that can alter what `raul schema` prints.
2. `pnpm types` in the package writes `jobs.gen.ts`.
3. A page that uses a new job needs a made-up run of it in `src/service/mock/`, which reads and changes the made-up world of `world.ts`. Without one the demo describes the job, and its run says that the demo has no answer for it.

`pnpm types` stops at a schema that the types cannot hold, such as a list with fixed first items that may be shorter or longer. A number above 2^53 loses digits in a browser. So a 64-bit number is fine for a count, a size or a time in milliseconds, and refused for a field whose name says that it is an id, a hash, a seed, a set of flags or a time in nanoseconds: send those as text.

## How a page reads and changes

- A page reads with `useRead(job, request)`. The answer is kept by the job and its request, so two pages that ask the same share it. It is asked again after a job that changed something, and never on a timer.
- The open Instance and Profile come from `useOpened()`. Each request names both.
- A page changes something with `changes.ask({ job, request, title })`. The one dialog (`src/dialogs/PlanDialog.vue`) shows the plan, asks the questions that belong to it, and applies it after the yes. A refusal is shown in the words of the job. No page has a dialog of its own for this.
- A refusal has the button that helps. The job that comes first is in the failure (`first`), which the job in Rust sets; without one the page that asks can name another page (`helps`). A finding of the
  Doctor gets its page from its code, in `src/parts/helps.ts`. Home and the Doctor share that table.
- A change that nothing takes back says so (`note`), under the plan and before the yes.
- A run that is long closes the dialog at the yes (`long`), and every page that calls `useRun(job)` sees it.
- Texts of mods, lists and files are only ever shown as text.

## The site

`site.html` is the page of the site and `src/site/main.ts` its entry. The build writes the data into the page as a block of
JSON, so nothing is loaded after it and no page has a state for that. `data.ts` has the types of the documents; `scripts/site.ts`
reads them and stops when one has another form. The guide is a part of that data: `scripts/markdown.ts` reads the Markdown at build
time, and `parts/MarkdownText.ts` draws its tree. It is our own reader of under 400 lines and not a package, because it has to know only what
our pages use, and it cannot put out HTML. The address of a page stands after the `#` (`route.ts`), so the pages that tally
writes keep their own addresses in the same folder. The pages use the tokens and some components of `src/ui/`; `site.css` adds
light colours, because the window of Raul is dark only.

The lint refuses HTML from a string and every way to ask for something in `src/site/`. The page also carries a content security
policy that names no other host.

## The flows

`flows/demo.flow.ts` does what [the page of the demo](../features/front-end-demo.md) promises, with the mouse and the keyboard in a
browser: it is the acceptance test of the front end. `flows/pages.flow.ts`, `more-pages.flow.ts` and `ways-back.flow.ts` do the same for each page that runs on the jobs; `flows/onDemo.ts` has what they share. `flows/look.flow.ts` opens every page and
tab at the least size of the window, at a usual one and at a large one, where nothing may be cut off, and measures whether each text can be read on what is behind it.
`flows/site.flow.ts` opens the pages of the site with made-up data. After each flow it also checks that the page logged no error and asked no
other host for anything. `pnpm flows` runs them on what `pnpm build` made, in under a minute; `pnpm verify` does not.

The browser is a Firefox that is on the machine already, started without a window. `flows/browser.ts` drives it through WebDriver
BiDi, a standard that Firefox speaks itself, over the WebSocket of Node. So there is no package for it and no download. Set
`FIREFOX` to the path of another Firefox. With `FLOWS_PICTURES=<folder>` the flows keep a picture of each page there, of made-up data
only.

A flow finds a control by its words. Where the words change with the state, the control has a `data-test`, and only then.

## Rules that hold

- A component draws what the state holds and runs actions with `data-act` and `data-arg`. It does not call the desktop shell.
- A page reaches Raul through `src/service` only. The lint refuses a page that imports the mock, `bridge.ts` or the desktop shell, or that calls `fetch`.
- Made-up state comes from `src/made-up.ts`, so the import shows what is not real yet. A page stops importing it when its jobs exist.
- The package holds no game art, no picture made from game data and no screenshot. Icons are drawn in code; the UI font is named, not bundled.
- The package is self-contained: nothing outside `apps/raul-ui/` is read by a build or a check, but for the data and the guide of the real site (`pnpm build:site`). That is why it holds a copy of what `raul schema` prints.

## Commands

In `apps/raul-ui/`, with pnpm (the lock file is `pnpm-lock.yaml`). `mise.toml` in that folder pins node and pnpm; `mise install node pnpm` there installs them, and `cargo xtask dev setup` does not, because nobody else needs them. With a Node of your own, take 22.18 or later: Node runs the scripts, which are TypeScript, itself.

```
pnpm install --frozen-lockfile
pnpm dev          # the demo on a local server, drawn again after each change
pnpm build        # vue-tsc, then the demo, judge and gallery builds and the site with made-up data into dist/
pnpm build:desktop   # the page of the window into dist/desktop/, which apps/raul-desktop needs to be built
pnpm dev:site     # the site with made-up data on a local server
SITE_DATA=<folder> pnpm build:site   # the real site into dist/site/, from what tally and `cargo xtask site-data` wrote
pnpm check        # the component rules, and that the types fit the job descriptions
pnpm types        # write the types again from the job descriptions
pnpm test         # the unit tests
pnpm flows        # the flows in a browser, after pnpm build
pnpm lint         # eslint; pnpm lint:css for the styles; pnpm verify runs them all
```

`pnpm build` writes `dist/index.html` (the demo), `dist/judge/judge.html` and `dist/gallery/gallery.html`, each one file, the folder `dist/site-example/`, which needs a web server, and the folder `dist/desktop/`, which runs only in the window. For one of them, run `pnpm exec vite build --mode demo`, `judge`, `gallery`, `site-example` or `desktop`; without a mode nothing is built.

## Known limits

- Side by side, Benchmarks and Stability are a design only: no job answers them. They read the invented state of `made-up.ts`, their buttons do nothing, and [the window](../features/desktop-window.md) leaves them out.
- A file is typed: only a folder can be chosen in the dialog of the system.
- The [catalogue](../testing.md#feature-catalogues) of the window (`catalogue/raul/gui/`) names the flow that shows each item, and fails when that flow is gone. It cannot count a flow as a test, because tally reads marks and results of Rust tests only.
