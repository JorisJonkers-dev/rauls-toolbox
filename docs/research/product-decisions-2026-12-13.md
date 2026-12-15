# Product, lab, legal-process and setup decisions, 2026-12-13

The owner asked that every open decision be closed by investigation before the repository is
created. A first note covers the technical rows
([technical-decisions-2026-12-13.md](technical-decisions-2026-12-13.md)). This note covers the
rest. Each section gives the evidence, the decision, and what would reopen it.

Decisions that pass the test for an ADR have one: 0040 to 0043.

## Owner answers recorded today

These were asked and answered on 2026-12-13. They are decided, not proposed.

| Question | Answer | Where |
| --- | --- | --- |
| Static analysis | Last resort, one approved request per question | [ADR 0027](../adr/0027-documentation-and-observation-before-analysis.md) as written |
| The owner's own exposure (rule 11) | Per system. Where the owner saw translated or decompiled code for a system, the owner reviews and others write. | Rule 11, research method |
| Does exposure expire | Never | Rule 11 |
| Order of harness and analysis workspace | The capture harness and the observation loop come first | Section 20, phases 10 and 11 swap |
| Local build cache | mbx | Decision 39 |
| Claims | Required for everyone | [ADR 0024](../adr/0024-everyone-claims-a-task.md) |

## 1. Offline period of the ownership record

Evidence:

- Valve has said that Steam's offline mode is meant to work without a time limit, once the
  account has signed in on that machine and each game has been started once. Users report cases
  where it stopped after about two weeks; Valve called those faults.
- GOG sells this game without DRM. Its installers and the installed game check nothing.
- Open engines that need the player's data files (for example for Morrowind, or the classic
  adventure engines) check no ownership at all.

So every comparable program is more lenient than a 30-day period. The check here exists to show
intent and stop casual copying (section 7). A short period would punish honest players and stop
nobody who rebuilds the engine without the check.

Decision:

- The record is valid **30 days** from the last successful check.
- When the engine or Raul starts and a network is there, Raul refreshes the record silently if
  it is older than 7 days. The stored session token is used; the player is asked to sign in
  only when the token no longer works.
- From 7 days before the end, Raul shows a plain notice with the date.
- After the end, the engine starts to the ownership screen. Saves and settings are untouched.
- The record stores the latest time it has seen. A system clock set earlier than that does not
  extend the period.
- The period is one constant in `nvplay-ownership`. It is not a player setting.
- The GPL caveat of section 7 stays: anyone may remove the check from their own build.

Reopens if: a store changes how licences can be read, or the legal review asks for another
period.

## 2. Features of the old toolbox

The list is [../acceptance/old-toolbox-features.md](../acceptance/old-toolbox-features.md).

Decision: everything is kept or reshaped except five groups. Dropped: starting a game through a
compatibility layer; submodules with a pin file; the second workspace for the GUI; pictures and
status pages committed by a bot; game screenshots in documentation.

Evidence for the compatibility layer: the old repository already decided that the toolbox never
starts the game through Proton, Wine or CrossOver (its ADR-0006, 2026-11-16). The flags
`--via-proton` and `--proton` and a `proton` field in the launch plan are still in its code.
They are leftovers and are not rebuilt.

The owner confirms the drop list (question 3 below). Until then the list stands as the default.

## 3. The original game on Linux and macOS

Decision: `raul-engine-original` is Windows only. Raul offers no path through Wine or Proton,
supported or not.

Reasons: decision 10 says players never need a compatibility layer; an "unsupported" path still
produces bug reports and code that must be kept; and the original game is a fallback for
Windows players who need a DLL mod as it is ([ADR 0042](../adr/0042-no-windows-plugin-loading-in-the-engine.md)).

Observation by developers is separate. It follows
[ADR 0040](../adr/0040-oracle-classes-for-original-game-capture.md) and is lab tooling.

## 4. Freezing and archiving the old repositories

State on 2026-12-13, read with `gh`:

| Repository | Open pull requests | Latest release | Last push |
| --- | --- | --- | --- |
| rauls-trusty-toolbox | 5 | v0.12.0, 2026-12-13 | 2026-12-13 |
| nvmod-rs | 3 | v0.22.1, 2026-12-01 | 2026-12-13 |
| loot-rs | 0 | v0.12.0, 2026-12-13 | 2026-12-13 |
| lodwright-rs | 0 | v0.23.0, 2026-12-13 | 2026-12-13 |
| ttwright-rs | 1 | v0.7.0, 2026-12-13 | 2026-12-13 |
| tally | 1 | v0.8.0, 2026-11-25 | 2026-12-10 |

