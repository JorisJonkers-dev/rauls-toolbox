# The films of the engine

Summary: see the opening of the new engine, make a film of your own from pictures, words and a sound with one small text file, and end a film with two presses (`cargo run -p nvengine-video --example films`).

A film covers the whole screen: pictures with sound, such as the opening of a game. The new engine has one of its own, for the start of a
game that has none. You can make one yourself without any program for films: a **slide film** is a text file that names pictures, says
how long each stays and what is written over it.

## State

Partly built, as an example for whoever works on the engine and for authors of mods. The player of films works, and so does the slide film. Missing: the films of
the original games in their own format, a program that plays a game with films, and the script function that asks for one.

## How to use it

In a checkout, in the folder `engine`:

```sh
mise exec -- cargo run -p nvengine-video --example films
```

The first time it builds Bevy's renderer, which takes some minutes. Then a window shows the opening. The program ends with it.

- **Your own film**: put its file after `--`, as in `--example films -- my.film`.
- **The sound**: write `--features device` before `--example`. On Linux that needs the package with the headers of ALSA (`libasound2-dev` or `alsa-lib-devel`) and `pkg-config`.
- **Without a screen**: `-- --pictures <folder>` writes three pictures of the opening.

| | Keyboard | Mouse | Controller |
| --- | --- | --- | --- |
| End the film: press twice | Escape, Enter or the space bar | left button | lower button, right button or Start |

The first press says so on the screen. A second one within four seconds ends the film; after that you have to press twice again. You can choose other keys with
the setting `input.bind.film.end`.

## How to make a slide film

A file with the ending `.film` in the folder `video` of your mod, and the pictures beside it:

```toml
size = [1280, 720]
sound = "my-music.ogg"

[[slide]]
picture = "house.jpg"
seconds = 6.0
fade = 1.5
words = "Nobody came home that evening."

[[slide]]
picture = "road.jpg"
seconds = 5.0
keep = [0.8, 0.5]

[[slide]]
seconds = 2.0
```

| Word | Means | Without it |
| --- | --- | --- |
| `size` | How many pixels wide and high the film is, from 16 to 2048 | 1280 by 720 |
| `sound` | A WAV, OGG or MP3 file | the notes, or silence |
| `picture` | A JPEG file. It fills the film, and what does not fit is cut. | the slide is black |
| `seconds` | How long the slide stays, from 0.1 to 600, with the time in which it comes | it has to be there |
| `fade` | How long it comes out of the slide before. The first one comes out of black. | 1 second |
| `words` | What is written over it, up to 600 letters, once it is there | nothing |
| `keep` | The point of the picture that stays in sight when it is cut: from the left and from the top, 0 to 1 | the middle |

A name of a file is counted from the folder of the film. With `/` before it, it is counted from the top of the files of the game.

Instead of a sound file you can write notes. Each is a soft tone that comes and goes:

```toml
[[note]]
at = 0.5        # when it begins, in seconds
lasts = 6.0
hertz = 220.0   # how high it is
loud = 0.2      # up to 1
```

A film has at most 500 slides and 2,000 notes, of which 32 sound at the same time, and is an hour long at most. A picture has at most 32 million pixels and 32 MB.

## What happens

- **A film keeps its shape.** On a screen of another shape there is black on two sides.
- **The sound leads.** When the machine is too slow for the pictures, some are left out, and what you see still belongs to what you hear.
- **The game waits.** Other sounds stand still, menus stay closed, and the world rests. When you play with others it goes on behind the film.
- **Your presses reach nothing else** while a film is on.
- **A film that is missing, or that nothing can read yet, is passed over.** The run log says which one and why, and the game goes on at once. That is so for the films of the
  original games now, which have the ending `.bik`.
- **A damaged film is shown as far as it can be read.** When a picture of a slide film is missing, its slide is black and keeps its words. A mistake in the text of a slide film leaves the whole film out, and the run log names the line.
- **A mod can replace a film** by a file with the same path, as for every other file.
- **With less motion** (`ui.less-motion`), slides change without a fade.

## Which film is asked for

| When | Which |
| --- | --- |
| At the start | The one that the setting `sIntroMovie` below `[General]` of the game names, in the folder `video`. When it is empty, none. When there is no such setting, the opening of the engine. |
| In the game | The one that a script names. The player can end it only when the script says so. |

Both rules are there and are tested. The program that plays a game, and the script function, will use them.

## Limits and known faults

- The films of the original games are not read yet.
- Only one sound of a film with several is heard, and nothing lets the player choose the language.
- A picture of a slide film does not move, and only JPEG files are read.
- A game that is saved while a film is on is paused when it is loaded again, because the pause belongs to the saved game.
- The words are drawn in letters that have Latin, Greek and Cyrillic ones, but no Chinese, Japanese or Korean ones.
- On Linux the window goes through X11, as in [the first picture](engine-first-picture.md).

## Where it lives

- Crates: [`nvengine-video`](../../engine/crates/nvengine-video/README.md), with the opening in `films/opening.film` and the example in `examples/films.rs`.
  [`nvengine-audio`](../../engine/crates/nvengine-audio/README.md) plays the sound.
- Design: [docs/design/menus-like-the-original.md](../design/menus-like-the-original.md#films).
- What is known of the films of the games: [specs/menus/loading-and-films.md](../../specs/menus/loading-and-films.md).
- The makers of the pictures: [notices/free-pictures](../../notices/free-pictures/NOTICE.md).
