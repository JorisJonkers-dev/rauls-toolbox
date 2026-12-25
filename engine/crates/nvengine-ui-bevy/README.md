# nvengine-ui-bevy

The menus on the screen. [nvengine-ui](../nvengine-ui) knows what is open and what has the focus. This crate joins it to the engine: it hears the player, draws the menu on top with Bevy, and has the pause menu and the settings page.

Role: `adapter`, because it binds Bevy. The design is in [engine-side.md](../../../docs/design/engine-side.md#menus). How it looks and how to try it: [the menus of the engine](../../../docs/features/engine-menus.md).

| Item | Is |
| --- | --- |
| `UiPlugins` | The one plugin group of this crate, with the parts of Bevy that put boxes and text on the screen. It comes after `EnginePlugins`, which has the settings and the input, and after something that draws. |
| `MenusPlugin`, `DrawMenusPlugin` | The two halves of it. The first one works without anything that draws. |
| `Menus` | The `UiHost` of the player at this machine. Whoever has a menu asks here and says who owns it. What hands on the menus of mods has to state the mod that asks, and it hands a mod only the answers for its own menus. |
| `Answered` | A message: the player did something with a menu |
| `MenuSystems` | The order in `Stage::Present`: hear the player, let the owners follow, draw |
| `pause`, `settings_page` | The two menus of the engine |
| `SIZE`, `CLEAR_COLOURS` | The two settings of the menus |

## A frame

1. The steps of `nvengine-input`, the letters and the mouse go to the menu on top. A step back with no menu open opens the pause menu, and that is what the action `ui.menu` is.
2. What the player did is an `Answered`. The systems in `MenuSystems::Follow` read it.
3. The menu becomes a list of boxes as plain data (`pieces.rs`). Only the boxes that are other than before go to Bevy, and all of them when the menu has another shape.
4. Bevy lays them out at the end of the frame. In the next one the host hears where the parts are.
5. The input hears whether the player plays, goes through a menu or writes.

The settings page is made from the declarations in `Settings`: the first word of a name is its page, each mod has one of its own, and the kind of the setting is its part. A change counts and is kept like every other, and one that does not fit is refused with the reason below the setting.

## The font

`font/InterVariable.ttf` is Inter 4.1 under the SIL Open Font License 1.1, with its licence and its origin beside it. The font that Bevy brings along has only the letters of English, all equally wide.

## Tests

The tests need no graphics card but one. `src/menus/tests.rs` goes from a key to a setting and its file. `src/draw/tests.rs` lets Bevy measure the letters and lay out the boxes, and compares where the parts are.

`tests/drawn.rs` draws into memory and counts colours. Where there is no graphics driver, that program has another test in its place, and the name says so.

## Open

- **Nobody lists this group.** `nvengine-app` gets it with the program that plays a game, together with that of `nvengine-render-wgpu`.
- A direction that is held makes one step.
- Nothing gives the text for a screen reader to one yet.
