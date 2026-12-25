# 0052: Raul's desktop app is a Tauri shell around the front end the demo and the site share

- Status: Accepted. The amendment of 2026-12-25 settles what was left to a spike; packages and
  the Steam Deck are still open
- Date: 2026-12-14
- Plan: sections 6 (the row "Raul's GUI") and 8.3 (`raul-gui`, `raul-ui-model`,
  `raul-ui-service`); decision 68
- Supersedes: "Keep the current toolkit (egui/eframe)" in plan section 6, and the `wgpu`
  exemption for `raul-gui` in plan section 8.2 point 3
- Related: [ADR 0044](0044-every-crate-has-a-role.md), [ADR 0047](0047-flat-crates-folder.md)

## Context

The old toolbox has three things that show the same screens:

- an egui app (`raul-gui`), large, with picture snapshot tests and embedded fonts;
- a clickable design demo, which the old toolbox calls the golden standard of all design
  work, rewritten there as one Vue component set (`docs/design/demo-vue`: `ui`, `parts`,
  `dialogs`, `pages`, `setup`, a gallery and a judge mode), built with Vite into static files;
- a site for GitHub Pages (landing, download, tour, compare and bench pages) built by Python
  scripts, and a wiki of ten Markdown pages.

Every design change is made twice: once in the demo, once in egui. The owner finds the egui
app limiting, and the demo is where design moves fast. A toolkit that renders the demo's own
components removes the second copy.

## Decision

1. **One front end.** The Vue component set of the demo is the front end of Raul. It lives in
   one package and has three builds: the desktop app, the clickable demo with mock data, and
   the site.
2. **The desktop app is a Tauri shell.** A Rust crate of the `raul-` family, role `app`,
   hosts the system web view and exposes commands. It links `raul-ui-service` and the jobs
   behind it; it holds no logic of its own. The egui app is not ported as a whole.
3. **One service interface, two implementations.** The front end talks to one typed
   interface. In the desktop app it is backed by Tauri commands and channels (progress,
   cancel, outcome: the job shape of `nvbase-jobs`). In the demo and on the site it is backed
   by mock data in the browser. A page never calls the Tauri interface directly.
4. **Logic stays in Rust and stays testable without a window.** What the egui app holds that
   is not drawing (state machines, job orchestration, validation, text rules, routing,
   persistence) moves into `raul-ui-model` and `raul-ui-service` where it is not there
   already, piece by piece, each with its tests. Every action of the app remains a command
   of the command line first (plan 8.3).
5. **One site build.** The same package builds the GitHub Pages site: landing and download
   pages, the wiki rendered from Markdown kept in this repository, the tally progress pages
   linked in, and the live demo, which is the real component set with mock data. The Python
   build scripts of the old site are not carried.
6. **The demo stays the design standard.** Design changes are made in the components; the
   demo, the app and the site then show the same thing. The demo's flow checks are the
   acceptance tests of the front end and run in a browser without the desktop shell.
7. **Pictures.** The front end package carries no game art and no picture made from game
   data. Icons and fonts come in only with their licence recorded; screenshots for
   documentation are made by the flow checks, of mock data only.

## Left to a spike

- Where the Tauri crate sits. Tauri's own layout puts it in `src-tauri/` inside the front end
  package; this repository puts crates flat under `crates/` ([ADR 0047](0047-flat-crates-folder.md)).
  Candidate: the crate at `crates/raul-desktop/` with its configuration pointing at the built
  front end, and the front end at `apps/raul-ui/`.
- Whether the Tauri crate joins the root workspace or gets its own lock, as the engine has,
  measured by what it adds to a cold build of the command line.
- How Rust types reach TypeScript: generated bindings from the service types, or schemas from
  the `-contract` crates.
- The web view on Linux (WebKitGTK) for Steam Deck game mode and for packaging as AppImage.
- Node and package manager pins, and how the front end's checks join `cargo xtask check` and
  the affected-only pull request run.

## Consequences

- `raul-gui` and `raul-engine` of the old toolbox are not seeded. `raul-ui-model`,
  `raul-ui-service` and the logic named in point 4 are.
- The picture snapshot tests of the egui app do not come. Their intent is covered by the
  demo's flow checks and by the model tests.
- The repository gains a second language and tool chain (TypeScript, Node). Its checks,
  licences (`cargo deny` has no view of npm packages) and lock file need the same care as the
  Rust side: pinned versions, a licence check, no install scripts.
- Raul still never links the engine. The app starts engines as programs through
  `nvplay-contract`.

## Alternatives considered

- **Keep egui and port the app.** Keeps one language, but every design change is still made
  twice, and the snapshot pictures could not be carried (the guard refuses images).
