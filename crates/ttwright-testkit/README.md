# ttwright-testkit

Synthetic fixtures for the tests of ttwright: MPI packages, manifests, game copies and archives, all generated in
code. No game data. It also generates the feature catalogue's ids (`catalogue/ttwright/`) in its build script.

Part of the ttwright tools, seeded from ttwright-rs. This crate forbids unsafe code.

GPL-3.0-only.

A whole fake install or a set that joins several families is built by [`nvdev-synth`](../nvdev-synth/README.md) on top of these helpers; see "Synthetic worlds" in `docs/testing.md`.
