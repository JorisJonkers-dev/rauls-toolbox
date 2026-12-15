# 0050: Extender plugin DLLs run in a sandboxed host

- Status: Accepted (the layer and its limits); the choice of x86 emulator and the Windows
  shim are settled by a spike
- Date: 2026-12-14
- Plan: sections 8.6 and 8.8; decision 67
- Supersedes: "No DLLs are loaded" in plan 8.8 and point 7 of plan 8.6 (DLLs in mod folders
  are ignored)
- Related: [ADR 0048](0048-third-party-code.md),
  [ADR 0049](0049-no-fixed-limit-on-plugins-and-mods.md), [ADR 0041](0041-self-hosted-runners-never-run-pull-request-code.md)

## Context

Mods ship script extender plugins as DLLs: 32-bit Windows x86 code, loaded by xNVSE into the
original program. The plan said no DLL is ever loaded and every extender function is rebuilt
natively. The owner wants a DLL compatibility layer, so that a plugin nobody has rebuilt can
still be used.

A plugin DLL does up to three things:

- **A. It uses the plugin interface of xNVSE**: it registers script commands, exchanges
  messages, stores co-save data, asks for interfaces by number.
- **B. It patches or hooks the original program** at fixed addresses.
- **C. It reads or writes game objects through their memory layout**, at offsets of the
  original's classes.

The engine is native 64-bit code on three operating systems, with its own layout, and the
original program is not in memory. So B has nothing to patch. C would need an imitation of
the original's memory kept in step with the engine. Only A has a counterpart here.

## Decision

1. **A host process loads plugin DLLs** (`nvengine-dllhost`, a program of its own). The
   engine never maps a DLL into its own address space. The host:
   - loads the PE file and runs its x86 code: directly where the CPU and the system allow a
     32-bit process, through an emulator where they do not (Apple silicon, and 64-bit only
     systems);
   - gives the DLL the xNVSE plugin interface, rebuilt clean-room from its public
     documentation and from observation (ADR 0048: xNVSE states no licence);
   - gives it the small part of the Windows API such plugins use (memory, files inside its
     own folder, strings, time, module queries), taken from Wine where a function is ported
     (tier B) or written new;
   - bridges every registered command to the engine over a versioned protocol
     (`nvengine-dllhost-proto`, a contract crate), so a command of a DLL is one more row of
     the script function table.
2. **B and C are detected, not faked.** The host gives the DLL an address space in which the
   original program's image is absent. A write, a jump or a read aimed at the address range
   of the original program or of its heap objects is trapped, recorded with the address, and
   the access fails safely. Before a DLL runs for the first time, a static pass lists the
   addresses its code refers to. The result is a verdict per DLL:
   - **runs**: only A;
   - **runs in part**: A works, and named features that patch or read layouts do not;
   - **does not run**: it cannot start without B or C.
   `raul compat` and `raul doctor` show the verdict and, where one exists, the native rebuild
   or port that replaces the DLL.
3. **A native version always wins.** When the function table has a native row for a command
   (rebuilt or ported under ADR 0048), the DLL that offers the same command is not loaded.
   The DLL layer is the fallback for what nobody has built yet; plugins that many mods need
   (JIP LN, JohnnyGuitar, kNVSE, ShowOff, Tweaks, the menu plugin) are still rebuilt or
   ported, because most of what they do is B and C.
4. **Ids at this boundary are 32 bits, and only here.** A DLL knows the original's ids. The
   host keeps a table for the session: a `FormId` whose plugin is in the first 255 places
   passes as its low 32 bits; any other form gets a handle from a reserved prefix. This table
   exists in the host bridge only; the engine, scripts and native extender functions stay
   64-bit (ADR 0049). A DLL that stores ids in its co-save data gets them mapped the same way
   and written back as `FormKey`s.
5. **The DLL is untrusted code.** The host runs with the least the system gives: no network,
   no child processes, files only in the plugin's own folder, its settings and its co-save
   area, a memory and time budget, and the engine treats everything it sends as untrusted
   input. A crash or hang of the host costs the commands of that DLL, not the game.
6. **Off until chosen.** A profile lists the DLLs it allows; nothing is loaded because it
   lies in a mod folder. The launch plan carries the list and the digest of each file.
