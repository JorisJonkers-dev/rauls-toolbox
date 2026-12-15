# ttwright-media

The media work of a TTW and MPI install: audio decoding, resampling and encoding (Ogg, WAV, MP3), the asset
operations (copy, new, patch, audio), VCDIFF patching, archive staging, the memory monitor and the log files.

Part of [ttwright-rs](https://github.com/JorisJonkers-dev/ttwright-rs), a Rust installer for Tale of Two Wastelands and
other MPI packages, a rewrite of [SulfurNitride/TTW_Linux_Installer](https://github.com/SulfurNitride/TTW_Linux_Installer).
The crates are released together with one version number, so use the same version of every `ttwright-*` crate you depend on.
You need your own copy of the games; no game files are included.

Role: `adapter`. It implements the `AssetMedia` seam that `ttwright-api` owns (`ttwright_media::Media`), and uses
`ttwright-store` for the archive cache. `ttwright-cli` wires it to the service.

The optional feature `ffmpeg-audio` adds an in-process FFmpeg audio backend (for benchmarking; it needs FFmpeg to
build) and the `bench_ffmpeg_lib_audio` example. The `bench_rust_audio` example runs the Rust audio code.

## Unsafe

This crate does not `#![forbid(unsafe_code)]`: two files use `unsafe`, each for a call the safe standard library
does not cover. The crate keeps `unsafe_op_in_unsafe_fn = "deny"`.

- `src/runtime/memory_monitor.rs`: `libc::sysconf(_SC_PAGESIZE)` reads the page size to turn the resident
  page count of `/proc` into bytes.
- `src/processing/audio.rs`: `MaybeUninit::assume_init` on the bytes the MP3 encoder reports it wrote,
  because `mp3lame-encoder` fills an uninitialised output buffer.

## Tests

The end-to-end install tests (`tests/install.rs`, `tests/api.rs`) and the audio checks of the preflight
(`tests/preflight.rs`) run here, because they need this crate's implementation of the seam.

GPL-3.0-only.
