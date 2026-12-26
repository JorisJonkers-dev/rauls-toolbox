<!-- Request option note: one file per option, part of docs/components/lodwright/contracts.md (Request and manifest). -->

### A limit for the memory of the whole run

`limits.memory_cap_mib` (a whole number of MiB, at least 1; absent by default, tier 3, introduced in 0.24.0) is a limit for
the memory of the whole run:

```json
{ "limits": { "memory_cap_mib": 6000 } }
```

The run is refused with `memory_limit` before it writes anything when it needs more, and the message has the least that it
needs. Else each step gets as many threads as fit. `docs/components/lodwright/contracts.md`, "A limit for the memory of the
whole run", says what is counted and where it is a promise.

It changes no byte of the output, so it is in neither the request digest nor a block digest. Own design, catalogue row
`generate.memory.memory_cap_option`.
