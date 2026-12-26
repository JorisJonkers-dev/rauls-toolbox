# raul-store

Signing in to a store that sold the game, and the record of what the account owns.

- `Desk` signs in, checks again and signs out. It keeps the session through a `nvbase_keys::KeyStore` and writes the document of `nvplay-ownership`.
- `GameStore` is the seam: `raul-store-steam` and `raul-store-gog` implement it, and `raul-store-testkit` has the made-up one of the tests.
- `Player` is whoever signs in: a terminal, a window or a test. All time that passes in a sign-in passes there.
- `Private` is text that never shows itself: a name, a password, a code, an account number.
- `Records` and `folder_id` are the two things here that touch the disk, in `src/disk.rs`. How the document and a copy of the game are read is in [nvplay-ownership](../nvplay-ownership), because the engine reads them too.

The steps of a player, what is kept and what can go wrong are in [docs/design/sign-in.md](../../docs/design/sign-in.md).