All six were released or pushed within days. They are in active use, so a freeze today would
stop real work. Seeding copies each repository at one commit, so work merged there after that
commit has to be carried over by hand.

Recommendation: a freeze is per repository and happens at its seed, not on one date for all.
The owner chose otherwise on 2026-12-13: no freeze (plan decision 60). The freeze gate below is
kept as a record; only the archive gate applies.

**Freeze gate for one repository.** All must hold:

1. it has no open pull request: each is merged or closed with a note;
2. its last release is cut, and `main` is at that release's commit;
3. the pull request that seeds it into the new repository is ready, and its ledger entries name
   that commit;
4. its README has a first line that points to the new repository.

Freezing means: the README note, branch protection that refuses pushes to `main`, and issues
left open for reference. It is not archiving.

**Order.** It follows the dependency order of the seeds:

1. tally (the catalogues need it first; it moves to `tools/tally`);
2. loot-rs and lodwright-rs (no open pull requests today);
3. ttwright-rs;
4. nvmod-rs;
5. rauls-trusty-toolbox last, since it is the umbrella and holds the others as submodules.

**Archive gate for one repository.** All must hold:

1. every item of its catalogue in the new repository is covered by a tagged test, or is on the
   drop list;
2. a release of the new Raul that contains its functions has been out for 30 days;
3. its open issues are moved to the new repository or closed with a note;
4. the owner says so.

Existing versions on crates.io stay. No new ones are published.

Until a repository is frozen, bug fixes may still land there. A fix made there after its seed
commit is ported by a normal Task with a ledger entry.

## 5. Where original-game capture runs

Decision and evidence: [ADR 0040](../adr/0040-oracle-classes-for-original-game-capture.md).

Summary: captures carry a class. Class A is Windows on x86-64 hardware with a real GPU and may
prove values and timings. Class B is every other way to run the unmodified game and may prove
values of game logic only, after a cross-check against class A. The owner's home cluster has
three x86-64 machines with GPUs, so a class A machine needs no purchase, only a Windows
installation on one of them. Which machine, and whether as dual boot or as a virtual machine
with the GPU passed through, is the owner's choice (question 1 below).

Not verified: that Windows runs in a virtual machine with GPU passthrough on those machines;
that the game and the script extender run in Windows on Arm on the Mac.

## 6. What a parity diff may show

Under the research method a capture holds numbers, flags, ids, orderings and timings, never
text. The earlier default hid all oracle values from agents. That no longer fits: a value that
sits in a published observation is already in the repository.

Two risks remain. A diff that prints every oracle value lets an agent fit code to the numbers
instead of to the rule. And some oracle values are game content, not behaviour: a table of item
statistics read back from the running game is the same data as in the player's files.

Decision:

| Scenario kind | An agent sees |
| --- | --- |
| Hidden holdout | Pass or fail, and the count. Nothing else. |
| Ordinary scenario, value recorded in an observation with status `done` | The oracle value, the candidate value and the difference |
| Ordinary scenario, value only in a private recording | The candidate value, the difference and the score. The oracle value appears only after an observation records it. |
| Any value that restates content of the game's data files in bulk (more than a handful of records of one type) | Never shown and never recorded. The scenario compares hashes or counts. |

At least one scenario in five per system is a hidden holdout.

## 7. Runners, the game copy and the cache bucket

Decision and evidence: [ADR 0041](../adr/0041-self-hosted-runners-never-run-pull-request-code.md).

Default topology, with no purchase:

| Work | Runs on |
| --- | --- |
| Every pull request and merge-queue job, all three operating systems, the i686 plugin build | GitHub-hosted runners |
| T3 (our engine on real game data), nightly | The capture machine as an ephemeral `game-data` runner, once it exists. Until then: by hand on the owner's laptop with `cargo nextest run --profile game-data`. |
| T4 (GPU, golden comparisons kept on the machine) | The same machine, label `gpu-vulkan` or `gpu-dx12`; the laptop for Metal, by hand |
| Original-game capture | The class A machine, never as a CI job triggered by a push |
| Reports and Pages | GitHub-hosted |

The home cluster holds no game copy. No lane is scheduled until its runner is registered; the
nightly workflow skips a lane whose repository variable is unset.

