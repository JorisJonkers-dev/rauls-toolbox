# nvengine-modsdk

The interface between the engine and code mods: `wit/mod.wit`, its version, and (later) the
helpers a mod author uses on the guest side.

## Licence rule

This crate and the interface are **GPL-3.0-only**. A code mod built with them must be
distributed under a licence compatible with GPL-3.0 (decision 26 in `docs/PLAN.md`). The host
refuses a mod whose manifest states another licence.

## State

The interface functions are synthetic examples: one host function (`log`) and one guest
function (`on-load`). They prove the mechanism. They are not the final interface.

## Versioning

`INTERFACE_VERSION` and the `package` line of the WIT file state the same version; a test
compares them.

- Adding a function is a minor change. A host accepts a mod built for the same major version
  and the same or an older minor version.
- Removing or changing a function is a major change.
- While the major version is 0, the minor version must match exactly.

## Publishing

This is the one crate that will be published. It stays `publish = false` until the engine has
its final name.

How to change the interface: [docs/extension-points.md](../../../docs/extension-points.md).
