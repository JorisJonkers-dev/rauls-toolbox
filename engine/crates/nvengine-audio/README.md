# nvengine-audio

What is heard, as plain data that a test can read, and kira behind the seam to what plays it.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#audio-and-video).

| Item | Is |
| --- | --- |
| `AudioPlugins` | The one plugin group of this crate |
| `SoundRequest` | One sound that somebody wants to hear: which file, where, how loud, in which group, how important, and whether it repeats |
| `Place` | Where it comes from: from everywhere, from a place, or from a placed reference |
| `Group`, `GroupRules` | Interface, films, music, voices and effects, and what each may do |
| `Falloff` | How a sound gets quieter with the distance. It is the only place that knows the rule. |
| `Sounds` | Resource: every sound that is not over. It decides which of them have a voice. |
| `Ear` | Resource: where the sounds are heard from |
| `VOLUME`, `GROUP_VOLUMES` | The volumes as settings, in percent |
| `SoundBackend`, `Speaker` | The seam to what plays the sounds, and the resource with the one that is switched on. There is none at first. |
| `SoundFiles` | The seam to the files, so that choosing the voices needs none |
| `SoundForms` | The sounds that the plugins describe, and the request for each |
| `LiveSound` | A sound that somebody makes while it plays, such as that of a film |
| `SoundSamples` | The samples of a sound file, for whoever makes one |
| `SoundSystems` | What this crate does in a frame, so that somebody can come after it |
| `SoundFile`, `SoundConverter` | A sound that was read, and what reads it for the loader of [nvengine-assets](../nvengine-assets) |

## From the simulation to the ear

In the stage `Present` of every frame, one after the other:

1. When another game begins, ends or is loaded, `Sounds::end_game` stops the sounds of the one before.
2. Every event of the frame that played a sound becomes one request. Each event is in one frame, so a sound is asked for once, however many ticks a frame has. One that repeats is not begun again from the same reference while it is on, so a script that plays it in every tick takes one voice.
3. The ear goes where the `CameraState` of [nvengine-render](../nvengine-render) is. In an app without a camera it stays where somebody put it.
4. `Sounds::hear` works out what is heard. A sound with a reference is where the entity of the reference is shown, and moves with it. A reference that went away in the same frame is heard where it was last.
5. The files for which there is no room are forgotten, and those that were missing are asked for.

Nothing goes back: no command is sent, and the simulation does not know what was heard.

## Which sounds are heard

In every frame, `Sounds::hear` does the following, and tells the backend only what is other than before:

1. A sound that came to its end is over. So is one whose place is gone, when it repeats. One that is heard once goes on where its place was.
2. The loudness of each sound at the `Ear` is worked out: its own, times what the distance leaves.
3. The voices are given out. Sounds of an earlier group go first, in a group the more important ones, of those the louder ones, and of those the older ones. A sound that has a voice counts as 1.5 times as loud, so that two that are alike do not take it from each other in every other frame.
4. What has a voice begins, or changes. The volumes of the player are in the loudness that the backend gets, and never decide who has a voice.

A sound that is heard once and gets no voice is over. One that repeats waits, and begins from its start when it has a voice again. It also waits when the device has no room for it at the moment. The same requests, places and ends give the same voices on every run, when the files are there at the same time.

| Limit | Is |
| --- | --- |
| Voices | 56 in all, and of these at most 8 for the interface, 2 for films, 4 for music, 8 for voices and 48 for effects |
| Sounds that repeat | 1024, heard or not. More are not taken, and the run log says so once. |
| Quietest sound that begins | A thousandth of its loudness, 60 decibels down |
| Waiting for the file | One second for a sound that has a place and is heard once. After that it would come too late. |

All of these are choices of this engine and say nothing about a game.

## A pause, a load and a new game

- **`Sounds::pause`** holds effects and voices where they are. Music and menus go on. What is asked for in between begins after the pause.
- **`Sounds::alone`** lets one group be heard and holds all others, the music too. A film does it. What is asked for once in between is not heard, because it would come too late.
- **`Sounds::end_game`** stops everything but the interface and films. A load, a new game and the end of a game all do this by themselves.

The engine has no pause yet, so nothing calls `Sounds::pause`. A save holds no sounds: what repeated before a load is silent after it, until something asks for it again.

## A lasting sound

Set `repeats` in the request. It plays until `Sounds::stop` gets the `VoiceId` that `Sounds::play` gave, until its place is gone, or until the game ends. It costs no voice while it is out of earshot.

## A sound that is made while it plays

`Sounds::play_live` takes a `LiveSound` in the place of a file. It is asked for its samples on a thread of its own, up to about half a second before they are heard. Where there are none yet it stands still, and none is lost.

