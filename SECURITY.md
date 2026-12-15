# Security

## Reporting a vulnerability

Use GitHub's private vulnerability reporting on this repository (Security, then "Report a
vulnerability"). Do not open a public issue for a vulnerability.

Include what you found, how to reproduce it, and which version or commit you used. You get an
answer within seven days.

## What counts

Raul and the engine read files that players download from strangers: plugins, archives, meshes,
saves, mod installers and code mods. A crafted file that makes either program crash, read or
write outside its folders, or run code is a vulnerability. So is anything that leaks a store
session token, or a way for a code mod to leave its sandbox.

Getting around the ownership check in your own build is not a vulnerability. The engine is
GPL-3.0 software and [LEGAL.md](LEGAL.md) says what the check can and cannot do.

## Supported versions

Until the first release, only `main`.