7. **Nothing of a DLL is published.** No DLL, no disassembly and no list of its addresses
   enters the repository, CI output or issues. Test DLLs are written here and built from
   source with the capture plugin's toolchain; verdicts for real DLLs are made on the
   player's or the owner's machine and published as the verdict and counts only. Reading a
   DLL to rebuild its features stays forbidden (ADR 0048, point 4): the static pass reports
   addresses to the user, and it is not a way to learn how a plugin works.

## What the owner's nv-rs fork already found

The fork loads plugin DLLs (its ADR-0018, read on 2026-12-14; only the record was read, not
its `plugin-host` code, which is partly made from xNVSE's source). It can do more than this
engine, because it keeps a model of the original's 32-bit memory and runs the game's
translated functions at their addresses, so calls into the game and reads by layout have
something to land on. That part cannot be taken over. These parts are, as ideas:

- **A native version always wins, and loading is off until allowed per plugin** (points 3
  and 6 above).
- **Preflight, once per file.** Raul examines a DLL when a mod is installed or a profile
  starts: it decodes the reachable code, resolves every import, runs the two entry points
  against a recording host, and stores the verdict by the file's SHA-256 and the engine
  version. Point 2 above follows this.
- **A plugin that fails never stops the game.** Every call runs under a guard with an
  instruction budget; a failure marks the plugin failed, removes its commands, gives back
  anything it had registered, and writes one log line that names the plugin, the call and
  what it wanted.
- **Plugin code runs on one thread.** A call from another thread is handed to that thread
  and waits; the host keeps one CPU state.
- **An own x86 interpreter is enough to start.** The fork measured its three largest
  plugins: 457,269 instructions, 327 distinct mnemonics, 99% within about 120 (integer,
  SSE and SSE2, a little x87). An interpreter written here has no licence question and is
  the first candidate for the spike; its estimate there was 20,000 to 30,000 lines with the
  PE mapper, the shims and the interface tables.
- **The Windows and C++ runtime surface is known in size.** Over 47 plugin DLLs: 565
  distinct imports, 212 of them from kernel32; 14 link `msvcp140`, 26 the UCRT and
  `vcruntime140`, 13 link the runtime statically. The fork ended at its own subset of the
  C++ library instead of loading Microsoft's.
- **What to expect.** Of those 47, the fork judged about 20 loadable in its engine, and all
  of them also call functions of the game at fixed addresses; about 11 only patch; about 11
  need a real Direct3D 9 device; 4 replace the allocator, the timer or crash handling. So
  here, where the game's functions are not at those addresses, few well-known plugins will
  get the verdict "runs" from the plugin interface alone.

That last point decides how useful the layer is. A later step can widen it without a memory
mirror: **a call bridge**. A call from a DLL to an address of the original program is
trapped (point 2). Where that address is a function whose purpose and arguments are publicly
documented, the host can answer it with the engine's own function. Each such address is a
row with its public source, under the rules of ADR 0048; a row is never derived by reading
the original program. Whether this is worth building is decided from the spike's counts.

## Consequences

- A plugin that only adds script commands through the interface can work without anyone
  rebuilding it.
- Most well-known plugins will get "runs in part" or "does not run". The layer does not
  replace the rebuilds and ports of ADR 0048; it gives an honest answer per DLL.
- One more program, one protocol, an x86 execution path and a Windows shim: a large piece
  of work, and a second attack surface, kept out of the engine process.
- Calls into a DLL cross a process boundary and, on some machines, an emulator. Commands
  called every frame will be slow; the verdict says so when it measures it.
- The xNVSE plugin interface becomes a compatibility contract that must be specified from
  public documentation: versions, interface numbers, structures passed to plugins.
- A memory mirror for C stays possible later for named structures, each from public
  documentation or observation, behind its own decision.

## Open, settled by the spike

- Which x86 execution path per platform: an interpreter written here first; an existing
  emulator only with a licence that fits GPL-3.0-only (one that is GPL-2.0-only does not).
  Its speed.
- Whether the call bridge above is worth building, from the counts below.
- How large the Windows shim must be for a sample of interface-only plugins.
- Of a sample of popular plugin DLLs measured on the owner's machine: how many are A only,
  how many patch, how many read layouts. Published as counts.

## Alternatives considered

- **No DLLs at all** (the plan until now): simplest and safest; every plugin waits for a
  rebuild.
- **A memory mirror of game objects for C**: covers more plugins; needs the original's
  layouts kept in step every frame, each layout sourced cleanly. Left for a later decision.
- **Load the original program's image and run DLLs against it**: makes B work, and needs
  the original program in the player's process, which is the hosted mode this project left
  behind, on Windows-only code.
