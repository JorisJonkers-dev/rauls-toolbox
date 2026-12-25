# nvengine-audio

What is heard, as plain data that a test can read, and the seam to what plays it. Nothing is played yet: no backend is there, and no crate asks for a sound.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#audio-and-video).

| Item | Is |
| --- | --- |
| `AudioPlugins` | The one plugin group of this crate |
| `SoundRequest` | One sound that somebody wants to hear: which file, where, how loud, in which group, how important, and whether it repeats |
| `Place` | Where it comes from: from everywhere, from a place, or from a placed reference |
| `Group`, `GroupRules` | Interface, music, voices and effects, and what each may do |
| `Falloff` | How a sound gets quieter with the distance. It is the only place that knows the rule. |
| `Sounds` | Resource: every sound that is not over. It decides which of them have a voice. |
| `Ear` | Resource: where the sounds are heard from |
| `VOLUME`, `GROUP_VOLUMES` | The volumes as settings, in percent |
| `SoundBackend`, `Speaker` | The seam to what plays the sounds, and the resource with the one that is switched on. There is none at first. |
| `SoundFiles` | The seam to the files, so that choosing the voices needs none |

## Which sounds are heard

In every frame, `Sounds::hear` does the following, and tells the backend only what is other than before:

1. A sound that came to its end is over. So is one whose place is gone, when it repeats. One that is heard once goes on where its place was.
2. The loudness of each sound at the `Ear` is worked out: its own, times what the distance leaves.
3. The voices are given out. Sounds of an earlier group go first, in a group the more important ones, of those the louder ones, and of those the older ones. A sound that has a voice counts as 1.5 times as loud, so that two that are alike do not take it from each other in every other frame.
4. What has a voice begins, or changes. The volumes of the player are in the loudness that the backend gets, and never decide who has a voice.

A sound that is heard once and gets no voice is over. One that repeats waits, and begins from its start when it has a voice again. The same requests, places and ends give the same voices on every run.

| Limit | Is |
| --- | --- |
| Voices | 56 in all, and of these at most 8 for the interface, 4 for music, 8 for voices and 48 for effects |
| Sounds that repeat | 1024, heard or not. More are not taken, and the run log says so once. |
| Quietest sound that begins | A thousandth of its loudness, 60 decibels down |
| Waiting for the file | One second for a sound that has a place and is heard once. After that it would come too late. |

All of these are choices of this engine and say nothing about a game.

## A pause, a load and a new game

- **`Sounds::pause`** holds effects and voices where they are. Music and menus go on. What is asked for in between begins after the pause.
- **`Sounds::end_game`** stops everything but the interface.

## A lasting sound

Set `repeats` in the request. It plays until `Sounds::stop` gets the `VoiceId` that `Sounds::play` gave, until its place is gone, or until the game ends. It costs no voice while it is out of earshot.

## One more group

Add it to `Group` and `Group::ALL`, at the place that says who goes first when there are too many sounds. Then the compiler asks for its line in `Group::rules` and its volume in `src/settings.rs`.

## Tests

`src/recording.rs` holds `RecordingBackend`, which keeps what it is told in the place of playing it. It is compiled for the tests of this crate only.