- **A web app served by a local server and opened in the browser.** No shell to package, but
  no window of its own, no file dialogs, and a port open on the player's machine.
- **Electron.** Same front end, but it ships a browser with every install; Tauri uses the
  system web view and keeps the backend in Rust, where the rest of Raul is.

## Amendment of 2026-12-24: rules in jobs, screen state in the front end

Point 4 moved everything of the old window that is not drawing into `raul-ui-model` and
`raul-ui-service`, and point 2 had the desktop app link the second. Since then the job registry
([ADR 0056](0056-one-interface-raul.md)) came, with a runner that the window can use, and the demo and
the site run in a browser without Rust. The owner decided:

- A rule, a check or a change to files lives in a job, and is tested there without a window.
- The state of a screen, such as the step of a wizard or a selection, lives in the front end, in
  TypeScript, and is tested there. The demo, the site and the desktop app share it. A screen may
  hide or lock a step, but the job is what refuses a request.
- The desktop app links the registry's runner instead of `raul-ui-service`, area by area: until the
  jobs of an area exist, that area keeps using the old crate.
- `raul-ui-model` and `raul-ui-service` get no new code. As a job takes over what they do, that
  part is deleted; a rule that only they know moves into the job first. Both crates go at the end.

## Amendment of 2026-12-25: what the spike settled

The window exists as `raul-desktop` ([the feature page](../features/desktop-window.md)).

**Where it sits.** In `apps/raul-desktop/`, with its own workspace and lock file. This replaces, for
the window, the decision of [ADR 0010](0010-the-gui-joins-the-root-workspace.md) that the GUI joins
the root workspace. That ADR asked for a measurement first. Measured on 2026-12-25, on Linux, with
the profile `ci`; the times are the sum over all compiled units:

| | Packages in the root lock file | Packages that a cold build of `raul` compiles | Their compile time |
| --- | --- | --- | --- |
| The window has its own workspace | 468 | 340 | 1,082 s |
| The window is in the root workspace | 682 | 417 | 1,298 s |

The command line needs none of the 77 packages more. They come in through `workspace-hack`, which
gives every crate of a workspace the features that any of them needs. The larger reason is not in the
table: `cargo clippy --workspace` and `cargo nextest run --workspace` would need the libraries of the
web view on every Linux machine. A default member list does not help, because these commands
ask for the whole workspace.

The price is a third lock file, against the policy of
[ADR 0007](0007-one-monorepo-two-workspaces-one-lock-policy.md). A change of a dependency in `crates/`
that the window reaches also changes `apps/raul-desktop/Cargo.lock`. The table is about `raul`. A cold
build of the window itself is 491 packages and 1,538 s, and would not be shorter in the root workspace.

**Everything but a thin edge is without Tauri.** Tauri is behind the feature `window` of the package.
Without it, `cargo nextest run` in that folder builds and tests the library: the calls, the runs, what
closing means, the links, the size, the log. With it, the program has one more file, `src/main.rs`.
The window fills what the jobs need of the machine with the source file that the program `raul` uses
(`crates/raul/src/seams.rs`), so both take the same locks.

**How the front end reaches the jobs.** Through three commands and one channel: `describe`, `start`,
`cancel`, and the events of a run. A start says whether the job runs, is planned, or applies a plan that
the player has seen. The runner of `raul-jobs` checks every request as the command line does. A plan is applied only when
this window made it: it holds more than a request may, and its token is a digest that a page could work
out. The types
come from the schemas that `raul schema` prints. There is no npm package for the shell:
`src/service/desktop.ts` is the only file that reads the global that Tauri puts into the page.

**What the page may do.** Those three commands, by a capability file that lists them, and none of
the rights that Tauri ships. No plugin of Tauri is used. The content security policy allows scripts
and styles only as files of the program, and no other host. The window shows no other page: an
`http` or `https` address goes to the browser of the player, and any other opens nowhere. The
isolation pattern of Tauri is not used. It guards against a front end with many foreign packages
that may call commands with free paths. Ours has one package at run time, the three commands check
what they get, and the pattern needs a frame inside the page, which the policy forbids now.

**Closing.** The window asks its runs to stop at a safe point and waits for one that writes, however
long it takes. The way out is to close it again after ten seconds, which ends the program where it is; the
journal of the Instance then has what `raul instance undo` needs. A game that was started from the window
goes on at the first request, because stopping it would lose what the player did since the last save.

**Still open:** how the web view does in the game mode of the Steam Deck; an AppImage, which has to bring
WebKitGTK or need it; a try on Windows and macOS, where only the types were checked; the identifier
`dev.jorisjonkers.raul`, which has to be final before the first package.
