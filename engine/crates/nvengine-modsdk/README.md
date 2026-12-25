# nvengine-modsdk

The interface between the engine and code mods: `wit/mod.wit`, its version, and (later) the
helpers a mod author uses on the guest side.

## Licence rule

This crate and the interface are **GPL-3.0-only**. A code mod built with them must be
distributed under a licence compatible with GPL-3.0 (decision 26 in `docs/PLAN.md`). The host
refuses a mod whose manifest states another licence.

## State

The interface has the shape that [code-mods.md](../../../docs/design/code-mods.md) decided:

- one function `call` for every row of the function table. A new row changes the table and never the
  interface. A row that reads is answered at once, one that writes gives a ticket;
- `log`, and functions that give the number behind a name;
- four functions of the mod: `on-events` with what happened, `on-hook` for a value inside a rule,
  `call-function` for its own rows, and `migrate` to bring its data to a new schema.

It is one sample package. It is split into one for each capability when the first real one is added.
No runtime is linked, so no mod can be built against it yet. The typed wrappers for the rows, made
from the table, come with the first runtime.

## Versioning

`INTERFACE_VERSION` and the `package` line of the WIT file state the same version; a test
compares them.

- Adding a function is a minor change. A host accepts a mod built for the same major version
  and the same or an older minor version.
- Removing or changing a function is a major change. So is a new case of a `variant` or a new field
  of a `record`, because a mod that was built before does not know it.
- While the major version is 0, the minor version must match exactly.

## Publishing

This is the one crate that will be published. It stays `publish = false` until the engine has
its final name.

How to change the interface: [docs/extension-points.md](../../../docs/extension-points.md).
