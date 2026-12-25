# nvengine-testkit

What the tests of the engine share: a backend that hashes what is drawn.

Role: `testkit`. **Only tests and examples use it**, under `[dev-dependencies]`. `cargo xtask deps` refuses it under `[dependencies]` of any crate but a testkit or a support crate, so nothing that ships links it.

| Item | Is |
| --- | --- |
| `DigestBackend`, `Digests`, `made_up_sky` | A backend of [nvengine-render](../nvengine-render#a-test-of-what-is-drawn) that hashes a frame in the place of drawing it, and a sky to hash |

The unit tests in `src/` of [nvengine-render](../nvengine-render) and the crates below it cannot use it: this crate is built on them, so their types are other ones there. Their tests in `tests/` can.
