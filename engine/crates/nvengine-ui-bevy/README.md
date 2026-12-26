# nvengine-ui-bevy

The menus on the screen. [nvengine-ui](../nvengine-ui) knows what is open and what has the focus. This crate joins it to the engine: it hears the player, draws the menu on top with Bevy, and opens the first screen, the pause and the settings.

Role: `adapter`, because it binds Bevy. The design is in [engine-side.md](../../../docs/design/engine-side.md#menus). How it looks and how to try it: [the menus of the engine](../../../docs/features/engine-menus.md).

| Item | Is |
| --- | --- |
| `UiPlugins` | The one plugin group of this crate, with the parts of Bevy that put boxes and text on the screen. It comes after `EnginePlugins`, which has the settings and the input, and after something that draws. |
| `MenusPlugin`, `DrawMenusPlugin` | The two halves of it. The first one works without anything that draws. |
| `Menus` | The `UiHost` of the player at this machine. Whoever has a menu asks here and says who owns it. What hands on the menus of mods has to state the mod that asks, and it hands a mod only the answers for its own menus. |
| `Answered` | A message: the player did something with a menu |
| `MenuSystems` | The order in `Stage::Present`: hear the player, let the owners follow, draw |
| `open_start`, `open_pause` | They open the first screen and the pause. What a player does there and what this crate can do itself, it does: open the settings, ask before he leaves, end the program. The rest is an `Answered` for whoever has the games, and `start::Wish` and `pause::Wish` read it. |
| `Playing` | What those menus say: which game it is, the name, with whom the player plays, what is saved, and what he can do. Whoever has the games keeps it as things are. |
| `Pictures` | The pictures of our own, each by its role, such as `first screen new-vegas`. A role without one shows what lies behind it. |
| `SIZE`, `CLEAR_COLOURS`, `LOOK`, `COLOUR`, `LESS_MOTION` | The settings of the menus |

## A frame

1. The steps of `nvengine-input`, the letters and the mouse go to the menu on top. A step back with no menu open opens the pause menu while a game runs, and that is what the action `ui.menu` is.
2. What the player did is an `Answered`. The systems in `MenuSystems::Follow` read it.
3. The menu becomes a list of boxes as plain data: `pieces.rs`, and `pieces/placed.rs` for what has a place in its arrangement. Only the boxes that are other than before go to Bevy, and all of them when the menu has another shape. Those of the menu that was closed last stay out of sight for ten seconds, so it is there at once when it opens again.
4. Bevy lays them out at the end of the frame. In the next one the host hears where the parts are.
5. The input hears whether the player plays, goes through a menu or writes.

The settings are made from the declarations in `Settings`: the kind of a setting is its part, and `screens/settings.rs` of nvengine-ui says on which page it is and what the original has beside it. A change counts and is kept like every other, and one that does not fit is refused with the reason below the setting.

## Pictures

An arrangement names a picture by its path in the game or by its role. `art.rs` asks `nvengine-assets` for the first kind, so what a mod replaces is replaced here too, and looks into `Pictures` for the second. A box stays empty until its picture is there, and has a thin frame when the game has no such file. Pictures that take turns fade into each other, and with less motion the first one stays.

Our own pictures are free photographs in `assets/pictures`, with their makers in [this list](../../../notices/free-pictures/NOTICE.md). They are no part of the program: `Pictures::read` takes them out of the folder that a program brings along, and `PICTURES` in `free.rs` is the one place that says which of them has which role. A program that calls nothing shows light over a dark plain there, from fills alone.

## The fonts

`FONTS` in `free.rs` is the one place that says which file has the letters for which use: Barlow Semi Condensed for what is read while playing and in the menus, League Gothic for headings, VT323 for the screens of computers, and Inter for the plain look and for every letter that is asked of nothing else. The first three are in `assets/fonts`, with their makers in [this list](../../../notices/free-fonts/NOTICE.md). `font/InterVariable.ttf` is Inter 4.1 under the SIL Open Font License 1.1, with its licence and its origin beside it. The font that Bevy brings along has only the letters of English, all equally wide.

## Tests

The tests need no graphics card but one. `src/menus/tests.rs` goes from a key to a setting and its file. `src/draw/tests.rs` lets Bevy measure the letters and lay out the boxes, and compares where the parts are.

`tests/drawn.rs` draws into memory and counts colours at the places of the arrangement, in both looks. Where there is no graphics driver, that program has another test in its place, and the name says so.

## How fast it is

`cargo bench -p nvengine-ui-bevy --bench arrangement`, on 2026-12-26, for whole frames of the engine without its picture. The machine has 16 cores and was busy with other builds, so a quiet one is faster. In milliseconds, the middle and the worst but one of a hundred:

| | The pause of New Vegas | A made-up menu of 4,000 parts | Aim |
| --- | --- | --- | --- |
| It opens for the first time (once) | 15.1 | 108 | 50 |
| It opens again | 0.6 and 3.5 | 10.4 and 21.5 | 16.7 |
| The focus goes one entry on | 0.5 and 3.1 | 3.0 and 12.0 | |
| It was closed a moment ago | 0.5 and 4.8 | 2.9 and 4.4 | |
| Its boxes go, 500 in a frame | 0.8 and 2.4 | 2.4 and 4.7 | |
| They are gone | 0.8 and 1.0 | 0.5 and 1.1 | |

The first time varies most from run to run: 6 to 15 for the pause and 108 to 179 for the made-up menu.

The boxes of the menu that was closed last stay for ten seconds, because the same one is often opened again. After that they go, so a closed menu costs nothing while the player plays.

## Open

- **A menu of thousands of parts misses the aim when it opens for the first time**, and on a busy machine sometimes when it opens again. About 4 ms of the first time are ours. The rest is Bevy, which makes 6,751 boxes and measures the letters of all words. The way out is that a list draws only the rows in sight, and that belongs to the inventory. No menu that we have comes near that size.
- **Nobody lists this group.** `nvengine-app` gets it with the program that plays a game, together with that of `nvengine-render-wgpu`.
- A direction that is held makes one step.
- Nothing gives the text for a screen reader to one yet.
