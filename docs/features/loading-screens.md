# The loading screen

Summary: while a place loads you see a photograph, the name and the hour of the place, how far it is, a turning roulette wheel or one of eight other spinners, and hints that change every eight seconds.

When a game starts or is loaded, when you go through a door and after a fast journey, the engine reads the files of the place. For that
time you see the loading screen, and never a place that is half there.

## State

Built, and part of every game that the engine plays. It is there in the made-up village of [the first walk](engine-first-walk.md), when a
game begins and when one is loaded. Not built yet: the loading screens that are in the files of the two games and of their mods. Today
every picture and every text is ours. With the files of a game the letters, the colour and the lines are
[those of that game](engine-menus.md#the-settings-of-your-game).

## How to use it

It comes and goes by itself. To see it, start [the first walk](engine-first-walk.md) and choose **New game**, or look at it in
[the example of the menus](engine-menus.md#how-to-use-it).

| You want | Do |
| --- | --- |
| The next hint | press Enter, the lower button of a controller, or click **Next hint** |
| Another spinner | **Settings**, **Interface**, **Loading spinner** |
| No hints | **Settings**, **Interface**, **Loading screen hints** |

### The settings

| Setting | Values | Default | A new value counts |
| --- | --- | --- | --- |
| **Loading spinner** (`ui.loading-spinner`): what turns while a place loads | `auto`, the roulette wheel in New Vegas and the radiation sign in Fallout 3; `random`, another one each time; `roulette-wheel`; `radiation-sign`; `slot-machine`; `tape-reel`; `telephone-dial`; `film-countdown`; `geiger-counter`; `radio-valve`; `record-player`; `none` | `auto` | with the next loading screen |
| **Loading screen hints** (`ui.loading-hints`): whether hints are shown | on or off | on | with the next hint |

**Reduce motion** counts here too: the spinner stands still and only its light changes, and the screen comes and goes without a fade.

## What happens

- **The bar never goes back.** It says how many of the files of the place are read and how much of it is in the picture. One file can
  ask for more, such as a model for its textures, so it can stand for a moment.
- **The place is whole when the screen goes.** Everything comes in a little at a time, so that the spinner goes on turning, and the
  screen stays until the last piece is there.
- **The spinner goes as fast as the files come**, and gets slower when the bar is full. The ball of the wheel then falls into a pocket,
  and the reels stop one after the other.
- **It turns while a game is made or a save is read**, with at most 120 pictures in a second, or as many as your screen shows. So the
  computer has more time for the game, and you wait less.
- **It turns evenly while the computer is busy.** After a picture that took long the spinner goes on from where you saw it, and does
  not jump.
- **Only the first game reads the plugins.** Another new game, and one that you continue from the first screen, takes what the first
  one read, so it begins sooner. When a plugin was changed meanwhile, all of them are read again. A game that runs already does not
  notice such a change.
- **A hint is about what you play**: none of Fallout 3 in New Vegas, one about the open land only before you go outside, one about a
  number key only when you have a keyboard in your hands. A new game begins with the first steps.
- **A hint has your keys in it**: those that you chose, for the device that you used last. One about an action without a key is not
  shown.
- **You see every hint once** before one comes again.
- **The screen is there for half a second at least**, and takes a third of a second to come out of the dark and to go into it. A small
  place whose files are all known already is there at once, and you see no loading screen, such as on the way back through a door.
- **The world waits for you** while you play alone. When several play together it goes on, and each of you sees a loading screen of your
  own, for the files that your own computer reads.
- **When nothing is read for twenty seconds**, the screen goes, and you see what there is. The run log says so.
- **A save that cannot be read** brings you back to where you were, and a note says why.

## Limits and known faults

- Before a save is read, nobody knows which place it is, so the screen says "Loading" at first and has the name a moment later.
- No game has a fast journey yet. The screen is ready for it: it opens before you go, while the engine reads what is around the
  place, and stays until you are there.
- The hints are English.
- A hint says what the two games do, by their manuals and public pages. Not all of that is in the engine yet.

## Where it lives

- What the screen has, which spinners there are and all hints: [`nvengine-ui`](../../engine/crates/nvengine-ui/README.md#the-loading-screen),
  with the public pages that the hints stand on.
- How the spinners are drawn, and how the screen comes and goes:
  [`nvengine-ui-bevy`](../../engine/crates/nvengine-ui-bevy/README.md#the-loading-screen).
- What opens it: [`nvengine-app`](../../engine/crates/nvengine-app/), `src/arrive.rs`.
- Tests: in all three crates. `engine/crates/nvengine-ui-bevy/tests/spinners.rs` draws every spinner, and
  `engine/crates/nvengine-app/tests/arrive.rs` goes through a door.