`Sounds::position` says how far it got, so whoever shows pictures to it follows its clock. The device tells its position once for each piece that it plays, so the number goes in steps of some hundredths of a second, and what is heard at that moment is a little behind it. After its last sample such a sound is silent and goes on, until somebody stops it.

## Which file a sound is

A script names a sound record of a plugin. `SoundForms::read` reads these records when a game begins, like the simulation reads its forms: of several plugins the last one counts, and a record that makes no sense is left out and told. `SoundForms::request` makes the request for one of them. What is known of the record, and from which page, is in [specs/records/sound.md](../../../specs/records/sound.md); the layout is in [nvdata-records](../../../crates/nvdata-records).

| Of the record | Becomes |
| --- | --- |
| The file, below the folder `sound` | That file. When it is no file but a folder, one of the sound files that are straight in it, each as likely as the others and in the same row on every run |
| The two distances and the curve | The falloff, in metres |
| The static attenuation | How loud it is at its place |
| The priority | The importance |
| Loop | It repeats |
| 2D | It is heard everywhere, also when something makes it |
| Dialogue sound, menu sound | The group of the voices or of the interface, and without either that of the effects |

The rest is read and has no effect yet: the shift of the frequency, play at random with its chance, the random location, the start at a random position, the start and stop time, the first and the last sample of a loop, the envelopes, the radius without direction, the low-frequency channel, the number for reverb, "environment ignored" and "mute when submerged".

Much of this is a `[hypothesis]`: below which folder the file is, how a file of a folder is picked, what the curve and the sign of the attenuation mean, which priority wins, and which group a flag means. Each rule is in one place of `src/form.rs` or `src/falloff.rs`, with its claim next to it.

## Files

The files come from `nvengine-assets`, so the winning mod decides, and they are read on another thread. WAV with plain samples, Ogg Vorbis and MP3 are read, with one or two channels. The content decides how a file is read, because a name can be wrong.

- **A short sound** is decoded once and kept while there is room. **A long one** stays as it is in the file and is decoded while it plays, on a thread of its own.
- **A damaged file** is heard as far as it goes, with silence in the place of what cannot be read. What was not a sound at all, has nothing to hear in it or is over a limit costs that sound. The `AssetReport` and the run log name each such file once.
- **What a file states about its own length counts for nothing.** The length is counted when the file is read, and a sound never lasts longer.

| Limit | Is |
| --- | --- |
| Short sound | 524,288 samples, about 11 seconds at 48 kHz and 4 MiB |
| One file | 256 MiB and four hours |
| Samples per second | 1,000 to 192,000 |
| Files that nobody hears at the moment | 64 MiB and 2048 files. What was not asked for in the longest time goes first, and what a sound waits for stays. |

No real file has tested these numbers.

## The sound device

kira is in `src/output.rs`, `src/stream.rs` and `src/device.rs`, and no other crate names it ([ADR 0029](../../../docs/adr/0029-kira-for-engine-audio.md)). It mixes, changes the rate of a file to that of the device, and puts a sound to the left or the right. How loud a sound is comes from `Sounds`, so the distances of kira are off.

The device is behind the feature `device`, which is off: it needs the audio library of the system, on Linux ALSA with its headers and `pkg-config`. With it, `AudioPlugins` opens the device when the engine starts. A machine without one plays nothing, and the run log says so.

```text
cargo run -p nvengine-audio --features device --example beep
```

plays a quiet tone for two seconds. No check of CI builds with the feature.

## One more file format

1. Add its features to `kira` and `symphonia` in `Cargo.toml`. The two have to have the same.
2. Add its extension to `EXTENSIONS` in `src/file.rs`, and a line to `SoundFilesPlugin`.
3. Add it to `formats` in `src/tests/files.rs`, which tries short, long, cut and damaged files. The format has to count time in samples, because the length of a sound is counted without decoding it.

## One more group

Add it to `Group` and `Group::ALL`, at the place that says who goes first when there are too many sounds. Then the compiler asks for its line in `Group::rules` and its volume in `src/settings.rs`.

## What is still missing

- `nvengine-app` does not list `AudioPlugins`, and turns the feature `device` on nowhere. A program that does also reads the sound records with `SoundForms::read`, and needs the paths of the game files for it.
- A sound that a reference makes is heard only when the reference has an entity. Whatever is no placed reference has none.
- The fields of the record that have no effect yet are listed above.

## Tests

`src/recording.rs` holds `RecordingBackend`, which keeps what it is told in the place of playing it. It is compiled for the tests of this crate only. What kira makes of a sound is read from a device that is made up, and every file is a tone that code makes.