Exact repository settings are in [../publication-checklist.md](../publication-checklist.md).

## 8. Mods that ship a DLL

Decision and reasons: [ADR 0042](../adr/0042-no-windows-plugin-loading-in-the-engine.md). No
DLL is loaded or interpreted. Documented extender functions are implemented natively; the rest
is engine settings or code mods with the author's permission. The fork's plugin interpreter was
not read and is not continued.

Follow-up Task for phase 7: build the demand list of DLL plugins from the most-used mod lists,
with a verdict per plugin.

## 9. The legal review

Proposed gate: [ADR 0043](../adr/0043-the-repository-may-be-public-before-the-legal-review.md).
The repository may be public before the review. Four things wait for it: the first binary
release, the first version that downloads game files or signs in to a store, the first approved
analysis request, and the first published observation made through a script extender plugin.
The owner confirms (question 2 below).

## 10. Readiness to publish

[../publication-checklist.md](../publication-checklist.md).

## 11. Other points found open

| Point | Outcome |
| --- | --- |
| How far fnv-coop has diverged from nv-rs | Not a setup decision. It is measured by the upstream scan when the first co-op piece is proposed for porting. Closed as "at port time". |
| Zword on a 32-bit executable | Stays untested on purpose; it matters only after an approved analysis request. Closed as moot until then. |
| Action inputs, ruleset field names, Renovate presets, the claim bot in a race | Cannot be proven without the repository. Moved to the checklist, section "right after the first push". |
| tally's command line in `pages.yml` | Settled when tally moves in (freeze order, step 1). The Pages steps stay skipped until then. |
| Agent workflows for scout, reviewer and steward (phase 4, step 4) | Need the published repository and model credentials. Default: not enabled at publication. The owner enables each one by a repository variable. |
| Load control for parallel local builds (phase 5, step 4) | Waits for tests that need it. Trigger: the first GPU test, or three worktrees that make the machine unusable. |
| The plan digest uses a non-cryptographic hash today | Decided by the technical note (SHA-256). The code change is a dependency Task before publication. |
| `raul-analysis` private repository | Created only in the new phase 11. Not part of publication. |
| The "19 GUI pages" in the plan against ten page modules found | A fact to count in phase 7. See the acceptance list. |
| Whether `ExtraToast` is the right owner login in `CODEOWNERS` | It is the login `gh` reports for the owner today. Confirmed again on the checklist before the first push. |

## Questions only the owner can answer

1. **Capture machine.** (a) Windows on one of the home x86-64 machines with a GPU, as dual boot
   or as a virtual machine with the GPU passed through: recommended, class A, no purchase.
   (b) Windows on Arm in a virtual machine on the Mac: class B only, needs a paid licence,
   unverified. (c) A rented Windows machine with a GPU: class A, paid by the hour, the game
   copy sits on a rented disk. (d) Buy a small x86 computer.
2. **Legal review gate.** (a) Repository public before the review; binaries, store sign-in,
   analysis and plugin-based observation wait for it: recommended. (b) Nothing public before
   the review. (c) Review only before the first engine release.
3. **Drop list.** (a) Accept the five dropped groups in the acceptance list: recommended.
   (b) Keep an unsupported Wine path for the original game on Linux and macOS. (c) Mark other
   groups to drop.
4. **Freeze rule.** (a) Per repository at its seed, by the gate in section 4, in the order
   given: recommended. (b) One date for all six. (c) No freeze; port changes as they come.

The engine's name is also the owner's; the technical note prepares it.

## Sources

- GitHub Docs, "Secure use reference" and "Self-hosted runners reference", read 2026-12-13:
  <https://docs.github.com/en/actions/reference/security/secure-use>,
  <https://docs.github.com/en/actions/reference/runners/self-hosted-runners>
- Valve's statement on offline mode, as reported:
  <https://pcgamer.com/steam-client-should-allow-you-to-run-in-offline-mode-for-as-long-as-you-like-say-valve>;
  Steam Support, offline mode:
  <https://help.steampowered.com/en/faqs/view/0E18-319B-E34B-B2C8>
- Parallels, Windows 11 on Apple silicon and its limits:
  <https://www.parallels.com/en/windows-11-arm-apple-m-series/>,
  <https://kb.parallels.com/en/129497?language=en>; user reports about this game there:
  <https://forum.parallels.com/threads/elder-scrolls-iv-and-fallout-new-vegas.363663/>
- The old repositories, read locally and with `gh` on 2026-12-13.
