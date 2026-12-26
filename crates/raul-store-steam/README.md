# raul-store-steam

Signs in to Steam and asks which games an account owns, behind the trait `GameStore` of [`raul-store`](../raul-store/).

| File | Holds |
| --- | --- |
| `src/service.rs` | One question to an interface of Steam over HTTPS, and what its answer means |
| `src/sign_in.rs` | The two ways to sign in: a QR code, or name and password with Steam Guard |
| `src/password.rs` | The password, encrypted with the key that Steam hands out |
| `src/base64.rs` | The two kinds of Base64 that this needs |
| `src/lib.rs` | A check without the player, the games of the account, and signing out |

The tests ask a made-up server on this machine, through the same `curl` program that a player's Raul uses. No test and nobody who wrote this has asked Steam itself. Why no library does this is in [docs/design/sign-in.md](../../docs/design/sign-in.md).
