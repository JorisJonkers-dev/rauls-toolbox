# nvengine-video

Films: pictures with sound, over the whole screen. This crate has the one interface of a film, plays it with the clock of its sound, and shows it. It also has the slide film, which is made of pictures, words and a sound by one small text file. A reader for the films of the original games comes later, behind the same interface.

Role: `adapter`, because it binds Bevy. The design is in [menus-like-the-original.md](../../../docs/design/menus-like-the-original.md#films). How to see one and how to make one: [the films of the engine](../../../docs/features/engine-films.md).

| Item | Is |
| --- | --- |
| `VideoPlugins` | The one plugin group of this crate. It comes after `EnginePlugins`, `AudioPlugins` and the `UiPlugins` of [nvengine-ui-bevy](../nvengine-ui-bevy). |
| `FilmsPlugin`, `DrawFilmsPlugin` | The two halves of it. The first one works without anything that draws, and also without sounds, menus and a game. |
| `Films` | Who wants a film asks here with a `FilmRequest` and gets a `FilmId`. One is on at a time, and the others wait. |
| `FilmOver` | A message: this film is over, and how it ended. It comes for every film that was asked for, also for one that cannot be shown. |
| `FilmReader`, `Films::add_reader` | Opens one kind of film, known by the ending of its name |
| `FilmFiles`, `Folders`, `Films::use_files` | Where the files are. Those of the game and its mods come from `GameFiles`, and go before those of the engine. |
| `FilmSource` | What a film is: its size, its sounds, and its pieces one after the other |
| `FilmPlayer` | Plays a `FilmSource`. It knows no app, no device and no clock. |
| `names` | The films that the original games ask for: which one at the start, and what a script means |
| `SlideFilm`, `ColourFilm` | The slide film, and the film of the tests |

## How a film goes from its file to the screen

1. `Films` finds the file and its reader. Without one of the two the film is over at once, with one line in the run log, and nothing was black in between.
2. A thread of the film opens it and reads its pieces in the order of the file: pictures with a time, and samples of its sounds. It stays half a second ahead, 12 pictures at most, and then waits. So a decoder may be slow at times, and a film never fills the memory.
3. The sound device takes the samples from there, through `Sounds::play_live` of [nvengine-audio](../nvengine-audio), on a thread of its own.
4. In every frame `Sounds::position` says how far the sound is, and `FilmClock` follows it. The picture of that moment is seen. Those that came too late are left out.
5. What is seen goes to the graphics card only when it is another picture than before.

| What happens | What the player gets |
| --- | --- |
| A picture is late | The one before stays, the sound goes on, and pictures are left out until the two meet |
| The sound ends first | Silence for the rest, and the pictures go on |
| The sound is longer | The last picture stays until it is over |
| A piece cannot be read | The film goes on behind it. At its end the run log has one line. |
| Nothing comes for 10 seconds | The film is over |
| No sound device, or none for this film | The time of the frames leads, and the film waits for a picture that is late |

## What waits for a film

- **The keys**: `InputContext::Film`. The action `film.end` ends a film with two presses; the first one shows the hint. What the player wanted to do meanwhile, such as a menu that opened, is there afterwards.
- **The sounds**: every other one stands still, by `Sounds::alone`.
- **The world**: the pause of the simulation, the command `Pause`. All machines of a session agree on it, and it counts only while nobody else plays. A world that was paused before stays so. The simulation does not know for whom it is paused, so a pause that somebody else begins during a film ends with it. Whoever starts the game has to give the player the permission `nvsim_time::RUN`; without it the world goes on behind the film.

## A new kind of film

Write a `FilmReader` with the ending of its files, and a `FilmSource` that gives the pieces as the file has them: pictures as RGBA in the order in which they are seen, samples as left and right. `next` runs on the thread of the film and may take its time. It hears how far the film is, so it need not turn a picture into colours that nobody sees any more. An error is one damaged piece, so it is asked again, up to a hundred times. Add the reader with `Films::add_reader`.

## Tests

No test needs a sound device, a film from outside or a fast machine. `src/player/tests.rs` plays the film of coloured fields on a made-up device, counts the waves of its tones, and compares them with the colour that is seen. `src/films/tests.rs` does the same in an app, with keys, the mouse and a controller. `tests/drawn.rs` draws into memory. Where there is no graphics driver, that program has another test in its place, and the name says so.
