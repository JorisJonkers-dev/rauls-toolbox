# 0029: kira is the audio library of the engine

- Status: Accepted
- Date: 2026-12-13
- Plan: section 6 (audio row)

## Context

The plan left the audio library to "the first audio spike": Bevy's audio or kira. The facts
needed are documented, so the choice does not need a spike ([research note](../research/technical-decisions-2026-12-13.md), section 2):

- `bevy_audio` 0.20.1 is built on rodio `^0.22`. rodio's newest release is 0.23.0.
- kira 0.12.6 (2026-10-28, MIT OR Apache-2.0) documents: listeners and spatial sub-tracks
  with distance falloff; a mixer of tracks with effects (reverb, filter, compressor), with
  effect settings driven by listener distance; tweens; clocks for timed playback; streaming
  and static sounds. Its default features decode ogg/vorbis, mp3, flac and wav through
  symphonia.
- The game ships sound as `.ogg` and `.wav` (rule 1 of `LEGAL.md` lists them). Whether it also
  uses mp3 for music was not verified here; kira decodes all three by default.
- The plan notes that ByroRedux uses kira and NVForever uses rodio.

## Decision

`nvengine-audio` uses kira 0.12 directly. Bevy's `bevy_audio` feature stays off.

- kira is wrapped inside `nvengine-audio`; no other crate names it. Sound decisions (what
  plays, where, how loud) come from `nvsim` as data and stay testable without a sound device.
- `bevy_kira_audio` is not used: the engine needs its own mapping from game sound records to
  tracks, and the plugin would add a second version constraint between Bevy and kira.
- Tests use kira's mock backend or no backend; no test needs a sound device.

## Consequences

- One more dependency family (kira, cpal, symphonia) in the engine lock only.
- Reverb zones, per-category volume (a mixer track per category) and interior and exterior
  filtering are library features, not ours to write.
- Ports from NVForever's rodio-based audio are adapted, not taken as they are.

## Alternatives considered

- `bevy_audio` (rodio): already in Bevy, but its mixer and effect model is thin, and it trails
  rodio by a release.
- rodio directly: simple playback, no track mixer with distance-driven effects.
- `bevy_kira_audio`: convenient, but couples two upgrade schedules.

## What would reopen this

kira going unmaintained (no release for a year), or a platform the engine targets that
kira's backend cannot open.
