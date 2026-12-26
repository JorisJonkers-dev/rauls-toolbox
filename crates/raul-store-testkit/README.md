# raul-store-testkit

A made-up store and a made-up player who signs in to it, for tests.

The store lets everybody in who knows its made-up password, so it must not be in a program that somebody plays with. `cargo xtask deps` refuses it there, because its role is `testkit`.
