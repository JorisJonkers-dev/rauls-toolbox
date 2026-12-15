# 0030: SHA-256 for the plan digest and for install manifests

- Status: Accepted
- Date: 2026-12-13
- Plan: sections 7, 8.3, 8.5

## Context

`nvplay-contract` computes the LaunchPlan digest with a hand-written FNV-1a 64. That hash is
not cryptographic. The plan digest is part of the co-op handshake (both sides prove the same
mod set) and ties saves and ownership records to a plan; a 64-bit non-cryptographic hash can be
made to collide on purpose. Install manifests need real digests too. Facts ([research note](../research/technical-decisions-2026-12-13.md), section 3):

- `sha2` 0.11.3 was published on 2026-11-30, 13 days before this ADR, so it passes the 7-day
  cooldown. Licence MIT OR Apache-2.0.
- `sha1` 0.11.0 and `md-5` 0.11.0 (both 2026-03-27) come from the same project and use the
  same `digest` 0.11 traits. Steam depot manifests use SHA-1 and GOG installers MD5, as the
  plan's store sections describe.
- `blake3` 1.8.9 (2026-12-01) also passes; its licence is CC0-1.0 OR Apache-2.0 (with or
  without the LLVM exception).

## Decision

- The plan digest and our own manifests use SHA-256 from `sha2` `0.11`. The text form is
  `sha256:<64 hex>`.
- The digest text always names its algorithm. `verify` refuses an algorithm it does not know.
- `sha1` and `md-5` enter only with the store crates, to check what the stores publish. They
  are never used for a digest this project defines.
- The hand-written FNV-1a is removed from `nvplay-contract` in the change that adds `sha2`.
  That change is a `deps` pull request and bumps the schema version of the plan.

## Consequences

- One hash family (RustCrypto) with one trait, so store checks and our digests share code.
- SHA-256 can be checked with tools every OS ships, which helps support and bug reports.
- Hashing a whole install is slower than with BLAKE3. Store manifests fix the algorithm for
  that case anyway.

## Alternatives considered

- BLAKE3: faster, but a second family next to the SHA-1 and MD5 the stores force on us, and
  not checkable with stock OS tools.
- Keep FNV-1a for the plan and add SHA-256 only for manifests: leaves the co-op handshake on a
  hash that can be forged.

## What would reopen this

A measured start-up cost: if hashing the plan inputs or the file index takes more than 100 ms
on the reference machine, measure BLAKE3 for that one digest.
