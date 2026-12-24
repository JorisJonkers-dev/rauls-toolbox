# 0042: The engine loads no Windows plugins

- Status: Accepted; partly superseded by [0050](0050-plugin-dlls-in-a-sandboxed-host.md): a player can let extender plugin DLLs run in a sandboxed host process, per Profile. The engine itself still loads no DLL, and native rows stay the first choice
- Date: 2026-12-13
- Plan: sections 8.6 and 8.8; decisions 5 and 17; decision 54

## Context

Many mods ship a DLL: a script extender plugin or a graphics injector. They are x86 Windows
code that patches the original program in memory at fixed addresses. The engine is a different
program on three operating systems and has none of those addresses. The owner's fork of a mixed
source holds an x86 plugin interpreter (`plugin-host`). It was not read for this decision.

## Decision

- The engine never loads, runs, emulates or interprets a DLL from a mod. DLLs in mod folders
  are ignored and reported (section 8.6).
- No x86 interpreter is built or ported. `plugin-host` is not continued here.
- What such mods offer is reached three ways, in this order:
  1. the extenders' documented script functions, implemented natively as rows of the function
     table (decision 17);
  2. engine settings and built-in features, for what a plugin fixes or tunes;
  3. a code mod on the sandboxed interface, written by the plugin's author or with the
     author's written permission (rule 9).
- Raul lists every DLL plugin in a profile with a verdict: covered natively, replaced by a
  setting, or not supported, with a link to the tracking issue.
- Graphics injectors are not supported. Their effects are engine render settings.
- Players who need a DLL mod as it is use the original game on Windows through
  `raul-engine-original`.

## Consequences

- "All old mods keep working" (decision 5) means data mods and scripts that use documented
  extender functions. A mod that is only a DLL works when its behaviour has been rebuilt.
  `README.md` and the compatibility page must say this plainly.
- A demand list is needed: which DLL plugins the most-used mod lists require. That list orders
  the native work.
- No code that patches a running copy of the game enters the engine, which also keeps the
  engine away from addresses and layouts of the original program.

## Alternatives considered

- An x86 interpreter with a fake copy of the original program's memory: every plugin expects
  the real layout, so this means reproducing the original program's internals. That is the
  opposite of a clean engine and would pull in knowledge the build side may not have.
- Loading DLLs on Windows only: a second, platform-only mod path that breaks on the first
  patched address.

Revisit only if all three hold: an extender publishes a stable plugin interface that does not
depend on addresses of the original program; its licence allows implementing it; and a scan
shows the interface can be met from documentation alone.
