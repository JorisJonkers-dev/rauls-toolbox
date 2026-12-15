# nvbase-keys

Where a secret key is kept, behind one trait, so that a custom store can be passed.

- `Secret`: a key that is safe to put in a header; it never prints itself.
- `KeyStore`: get, set, clear. Implemented by `FileStore` (a private file, written through `nvbase-files`),
  `EnvStore` (read-only, from a value the caller read), `CachedStore` (asks the inner store once) and `MemoryStore`
  (the in-memory fake).
- `Chain`: stores tried in order, each with a label and a rule for what an error in it means. The first key found
  wins and comes back with its label.

The OS key chain (Keychain, Credential Manager) binds an outside system and stays in the app that uses it, behind
`KeyStore`. No game knowledge. The crate changes rarely.
