# nvengine-ui-bevy

The menus on the screen. [nvengine-ui](../nvengine-ui) knows what is open and what has the focus. This crate joins it to the engine: it hears the player, draws the menu on top with Bevy, and opens the first screen, the pause and the settings.

Role: `adapter`, because it binds Bevy. The design is in [engine-side.md](../../../docs/design/engine-side.md#menus). How it looks and how to try it: [the menus of the engine](../../../docs/features/engine-menus.md).

| Item | Is |
| --- | --- |
| `UiPlugins` | The one plugin group of this crate, with the parts of Bevy that put boxes and text on the screen. It comes after `EnginePlugins`, which has the settings and the input, and after something that draws. |
| `MenusPlugin`, `DrawMenusPlugin` | The two halves of it. The first one works without anything that draws. |
| `Menus` | The `UiHost` of the player at this machine. Whoever has a menu asks here and says who owns it. What hands on the menus of mods has to state the mod that asks, and it hands a mod only the answers for its own menus. |
| `Answered` | A message: the player did something with a menu |
| `MenuSystems` | The order in `Stage::Present`: hear the player, let the engine's own menus and then the other owners follow, settle which menu is open, draw |
| `LoadingScreen`, `Coming` | [The loading screen](#the-loading-screen). Whoever loads says there what is loaded and how much of it is there. `OwnScreen` is one that comes from elsewhere, with its own picture, text and colour of the letters. |
| `DarkSystems` | The dark over everything while the loading screen comes and goes. Whoever opens it at the end of a frame runs before this set. |
| `show_loading`, `close_loading` | They show the menu of the loading screen as it is given, and take it away: for who draws one without a game, such as the example. |
| `open_start`, `open_pause` | They open the first screen and the pause. What a player does there and what this crate can do itself, it does: open the settings, ask before he leaves, end the program. The rest is an `Answered` for whoever has the games, and `start::Wish` and `pause::Wish` read it. |
| `Playing` | What those menus say: which game it is, the name, the characters with their saves, with whom the player plays, where he is and how he stands, what is saved, and what he can do. Whoever has the games keeps it as things are, and leaves out what nobody knows. |
| `ColoursOfTheGame` | The colours that the settings files of the game say, as `nvengine_ui::tiles::palette` reads them. Whoever knows where those files are puts them here; nothing does yet. |
| `BindingsOfMenus` | Which part of a menu is which tile, for a game that is made up |
| `Pictures` | The pictures of our own, each by its role, such as `first screen new-vegas`. A role without one shows what lies behind it. `put_saves` gives it the pictures beside the saves; it reads one when it is seen, and keeps the last 16. |
| `OptionPreview` | The preview beside an option of the picture: which option has the focus, where the line is, and what each picture costs. The page that was drawn last says in `place` how large it is, in our own look or in that of a file. Whoever draws it, such as [nvengine-wgpu-preview](../nvengine-wgpu-preview), sets `is_drawn` while there is such a place. Then an option of the picture is only tried until the player applies it; without a preview it counts at once |
| `Wrist`, `WithThing`, `Does` | The wrist computer: whether it is open, what it has to show, whether its light is on, and what the player wants with a thing. Whoever has the simulation fills it while it is open |
| `OnDisplay`, `Heading` | What is on the display while somebody plays, and where he looks. Whoever has the simulation says both |
| `SIZE`, `CLEAR_COLOURS`, `LOOK`, `COLOUR`, `CROSSHAIR`, `MENU_FILES`, `LESS_MOTION`, `SPINNER`, `HINTS` | The settings of the menus and of the display |

## A frame

1. The steps of `nvengine-input`, the letters and the mouse go to the menu on top. A step back with no menu open opens the pause menu while a game runs, and that is what the action `ui.menu` is.
2. What the player did is an `Answered`. The systems in `MenuSystems::Engine` and `MenuSystems::Follow` read it.
3. The menu becomes a list of boxes as plain data: `pieces.rs`, and `pieces/placed.rs` for what has a place in its arrangement. Only the boxes that are other than before go to Bevy, and all of them when the menu has another shape. Those of the menu that was closed last stay out of sight for ten seconds, so it is there at once when it opens again.
4. Bevy lays them out at the end of the frame. In the next one the host hears where the parts are.
5. The input hears whether the player plays, goes through a menu or writes.

A text that is wider than its place ends with three dots. Bevy only cuts it off, so `measure.rs` reads from our own font files how wide each letter is and shortens the text before Bevy sees it. The names of the keys in the line at the lower end come from the settings, through `keys.rs`, and are those of the device that was used last.

The settings are made from the declarations in `Settings`: the kind of a setting is its part, and `screens/settings.rs` of nvengine-ui says on which page it is and what the original has beside it. A change counts and is kept like every other, and one that does not fit is refused with the reason below the setting.

## The loading screen

`loading.rs` shows it for as long as `LoadingScreen::coming` has something: it chooses the spinner and the hints by the settings, takes the next hint after eight seconds or when the player wants it, and puts the names of his keys into it. `loading/curtain.rs` says how it comes and goes, and knows no clock: half a second at least, a third of a second out of the dark, and the same time back to the world. The dark is a box of its own over all menus. It is there in the same frame in which something is opened, so nobody sees a place that is still empty.

`src/spinner/` is what turns. `motion.rs` and `motion/ball.rs` say how each thing moves, as plain numbers, and a shader for each draws it from shapes: there is no picture, so it is sharp at every size. `shapes.wesl` has what they share, and `spinner.wesl` calls the one that is wanted, eight times for each pixel. All of them are our own drawings of things that everybody knows. The sign is the public one that warns of radiation, and no part leans on the sign of a game, a brand or a casino.

**When a picture takes long, nothing jumps.** A spinner moves by the time that the last picture was on the screen, and by 50 ms at most. So after one of 200 ms it goes on from where it was seen, with the speed that it had, and has lost 150 ms that nobody can see. The other way, to catch up, would move the ball by a third of the wheel at once. The speed follows the share that is loaded with a delay of its own, so a bar that jumps does not make it jerk.

**A screen from the files of the player** has a place and no reader yet (#703). `Coming::own` takes one: a picture by its path in the game, a text and the colour of the letters. It can be another one in every frame, and no hint is shown beside its text. `nvengine-app` fills `Coming` in `arrive.rs`, where the cell or the worldspace is known that such a screen can belong to. What the interface has to fit is this, `[observed]` by a count over the plugins and archives of both games with all add-ons on 2026-12-27:

| | New Vegas | Fallout 3 |
| --- | --- | --- |
| Loading screens, records `LSCR` | 283, of which 75 in Dead Money and none in the other add-ons | 171, of which 6 in Operation: Anchorage and 15 in Point Lookout |
| With a type, a record `LSCT` | all, and all the same one: a tip, letters of the colour 255, 180, 53 | none |
| Different pictures | 35 | 68 |
| Size of a picture | 1024x512, every one | 1024x512, every one |
| Letters of the text, least, middle and most | 56, 123 and 248 | 30, 108 and 182 |
| That name places | 87, with 1 to 22 places each | 53, with 1 to 18 places each |
| Marked for the first screen | 33 | 19 |
| That name a model | none | none |

So a text can need six lines on a small screen, and `lines` in `screens/loading.rs` of nvengine-ui makes that room. A picture is twice as wide as high, and is cut at its sides on a screen of 16:9. Each game has one model in the folder `interface/loading`; what it shows was not looked at.

**To add a spinner**: a line in `Spinner::ALL` of `nvengine-ui`, how it moves in `motion.rs`, and a `.wesl` file with a function that `spinner.wesl` calls. `cargo run -p nvengine-ui-bevy --example spinners` draws them into files, at any size and any moment.

## The display while playing

`display.rs` draws it beside the menus: its boxes are its own, below those of every menu, and no part of it can have the focus. It is worked out anew only when `OnDisplay`, the files, the screen or a setting is another one, and then only the boxes that are other than before go to Bevy. Turning changes none of them: the band of the compass is one picture, and `Heading` moves the part of it that is seen. The soft shade behind it (`ui.display-shade`) is a part of its textures: the loader makes it beside the frame (`TextureKind::Shaded`), so there is no box and no draw call more for it. A menu that shows the same picture has the one without.

## The wrist computer

`wrist.rs` opens a section of it as a menu of the engine and keeps it as it is known. The key for it opens it when it is let go, and switches the light when it is held for 0.35 seconds. While it is closed its systems look at two flags in a frame and at nothing else, no box of it is there, and it keeps nothing that somebody carries.

## The files of a game

`files.rs` makes the menus of the engine anew when `GameFiles` or the game in `Playing` is another one, and hands them the files of `nvengine-assets`, where the copy that wins is the one that every model and sound has too. Whether a menu is shown out of its file says the setting `ui.menu-files`: with `game`, the default, whenever there is a file that can be used, and with `mods` only when a mod brings the file or a piece of it. `AssetSource::is_of_a_mod` knows that. The run log has one line for each menu out of a file, and one for each that should be and cannot, with the reason.

A menu file and its pieces are read when the menu opens for the first time, in that frame, and never again as long as the same files are mounted. Its pictures come later, on another thread, as all do. The pause is the one that opens while somebody plays, so `beforehand.rs` works it out once behind the loading screen. It loads its pictures, which stay as long as these files are mounted, and writes its texts where nobody sees them, because Bevy draws each letter once for a font and a size and then keeps it. A press reaches the tile of a part before anything else follows from it, and the tile knows it for one frame.

## Characters and saves

`load_menus.rs` knows which of the pages of `nvengine_ui::screens::load` is open and for whom, and shows them anew when `characters` in `Playing` is another list. It opens them when the player chooses **Load game** or **New game**. To load, begin, rename and delete is for whoever has the games: he hears the same `Answered`, reads a `load::Wish` out of it, and closes all pages with `close_load` when a game is there.

## Pictures

An arrangement names a picture by its path in the game or by its role. `art.rs` asks `nvengine-assets` for the first kind, so what a mod replaces is replaced here too, and looks into `Pictures` for the second. A box stays empty until its picture is there, and has a thin frame when the game has no such file. Pictures that take turns fade into each other, and with less motion the first one stays.

Our own pictures are grey, and in the modern look `tones.rs` gives their light the tones of the game when the file is read, on another thread. Until then the place of the picture is dark. The moon is drawn by the same file, as it is lit.

Our own pictures are free photographs in `assets/pictures`, with their makers in [this list](../../../notices/free-pictures/NOTICE.md). They are no part of the program: `Pictures::read` takes them out of the folder that a program brings along, and `PICTURES` in `free.rs` is the one place that says which of them has which role. A program that calls nothing shows light over a dark plain there, from fills alone.

## The fonts

`FONTS` in `free.rs` is the one place that says which file has the letters for which use: Barlow Semi Condensed for what is read while playing and in the menus, League Gothic for headings, VT323 for the screens of computers, and Inter for the plain look and for every letter that is asked of nothing else. A menu file names its fonts by a number. Without the font files of the game, 5 has the letters of computers, 8 those of headings, and every other number those of the menus. The first three are in `assets/fonts`, with their makers in [this list](../../../notices/free-fonts/NOTICE.md). `font/InterVariable.ttf` is Inter 4.1 under the SIL Open Font License 1.1, with its licence and its origin beside it. The font that Bevy brings along has only the letters of English, all equally wide.

**The fonts of a game** are pictures with a table. `FontsOfTheGame` says which file is which number; whoever starts the game sets it from the settings files of the game, and without it the numbers have the files that both games ship with. A text with such a font is a `Written`: `letters/mod.rs` sets its lines with `nvdata-font` and gives every letter a box of its own with a part of the picture. A letter that the font lacks is one box with a text of the free font that stands for the number, as high as the others. The letters are pictures of one size, so on a screen higher than 1440 they are soft (P30). Bevy mixes light and the games mix the numbers of a picture (C58), so `solid_in_light` of `nvengine-assets` makes the dark edge of a letter and a dim text as strong as they are there. Letters that are drawn at one and a half times their size or more, as in the title of the settings, come from a larger picture with clear edges and half the glow, which the loader makes beside the frame (`TextureKind::LargeLetters`).

**The outfit of a game** (`src/pieces/worn.rs`): when an arrangement has an `Outfit`, its parts are drawn with the letters, the bar of notches, the arrows and the lines of the game. What the outfit lacks has a shape of ours at the same place and in the same size.

`ColoursOfTheGame` are the colours out of the same settings files.

## Tests

The tests need no graphics card but two. `src/menus/tests.rs` goes from a key to a setting and its file. `src/draw/tests.rs` lets Bevy measure the letters and lay out the boxes, and compares where the parts are.

`tests/drawn.rs` draws into memory and counts colours at the places of the arrangement, in the look of each game and in the one like its original. Where there is no graphics driver, that program has another test in its place, and the name says so. `tests/spinners.rs` is a second one of that kind: every spinner in both looks, how it turns, and that with less motion it stands still.

## How fast it is

`cargo bench -p nvengine-ui-bevy --bench arrangement`, on 2026-12-26, for whole frames of the engine without its picture. The machine has 16 cores and was busy with other builds, so a quiet one is faster. In milliseconds, the middle and the worst but one of a hundred:

| | The pause of New Vegas | A made-up menu of 4,000 parts | A made-up menu file of 20,000 elements | Aim |
| --- | --- | --- | --- | --- |
| It opens for the first time (once) | 17.0 | 113 | 112 | 50 |
| It opens again | 0.6 and 2.2 | 15.4 and 32.3 | 24.5 and 60.8 | 16.7 |
| The focus goes one entry on | 0.5 and 5.4 | 6.7 and 19.6 | 2.9 and 16.6 | |
| It was closed a moment ago | 0.5 and 0.7 | 4.1 and 9.6 | 2.8 and 8.5 | |
| Its boxes go, 500 in a frame | 0.8 and 1.0 | 3.1 and 6.3 | 2.5 and 7.8 | |
| They are gone | 0.8 and 2.4 | 0.8 and 1.5 | 0.8 and 1.0 | |

20,000 elements are as many as the largest page of the wrist computer has with a mod that makes all menus anew. The reader of menu files takes up to 80,000.

The first time varies most from run to run: 6 to 17 for the pause and 108 to 179 for the made-up menu.

The modern look costs the made-up menu about 5 ms more when it opens again and 4 ms when the focus goes on.

The boxes of the menu that was closed last stay for ten seconds, because the same one is often opened again. After that they go, so a closed menu costs nothing while the player plays. They go at once when the game has other files, because their pictures are out of the ones before.

## Open

- **A menu of thousands of parts misses the aim when it opens for the first time**, and on a busy machine sometimes when it opens again. About 4 ms of the first time are ours. The rest is Bevy, which makes 6,751 boxes and measures the letters of all words. The way out is that a list draws only the rows in sight, and that belongs to the inventory. No menu of ours comes near that size.
- **A menu file of the largest size misses both aims**, and it is worked out anew each time that it opens. How many elements the files of the two games and of their mods have is not known: request `menu-folder-inventory` counts them.
- **Nobody lists this group.** `nvengine-app` gets it with the program that plays a game, together with that of `nvengine-render-wgpu`.
- **The size of a picture is read with the whole file**, when a menu file wants the size of a picture. `nvengine-assets` has no way to read only its beginning.
- A direction that is held makes one step.
- Nothing gives the text for a screen reader to one yet.
