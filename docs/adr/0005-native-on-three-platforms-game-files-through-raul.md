# 0005: Native on Windows, macOS and Linux; Raul gets the game files

- Status: Accepted
- Date: 2026-12-13
- Plan: decision 10; section 6

## Context

Fallout: New Vegas ships for Windows only. Players on macOS and Linux run it through Proton,
Wine or CrossOver. Earlier drafts had a "hosted mode" that ran inside the player's original
executable, which needs such a layer outside Windows.

## Decision

Raul and the engine build and run natively on Windows, macOS and Linux. Players never need
Proton, Wine or CrossOver. The original game's executable is never needed to play; only its
data files are.

Raul gets the data files, in this order: find an existing install; download from Steam with
steamroom as a library; download through SteamCMD as the fallback; download from GOG through
lgogdownloader or GOG's API, unpacked with innoextract. The player signs in with their own
account. Raul never stores passwords, keeps session tokens in the OS keychain, verifies files
against depot manifests or installer checksums, never writes into an existing install, and
never uploads or shares game files.

Observation of the original game is for developers only and needs Windows.

## Consequences

- One renderer on wgpu with three backends. Every platform-sensitive crate is tested on all
  three systems.
- The fallback "run this profile on the original game" exists on Windows only. Mods that need
  DLL plugins or graphics injectors have no fallback on macOS and Linux. That gap against
  decision 5 is an open decision.
- `raul-engine-original` is Windows only by default.
- steamroom is young (version 0.2), so SteamCMD stays until steamroom has proven itself.
- Where original-game capture runs, if the owner's machines do not run Windows, is open.

## Alternatives considered

- **Hosted mode** inside the player's `FalloutNV.exe`, with Proton on Linux. Rejected: it makes
  the original executable and a compatibility layer part of playing.
- **Windows first, other platforms later.** Rejected: platform assumptions are cheap to avoid
  from the start and expensive to remove.
