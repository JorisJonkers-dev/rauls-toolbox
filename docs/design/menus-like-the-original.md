# Menus like those of the original games

Status: draft for the owner's review, 2026-12-25, Task #532. The owner decided P22 and P23 on that
day; P24 to P30 are provisional and stand in the [README](README.md#decisions). The decisions D1 to
D42, S1 to S11 and P1 to P21 hold here. A type marked `today` exists in the code; every other name
is a proposal. A number that is called an aim is a choice of this engine and says nothing about the
original games.

**Changed on 2026-12-26.** The owner wants a more modern menu: "styling somewhat aligned" with the two
games, "but this is custom", and the HUD mods that exist have to work (P22). So what this page calls a
stand-in is now the menu that a player sees, in a modern look of its own, and the file of the game is
drawn when a mod brings it or when the setting `ui.menu-files` asks for it. Everything here about
reading and drawing the files stays, because the mods need it, and [existing-mods.md](existing-mods.md)
says how a mod's display stands beside ours. Where a sentence below still puts the file of the game
first, or asks a stand-in to stand at the same places as the original, P22 counts.

**Changed again on 2026-12-27.** The owner: "We also want to get closer to the UI of fallout again, and
UIO and all of these many improvements." What follows, for this page and for [existing-mods.md](existing-mods.md):

- A menu comes out of the file that wins, that of the game or that of a mod, for both games. That is the
  value `game` of `ui.menu-files`, and it is the default (P22).
- Such a menu has the fonts of the game, its pictures, and the colour that the player chose in the game (P30).
- Our own modern menu stays. It is there without the files, in the place of a file that is refused (P25), for a
  menu whose tiles nobody has bound yet, and for whoever chooses `ours`. With `mods` it is there except where a
  mod brings the file, which was the rule of the day before.
- The first screen, the pause and the settings are bound. The other menus keep ours until they are: the display
  while playing (#728) and the loading screens (#703) are next.
- UIO and the mods for the display add to the files of the game. Their pieces are in a menu as soon as that menu
  comes out of its file; over a menu of ours P41 counts.

On 2026-12-25 the owner had asked for all menus of the engine to look and work like those of Fallout: New Vegas and
Fallout 3, as near as possible, with those menus and their options as the base (P22), and for a first
screen, loading screens, films and letters that come from the player's own files or, where there
are none, from pictures and fonts that everybody may use (P23). The engine is the two games in a new
engine: it works with the original files of both and uses all of them. So the player's own menu
files, fonts, pictures, loading screens and films come first, for New Vegas, for Fallout 3 and for
both in one, and a stand-in is drawn only where a file is missing. The window of Raul is a program
of its own and stays as it is.

What each menu of the two games holds is in [specs/menus/](../../specs/menus/list-of-menus.md). This
page says how the engine gets there.

## The rules

1. **Nothing of the game is in the repository or in the program** ([LEGAL.md](../../LEGAL.md), rules
   1 and 6): no menu file, picture, font, sound, film or text. The look of the game comes from the
   player's own installation while the engine runs.
2. **The player's own files come first, and all of them are used**: the menu files, the pictures,
   the fonts, the loading screens with their texts, the music, the films, for New Vegas, for
   Fallout 3 and for both in one. Whatever a mod puts in their place is used the same way.
3. **Our own menu, called the stand-in on this page, is there where no file can be used.** It has the same menus
   and the same options as the two games, in the colour of the game that is played, with free letters, in a
   modern arrangement of its own. A file that is refused or that the engine cannot fill yet leaves ours in place
   (P25), and a setting chooses ours for every menu (P22).
4. **A menu has one logic and two faces**, the file and the stand-in. The logic says what is in the
   menu and what the player may do, and it is the same for both.
5. **There is one tree of parts and one host**, as [engine-side.md](engine-side.md#menus) says. The
   focus, a controller, the size, a screen reader and the limits work the same for a menu from a
   file, a stand-in and the menu of a mod.
6. **The game that is played decides**: which files, which numbers of menus, which colours (P24). The
   engine knows which game it plays from the plan of the start (#539).
7. **A stand-in speaks in our own words**, from the table of texts of the engine. With real files
   the words come from those files.
8. **Whatever is wrong with a file costs one menu its look, never the game** (P25).

## Two ways to one screen

```mermaid
flowchart LR
  SIM[Simulation: rows and events] --> SCR[Screen: the logic of one menu]
  SCR -- tree of parts --> HOST[UiHost today: open, focus, answers]
  subgraph REAL[The player's files]
    VFS[nvdata-vfs: which file wins] --> DOC[nvdata-menu: a file as a document]
    DOC --> TILES[nvsim-menu: tiles, traits, values that follow]
  end
  SCR -- values, by the table of bindings --> TILES
  TILES -- where each tile is --> ARR[Arrangement]
  STAND[Stand-in of the game played] -- where each part is --> ARR
  HOST --> DRAW[nvengine-ui-bevy: draws]
  ARR --> DRAW
  FREE[Free pictures and fonts, by a list] --> DRAW
  GAME[Pictures and fonts of the player, by nvengine-assets] --> DRAW
  HOST -- what the player did --> SCR
  SCR -- wishes: commands, settings, another menu --> SIM
```

- A **screen** is the logic of one menu: a pure function from rows of the simulation and from what
  the player chose to a tree of parts and to wishes. The Tasks of
  [first-playable.md](first-playable.md) build the first ones (#499). It knows nothing of places.
- An **arrangement** says where each part of that tree stands, how it looks, and what else is drawn
  around it: frames, lines, pictures, words that are only decoration. It is the one new thing
  between the tree and what draws.
- There are two makers of an arrangement. The **stand-in** is code of this project, one small
  function for each menu and game. The **file face** works it out from the tiles of a menu file.
  Which of the two a menu gets is decided when it opens, menu by menu: the file, when the
  installation or a mod has one.

So the question whether the tree of parts needs places and pictures, or the menu files need a tree
of their own, has this answer: **the file has a tree of its own, and it is not a second tree of the
interface.** A menu file needs tiles with traits that follow each other and that scripts name by a
path ([menu-files](../../specs/menus/menu-files.md), C6, C7, C19, C20), and the semantic tree cannot
hold that. But only the tree of parts has the focus, the answers and the words for a screen reader.
The tile tree gives the arrangement and nothing else. The tree of parts gets no places: a place
travels beside it, and only the engine makes one, so the menu of a code mod (D39) still cannot put
anything anywhere on the screen.

## Parts

| Crate | Role | Workspace | Holds | State |
| --- | --- | --- | --- | --- |
| `nvdata-menu` | `domain` | root | A menu file as a document: elements, attributes, entities, files inside files through a seam, the file with several pictures in one, limits, and why a file is refused | new; the name is reserved in [PLAN.md](../PLAN.md) 8.3 |
| `nvdata-font` | `domain` | root | A font file of the game as a table of letters and a picture, and a text measured, broken and set with it | `today` |
| `nvdata-bink` | `domain` | root | A film of the game: the container, and the decoder of picture and sound | new |
| `nvsim-menu` | `domain` | root | The tile tree: tiles, traits, operators, templates and rows, the values that scripts set, paths for scripts. No screen and no device | new; reserved in PLAN 8.3 as the headless tile tree |
| `nvengine-ui` | `domain` | engine | `today`: parts, host, answers, plain text. New: screens, arrangements, the stand-ins, the looks of the two games, bindings, the list of free pictures | grows |
| `nvengine-ui-bevy` | `adapter` | engine | `today`: draws parts. New: draws an arrangement, with pictures and letters from the player's files or the free ones | grows |
| `nvengine-video` | `adapter` | engine | Plays a film on the whole screen or on a surface, with its sound through `nvengine-audio` | new; reserved in PLAN 8.3 |

Four new crates for formats and rules, all without Bevy, so their tests run in the root workspace in
seconds and each can have a fuzz target. `nvsim-menu` is in the family of the simulation because the
plan reserves it there and because scripts read and write tiles; what it holds is not saved and not
hashed (see [scripts](#mods)). The family rules allow every arrow: `nvengine-*` may use `nvdata-*`
and `nvsim-*`, and a `domain` crate uses only `domain` crates.

## The files of the player, kind by kind

Every kind of file that a menu, a loading screen or a film needs: where it is described in public,
what has to be measured on the owner's own files because nobody published it, and what reads it.
A measurement gives numbers and names of fields, never a file or a picture.

| Kind of file | Described in public | To measure on the owner's files | Read by |
| --- | --- | --- | --- |
| Menu files | The tutorial on menu files of the GECK wiki and the pages of the script functions for menus (saved): elements, traits, operators, files in files, templates ([menu-files](../../specs/menus/menu-files.md)). The pages of the Construction Set wiki on the same format are asked for [below](#pages-to-save) | Which elements, traits, operators, entities and files both games use (`menu-folder-inventory`); the size of the screen in their units (`menu-screen-units`); which ids and traits the program fills (`menu-bound-traits`) | `nvdata-menu`, `nvsim-menu` |
| The file that holds several pictures in one | Only the trait that names it | Its lines, as the number and kind of their fields (`menu-folder-inventory`) | `nvdata-menu` |
| Pictures of the interface | The format of the textures is public and is read `today` | How many there are, their sizes and shapes, as counts (`menu-folder-inventory`) | `nvdata-dds`, `nvengine-assets` |
| Fonts | That fonts have numbers, a file each, a height and a height of the line (the function pages). The layout of the file: nothing found | The layout, from the sizes and the regular parts of the files (`menu-font-file-layout`, done: [fonts](../../specs/menus/fonts.md)) | `nvdata-font` `today` |
| The settings files of the game | The function pages name the five colours and the fonts by number | The names of those settings and the values as shipped (`menu-default-colours`) | `nvdata-ini` `today` |
| Loading screens: two kinds of record in the plugins | The function pages: a texture, a type, the colour of the text. The layouts of both records are in this repository as a lead | How many there are of each kind, with a place and with the mark for the first screen; whether the layouts fit every record (the record lane of the system test) | `nvdata-records` `today` |
| Texts of the menus | Game settings that hold a text, and records of messages, both on the GECK wiki | Nothing: the engine shows what the player's plugins hold | `nvdata-records` `today` |
| Sounds and music of the menus | The formats are public and are played `today` | Which record names the music of the first screen, and which traits of menu files name a sound (`menu-folder-inventory`) | `nvengine-audio` |
| Models inside menus, such as the one of the loading screen | The public description of the model format, read `today` | Which menu files name a model, and how many (`menu-folder-inventory`) | `nvdata-nif`, `nvengine-assets` |
| Films | The container in full, the coding of picture and sound in part, on MultimediaWiki ([loading-and-films](../../specs/menus/loading-and-films.md), C13 to C16) | Version, size, rate, sound tracks and folder (`film-container-header`) | `nvdata-bink` |

## From a file to the screen

```mermaid
classDiagram
  direction LR
  class MenuDoc {
    <<nvdata-menu>>
    +root: Element
    +read(bytes, entities, includes, limits) Result~MenuDoc, MenuProblem~
  }
  class Element {
    +kind: Object, Trait, Operator or Include
    +name: String
    +attributes: name, src, trait
    +content: number, text or entity
    +line: u32
  }
  class Includes {
    <<trait, the seam to the files>>
    +open(name) Option~bytes~
  }
  class MenuProblem {
    +line: u32
    +why: not XML, too large, too deep, a circle of files
  }
  class TileTree {
    <<nvsim-menu>>
    +build(doc, screen) TileTree
    +set(path, trait, value)
    +row(template, into, name) TileId
    +click(tile)
    +point(tile)
    +settle(limits) Changed
    +read(path) Option~Value~
  }
  class Tile {
    +kind: menu, rect, image, text, hotrect, nif
    +name: String
    +traits: map of name to Trait
  }
  class Trait {
    +value: Value
    +steps: Vec~Step~
  }
  class Step {
    +operator: copy, add, min, onlyif ...
    +operand: number, text, entity, or src and trait
  }
  class Bindings {
    <<nvengine-ui, data for each menu>>
    +menu: number of the menu
    +binds: part, tile, value to trait, needed
    +rows: list, template, where they go
  }
  class Arrangement {
    <<nvengine-ui>>
    +units: width and height
    +placed: map of NodeId to Placed
    +decor: Vec~Decor~
  }
  MenuDoc *-- Element
  MenuDoc ..> Includes
  MenuDoc ..> MenuProblem
  TileTree *-- Tile
  Tile *-- Trait
  Trait *-- Step
  TileTree ..> MenuDoc : built from
  Bindings ..> TileTree : fills and reads
  Bindings ..> Arrangement : gives
```

A menu opens in these steps:

1. The screen of the menu gives its tree of parts, as for every menu.
2. The engine asks `nvdata-vfs`, through `nvengine-assets`, for the menu file of that number. The
   file that wins may be the game's or a mod's; the engine does not care.
3. `nvdata-menu` reads it and every file that it includes, and refuses what is no menu file. A
   document is kept by the hash of its bytes, so a menu that opens again is not read again.
4. `nvsim-menu` builds the tiles. A template stays aside until a list asks for a row.
5. The **bindings** of the menu say which part of the tree is which tile, and which value of a part
   goes into which trait: the text of a button into the string of a text, the state of a switch into
   a trait of the file's own. A list of the tree makes a row from a template for each of its entries.
6. `settle` works out every trait that depends on something changed. The rectangle, the depth, the
   colour and the picture of each tile then give the arrangement: a bound tile places its part, and
   every other tile that is seen is decoration.
7. A tile that can be clicked and that no part is bound to becomes a button of its own in the tree,
   so that a controller reaches it. This is how the tiles that a mod adds are used.
8. The host and what draws go on as for any menu. A click or a press on a bound part is an answer to
   the screen; on a tile of step 7 it sets `clicked` for one settle, as the file expects.

**The bindings are the part that nobody published.** Which id of a menu means which entry, and which
traits the program fills, is in no public page ([menu-files](../../specs/menus/menu-files.md), C18).
The names and ids are in the player's files, which may be read as data (rung 2), and what changes
them can be watched with documented script functions in the running game (rung 3). Request
`menu-bound-traits` describes the method. It is run menu by menu, by the group that builds the
menu, and its result is a small data file of names and numbers for each game.

A menu file without bindings can be drawn and cannot be filled. So the bindings of a menu are part
of the work on that menu and not a later step, and those of the first screen, the pause and the
settings come first (group M4). In the time between, a menu whose bindings are missing shows its
stand-in, and the run log says which menus those are, with the reason "not built yet" and not
"file missing", so that the two cannot be mistaken for each other. P25 allows this for as long as
the work lasts: the count of menus with bindings is a number that the lab reports for each game,
and a release says which menus still show a stand-in.

**Entities** are words of the program whose numbers are not published, except true and false. The
evaluator keeps one as a name: "left", "the main colour". Only a script that reads such a value as
a number needs the number, and that is an observation of its own when a mod needs it.

## What draws gets

```mermaid
classDiagram
  direction LR
  class Arrangement {
    +units: [f32; 2]
    +placed: map of NodeId to Placed
    +decor: Vec~Decor~
  }
  class Placed {
    +rect: Rect today
    +depth: f32
    +letters: Option~Letters~
    +bare: bool
  }
  class Decor {
    +rect: Rect
    +depth: f32
    +what: Picture, Fill, Frame, Words or Film
  }
  class Picture {
    +from: a path of the game, or a name of the free list
    +cut: Rect
    +repeat: bool
    +tint: Tint
    +solid: u8
  }
  class Letters {
    +font: Role or number of the game
    +tint: Tint
    +set: left, middle or right
    +lines: u16
  }
  class Tint {
    <<enum>>
    Main
    Second
    Computer
    Wrist
    FirstScreen
    Own(Colour)
  }
  class GameLook {
    <<enum>>
    NewVegas
    Fallout3
    Plain
  }
  class Palette {
    +of(look: GameLook) Palette
    +from_settings(ini) Palette
    +colour(t: Tint) Colour
  }
  class Shown {
    <<today>>
    +tree: &UiTree
    +focus
    +arrangement: Option~&Arrangement~
  }
  Arrangement *-- Placed
  Arrangement *-- Decor
  Decor --> Picture
  Placed --> Letters
  Letters --> Tint
  Picture --> Tint
  Palette ..> GameLook
  Shown --> Arrangement
```

- All numbers of an arrangement are in the units of a menu file, for a screen of a fixed height and a
  width that follows its shape (request `menu-screen-units`). What draws scales them.
- A part with a place is drawn there. A part without one goes into the placed part around it, below
  the one before it, as today: the rows of a list need no places of their own.
- `bare` means that the part draws no box of its own: its decoration is its look, as in the two
  games, where an entry is a line of text.
- The five tints are the five colours of the interface that the game has
  ([menu-files](../../specs/menus/menu-files.md), C30). With real files the palette is read from
  the player's settings file; a stand-in has one of ours for each game.
- A renderer that knows no arrangement, such as the plain text of the tests, ignores it and shows
  the tree. So every test of a screen stays a test without a screen.
- `Places`, by which the focus moves, are the rectangles of the arrangement. The host needs no
  change for it.

## The stand-ins

**What was built (#594).** The first screen, the pause, the settings, a question and the loading screen
have a modern look of our own (P22), and everybody gets it. It is nearly white on nearly black; the
one colour of the game is only on what is chosen, what is changed and what says how full something
is. A title is in League Gothic, everything else in Barlow Semi Condensed. The entries keep the
order of the two games and stand at the left, and what there is to know stands in panels at the
right, which go first when the screen is small. The numbers of the look are in one file,
`src/stand_in/modern.rs` of `nvengine-ui`, and the colours in `src/looks.rs`. The look that the rest
of this section describes stays as the choice `original` of `ui.look`.

| Rule of the modern look | How it is kept |
| --- | --- |
| Every text can be read | The contrast is at least 4.5 on what lies behind it, also where a picture is as bright as it can be. A test works it out for each screen, look and shape |
| The part with the focus is seen without its colour | It is a full bar with dark letters, or a row with a frame |
| No text is cut | What is too long ends with three dots, and a title gets smaller first |
| Nothing is made up | A panel is there only for what the simulation says |
| A picture has the tones of the game | Its light goes over into five colours, from nearly black to nearly white, once when it is read |
| Nothing jumps | A picture that is still read is a dark place |
| Whoever wants to be named is named | A picture with a licence that asks for it has the name of its maker beside it |

A stand-in is what a player sees unless a mod brings the file of that menu or the setting asks for the
files of the game (P22). It is also there for a menu that the game does not have (Fallout 3 lacks the
menus that came with New Vegas, and ours for a session are in neither) and for a file that is
refused.

It is a function `standin(menu, look, tree, screen) -> Arrangement` in `nvengine-ui`, one file for
each menu beside its screen. It places by shares of the screen, which is what the specs give, and
it uses only what this project may ship: lines, frames and fills in the tint of the game, the free
pictures and the free fonts. It never imitates a picture of the game.

The first three, as [start-pause-settings](../../specs/menus/start-pause-settings.md) has them;
every place is a hypothesis there until request `menu-layout-start-pause-settings` is answered:

| Menu | Both looks | Differs |
| --- | --- | --- |
| First screen | Entries as bare lines below each other in the right third and the lower half: go on, new game, load, settings, credits, added content, end. A picture fills the screen. The name of the made-up world, or of the engine, at the upper left | Fallout 3: the picture gives way to the next one every few seconds. New Vegas: one stays |
| Pause | The same column at the same place: go on, save, load, settings, help, added content, leave, end. The world behind, darker | none known |
| Settings | The column of the pause at the right; left of it the page that is chosen, as rows with the word at the left and the value at the right. Pages: play, display, sound, controls, then ours | The options of the page for play |

The look `Plain` is the dark card of today. It stays for tests of drawing and for whoever asks for
it with the setting, and it is no longer what a game starts with.

## Which game's look counts

- The game that is played decides. The plan of a start says which one it is: New Vegas, Fallout 3,
  or both in one (#539). What depends on it for the menus is data in the table of that Task and no
  `if` in the code: the numbers of the menus that the game has, the bindings, the names of the
  settings files with the colours and the fonts, and the look of the stand-ins.
- **Fallout 3** has its own menu files, its own bindings and fewer menus
  ([list-of-menus](../../specs/menus/list-of-menus.md), C3 and C4). That the files of the two games
  are built alike, so that one reader and one evaluator serve both, is a hypothesis (C11 there)
  that request `menu-folder-inventory` tests on both installations.
- **Both games in one** (Tale of Two Wastelands) is played with the menu files that its
  installation has, which are those of New Vegas with what that project changed, so it takes the
  bindings of New Vegas, and its stand-ins take the look of New Vegas. This is a hypothesis:
  requests `menu-folder-inventory` and `menu-bound-traits` read such an installation too, and a
  menu whose ids differ there gets bindings of its own.
- A made-up world names its look, and has that of New Vegas when it names none.
- The setting `ui.look` (`auto`, `original`, `new-vegas`, `fallout-3`, `plain`) is for the player who
  wants another one. With `original` the stand-ins are those of the game that is played as this page
  first described them, in one colour. It changes the stand-ins only: files look as they are written.

## Who feeds a menu, and who hears the player

```mermaid
sequenceDiagram
  participant S as Simulation
  participant M as Mirror (D15, D16)
  participant C as Screen of the menu
  participant H as UiHost
  participant F as Tiles or stand-in
  participant D as What draws
  S-->>M: rows and changes of the tick
  M->>C: the rows this menu subscribed to
  C->>H: UiRequest: Open or Update with the tree of parts
  C->>F: the same tree
  F->>D: Arrangement
  H->>D: Shown
  D-->>H: Places
  H-->>C: UiAnswer: the player used a part
  C->>S: a wish: a Command through the gate (D8), a setting, or another menu
```

- A screen subscribes to the rows it shows and gets only those, and after the first time only what
  changed (D16). It keeps what belongs to the menu alone: the page, the filter of a list, the amount
  in the box for a number.
- A screen never changes the game. Taking a thing, an answer in a conversation and a trade are
  commands. A setting goes to `Settings`. Both are refused or applied where they always are.
- Which menu a player has open is state of the simulation, for each player: scripts have blocks
  that run only while one menu is open ([list-of-menus](../../specs/menus/list-of-menus.md), C1),
  and alone, a menu holds the world still. Opening and closing are commands. What is inside the
  menu is not state of the simulation.
- The display while playing is a menu like the others: a screen that is always open, with the
  number 1004.

## Colours and letters

| | With the player's files | Stand-in |
| --- | --- | --- |
| Colours | The five colours from the player's settings file, and what a script sets | Amber for New Vegas and green for Fallout 3, as numbers of ours; request `menu-default-colours` reads the real ones. The wiki's example of a loading text of New Vegas reads 255, 180, 53 |
| What the player changes | As in the game: the colour of the display and of the wrist computer, and how solid the display is ([start-pause-settings](../../specs/menus/start-pause-settings.md), C27) | The same three, as settings `ui.colour.display`, `ui.colour.wrist` and `ui.display-solid` |
| `ui.clear-colours` | Replaces every tint by white on black, and gives the focus a frame | The same |
| Fonts | The font files that the settings file of the game lists by number (C31), read by `nvdata-font` | Three free fonts (#533): one with equal widths for computers and the wrist computer, one for the display, one for headings. Inter stays for every letter that those lack |
| Sharp letters | `ui.letters = game` draws the pictures of the font. `sharp` draws the free font with the width of each letter taken from the game's font, so lines break at the same places. `sharp` is the default above a screen height of 1440 | Always sharp |

A font of the game is an asset like a texture: `nvengine-assets` opens the file that wins, a
converter hands the bytes to `nvdata-font`, and what draws gets the picture with all letters and the
table that says where each one is. The layout of a font file is not published; it was worked out from
counts over the player's own files ([fonts](../../specs/menus/fonts.md)). A font that is missing or refused is
the free one that stands for its number, and what does not fit its line is cut with a mark then. The
sharp letters of the table above are not built: on a high screen the letters of the game are drawn
larger than their picture and are soft (P30).

## Pictures, the first screen and loading screens

**Pictures of the player.** A tile names a texture below the folder of textures, and may name a file
that holds several pictures in one. `nvengine-assets` loads the texture as any other. A missing
picture is drawn as an empty frame in the tint of its tile, not as the magenta squares of a model,
and stands in the report with the mod that should have it.

**Free pictures and fonts.** Somebody collects them now (#533). The engine finds them through one
list in a data file beside them, which this page asks to have these columns, as that Task has them:

```mermaid
classDiagram
  direction LR
  class FreeArt {
    <<nvengine-ui, read from the list at build time>>
    +all() Vec~Art~
    +pick(fits: Fit, seed: u64) Option~Art~
    +credits() Vec~Credit~
  }
  class Art {
    +name: String
    +file: String
    +fits: first screen, loading, Las Vegas, Washington, inside, outside
    +about: String for who cannot see it
    +credit: Credit
  }
  class Credit {
    +words: String
    +licence: String
    +page: address
    +changed: String
  }
  FreeArt *-- Art
  Art --> Credit
```

- A new picture is a file and a row. No code changes, and a test fails when a row has no file, a file
  no row, or a hash that differs.
- The list, the notices under `notices/`, and the credits screen are made from the same rows, so a
  picture cannot be shown without its maker being named.
- **The credits screen** of the engine lists every row with its words, its licence and its page,
  then the notices of ported code and of the sky. With real files it stands behind the credits of
  the game, as a page of its own. A licence that asks for the name near the picture gets it: a
  loading screen and the first screen show the words of the picture in a corner, small.
- The pictures and fonts are in the folder of the program, not inside it, so a build without them
  still runs and shows fills in their place.

**Where free things come from.** Collections that fit the two places and the years in which the
world of the games stopped, the 1940s to the 1960s:

| Collection | Fits | Terms, to be read on the page of each single item |
| --- | --- | --- |
| Library of Congress, prints and photographs | Washington, streets, rooms, cars, signs, advertising | Many items are free of known restrictions; the item says so |
| National Archives of the United States | Washington, the test site, posters of civil defence | Work of the government is in the public domain; items given by others are not always |
| Department of Energy and its Nevada site; Bureau of Reclamation; National Park Service; Geological Survey | The desert, the dam, the test site with its towers and houses, landscapes | Work of the government; the credit they ask for |
| NASA | Skies, the land from above | As for the moon of the sky ([ADR 0059](../adr/0059-the-sky-is-the-real-one.md)) |
| Wikimedia Commons, and museums with open access | Machines, the Strip as it was, anything that the others lack | Only public domain, CC0, CC BY and CC BY-SA, by the licence box of the file |
| Google Fonts; The League of Moveable Type | The three fonts | SIL Open Font License 1.1 or CC0 |

Every file is recorded as the Milky Way of the sky is (`notices/eso-milky-way/`): a notice with the
maker, the words of the credit, the terms and what was changed; the address of the page and of the
file; the size and the SHA-256 before and after the change; and the text of the licence. Not taken:
anything with a condition against commercial use or against changes, the face of a living person as
the subject, a trade mark as the subject, and anything of a game. No notice says or suggests that
a collection supports this project. One tool of the repository gives all pictures the same size,
grain and tint, and can be run again (#533).

**The first screen.** With real files: the menu file of the pause in its state for the first screen,
the loading screens that carry the mark for the first screen as its pictures
([start-pause-settings](../../specs/menus/start-pause-settings.md), C9), and the music that the
game plays there. As a stand-in: the column of entries, and free pictures that fit "first screen"
and the place of the game, each for 12 seconds with a fade of 2. A made-up world can name its own.

**Loading screens.** With real files a loading screen is a record with a picture and a type
([loading-and-films](../../specs/menus/loading-and-films.md), C2 to C5). The screen takes the
records that name the place that is loaded, and when there are none, those that name no place, and
picks one by a number that changes with every loading. The type says what stands beside the
picture: nothing, the progress to the next level, an objective, a tip, or figures. As a stand-in:
a free picture that fits the place (Las Vegas or Washington, inside or outside), one of our own
tips from the table of texts, and the same progress.

| | Rule of the engine |
| --- | --- |
| How long | Until the cells that are shown have ground ([first-playable.md](first-playable.md#starting-a-game)), and at least half a second, so that it does not flash |
| Progress | A turning mark while something loads, and a bar with the share of the files that are in. The original shows the wheel only |
| Fade | A third of a second in and out; none with the setting for less motion |
| Other shapes | The picture keeps its shape and fills the screen from side to side or from top to bottom, with the rest cut; the text stays inside the middle 16:9 |
| Several players | Each machine shows its own. The others play on, and their names stand on the screen of who loads |

## Films

A film is a picture that changes, with sound. `nvengine-video` hands out a texture and a sound, and
two users take them: the menu on top, which shows a film as a `Decor` over the whole screen, and
the scene, which puts it on a surface in the world as the texture of a material.

```mermaid
classDiagram
  direction LR
  class FilmSource {
    <<trait, in nvengine-video>>
    +info() FilmInfo
    +frame(at: Duration) Option~FilmFrame~
    +sound(from: Duration) samples
  }
  class BinkFilm {
    <<on nvdata-bink>>
  }
  class SlideFilm {
    <<a film of this project: pictures, times, fades, slow moves, one sound file>>
  }
  class TestFilm {
    <<coloured fields and a tone, made by code>>
  }
  class FilmPlayer {
    +play(path or name, where: Screen or Surface) FilmId
    +skip(id)
    +state(id) Playing, Ended or Refused
  }
  FilmSource <|.. BinkFilm
  FilmSource <|.. SlideFilm
  FilmSource <|.. TestFilm
  FilmPlayer --> FilmSource
  FilmPlayer ..> SoundRequest : today, the group for films
```

- The sound leads. A frame is shown when its time has come by the clock of the sound, and a frame
  that is late is left out. Without sound the clock of the frame leads.
- A film on the screen keeps its shape, with black beside it. A key, a button or a click ends it,
  unless the game is still loading behind it; then it ends by itself when loading is done.
- A film is presentation. It is neither saved nor hashed. A script that starts one writes an event
  (S3), and each machine plays it. Alone, the world rests while a film fills the screen, as for the
  pause; in a session it does not, and the film can be ended by each player for themselves.
- A film of a mod is a file like every other and wins or loses in `nvdata-vfs`.
- A film that cannot be read is skipped, and the report names it.

**The films of the player are Bink files** ([loading-and-films](../../specs/menus/loading-and-films.md),
C12 to C16). The ways to play them:

| Way | Licence | What a build needs | Cost and risk |
| --- | --- | --- | --- |
| A. A decoder of our own, written from the public description alone | ours | nothing | Not possible today: the description of the picture lacks the tables and the transform, and that of the sound is an outline (C16) |
| B. A decoder in Rust that somebody published as a crate | that of the crate, checked by `cargo deny` | nothing beyond Rust, on all three systems | One dependency. Where its knowledge comes from has to be checked like any source (rule 4), and it must cover the version that the game's files have |
| C. Port the two decoders of FFmpeg to Rust, piece by piece | LGPL-2.1-or-later, which fits; a ledger entry, the notice and a reviewer's note for each piece ([ADR 0048](../adr/0048-third-party-code.md)) | nothing beyond Rust | About 3,000 lines for a porter and a reviewer. Pure Rust, so it has a fuzz target and one build for Linux, macOS and Windows |
| D. Link the libraries of FFmpeg | LGPL-2.1-or-later when built without its GPL parts | Linux: the development packages and `pkg-config`, or a build of FFmpeg in CI. macOS: the same through a package manager, for two kinds of processor. Windows: a prebuilt set or a build with MSYS. All: `clang` for the bindings, and a crate with `unsafe` | Tens of megabytes in every release, a slow and fragile build on the two systems that CI reaches only in the merge queue, and code of another language that reads files of mods |
| E. Start a program `ffmpeg` that the player has, through `nvbase-process` | none of ours | nothing | Works only where the player installed it; nothing for a release, but good enough to look at a film on a developer's machine |

Recommended (P29): first read the heads of the player's films (request `film-container-header`),
which says which version is needed. Then B, when a crate with a fitting licence and a clean origin
covers that version, and C otherwise. D never by default. Until one of them is in, a film of the
game is skipped and the game goes on.

**Our own films** need no decoder at all. A `SlideFilm` is a small data file: free pictures from the
list, how long each stays, how it fades and moves, and one sound file in a format that
`nvengine-audio` plays already. A short opening for a made-up world, and for an installation
without films, is made that way. If moving pictures of our own are ever wanted, a free format with
a decoder in Rust is a decision for then.

## Mods

| A mod | How it reaches the screen |
| --- | --- |
| Replaces a menu file | Its file wins in `nvdata-vfs` like any file. The bindings go by names and ids, so a file that keeps them is filled as the game's is. A part that is `needed` (leave the menu, confirm) and has no tile makes the menu fall back to its stand-in, so nobody is caught in a menu |
| Adds to a menu from inside a file | The element that puts another file in ([menu-files](../../specs/menus/menu-files.md), C23) is followed through the seam `Includes`, so the added file may come from any mod |
| Adds to a menu by a script | The documented functions that put a file or a text into a menu that is in memory (C27) call `TileTree` at the path they name. The menu must be open, as in the game (C26) |
| Is joined to a menu by the tool that mods use for it | Built in, as [PLAN.md](../PLAN.md) section 18 promises: Raul knows which mod brings which file, so the engine gets a list and joins the files itself. The public rules of that tool are not saved yet; its page is asked for below. Two mods that change one part: the later one in the load order wins, which is a hypothesis |
| Has a menu of its own in a file | A menu with a number that no screen knows opens, is drawn, and is driven by scripts only, as the game does for a class that it does not know (C17) |
| Is a code mod (D39) | As today: parts through the host. It gets the tint and the letters of the game played, inside a frame like that of a message box, with the name of the mod above. It gets no places |
| Is the mod configuration menu | Its tiles are in the pause menu and are driven by scripts through traits ([mcm/menu-protocol](../../specs/mcm/menu-protocol.md)). They are tiles of step 7 above |

**Scripts and tiles.** A script that sets a trait writes an event, as for a message (S3), and the
machine of the player it is for applies it to its tile tree. A script that reads a trait needs an
answer inside the step. Alone, the engine hands the simulation, with the input of each tick, the
values of the traits that scripts have asked for, so a replay gives the same answer, as it does for
keys ([engine-side.md](engine-side.md#input)). In a session the machines would differ, and P28
says what happens then.

## Several players

What P9, P17 and P21 need, menu by menu. The rule from [co-op.md](co-op.md) stands: a menu does not
hold the time in a session, a conversation does.

| Menu | Alone | In a session |
| --- | --- | --- |
| Pause | The world rests | The others play on, and the menu says so in a line at its top. The host has one more entry: end the session |
| Conversation | The world rests | Every player is in it and the world rests (P21). A line above the answers names who leads. Each answer shows the votes as small marks with names. The leader chooses; the others vote with the same keys. When the leader leaves, the conversation ends without a choice (P17) |
| Message or question box of a script | Waits for the player | It opens for the acting player (P9), or for everybody when there is none. A box that holds a quest is answered by the first who answers; the others see that it was answered |
| Waiting and sleeping | The time is skipped | A question goes to everybody who is in the session. The box shows who agreed. Time is skipped when all agree, and no answer within the set time is a no |
| Container | The world rests | Both lists change while it is open when another player takes or puts something. The focus stays on the row, or goes to the next one when its thing is gone |
| Trade | The world rests | One player trades with one merchant at a time; a second one reads that the merchant is busy. What is bought goes to the buyer (D38) |
| The wrist computer | The world rests | The world goes on. Things of quests are marked as the group's (P14). The map shows every player |
| Rising a level, making a character | The world rests | Each for themselves, while the others play on |
| Locks and computers | The world rests | The world goes on, and the screen says so before it opens. A lock or a computer has one player at a time |
| Targeting | Time stands or is slow | Not decided: an [open question of the feature map](../research/engine-map-interface-and-mods-2026-12-24.md#open-questions) for the owner |
| Loading | | Each machine for itself, with the names of who still loads |
| Settings | | Each for themselves. A setting of the session can be changed by the host only, and the others read it greyed |

What our engine adds to a file of the game for this (who leads, the votes, the line "the others
play on") has no tile in that file. It is drawn as parts of ours, placed against a bound tile or an
edge of the screen, in the tint and the letters of the menu. The same way serves the name of a mod
above its menu.

## Our settings in the settings menu of the game

The settings of the two games are the base: four pages, play, display, sound and controls
([start-pause-settings](../../specs/menus/start-pause-settings.md), C24 to C29), with the options of
the original in their order.

- **An option of the original that the engine has** is bound to the declared setting behind it: the
  difficulty, the loudness, the keys.
- **An option of the original that the engine does not have yet** stays in its place, greyed, and
  says so in the line at the bottom (P26). So a player finds everything where it was.
- **A setting of ours** goes to the page of the original that its first word belongs to, after the
  options of the original, under a line that says where the additions begin (P27):

  | First word of the setting | Page |
  | --- | --- |
  | `game`, `sim`, `save` | play |
  | `ui`, `render`, `sky`, `window` | display |
  | `audio` | sound |
  | `input` | controls |
  | `session`, `net` | a page of ours, "session", after the four |
  | any other, and those of a mod | a page of ours for the engine, and one for each mod with its name above |

- The size and the quality of the picture are not in the menu of the original
  (a hypothesis, C34 there). Ours are on the page for display.
- With the file of the game, the four pages are its tiles. The rows of ours are rows of a list that
  the engine draws in the same area, in the letters of the file. An added page is the stand-in of a
  page.
- A setting counts when it is changed and is kept at once. The fault of the original, which loses
  a change when the menu is left in another way, is not copied (C17 there).

## A damaged file, and limits

| What is wrong | What happens |
| --- | --- |
| A menu file is no XML, or too large, deep or wound up | It is refused with the line and the reason. The menu shows its stand-in. The run log and Raul's check name the file and the mod (P25) |
| A file that it includes is missing or refused | The menu opens without that piece, and the report says so |
| A trait depends on itself | It is worked out 8 times and keeps its value; the log says it once |
| A picture or a font is missing | An empty frame, or the free font. The game goes on (P6) |
| A needed part has no tile | The stand-in for that menu |
| A script names a path that is not there | The documented answer: a fixed number, and no message ([script/xnvse-ui](../../specs/script/xnvse-ui.md)) |
| A film cannot be read | It is skipped |

Limits of a menu file, as aims: 2 MiB for a file; 80,000 elements for a menu with all its files;
64 levels of elements; 1,000 included files and 8 inside each other; 2,000 rows from one template;
512 pictures; 200,000 steps for one settle. The limits of today for the tree of parts stay.

Speed, as aims on the machine of the benchmarks: a settle of the display while playing, with 1,000
tiles of which 10 changed, in 0.2 ms; a menu that was open before opens in one frame; a menu that
is read for the first time in 50 ms. `nvsim-menu` settles only what depends on a change. What draws
gets only the boxes that are other than before, as today.

## Size, other screens, controllers, reading aloud

- **Size (`ui.size`).** A stand-in grows and shrinks about the corner or the middle that it hangs
  on, and its lists scroll when they do not fit. A menu from a file is laid out for a whole screen,
  so it is scaled as one, up to what still fits; the letters of a `sharp` font can be chosen larger
  still, and a line that then does not fit its tile scrolls sideways while it has the focus.
- **Wide and narrow screens.** The units of a menu file follow the shape of the screen. A file
  that places by the edges of the screen works. A file that assumes a shape, which the original
  shows from 21:9 on as faults, is laid out for 16:9 and stands in the middle; the display while
  playing may use the whole width with the setting `ui.display-wide`.
- **A controller** reaches every bound part and every tile of step 7, because the focus moves by
  rectangles. A prompt shows the key or the button of the device that was used last.
- **A screen reader** gets the sentence of the part with the focus (`spoken`, today), which for a
  tile of step 7 is the text of the nearest text tile in it. Decoration is not read. A picture of
  the free list has its sentence.
- **Less motion** ends fades, the moves of a slide film and the turning mark.

## What is kept of today's code, and what goes

| Today | Then |
| --- | --- |
| `UiModel`, `Node`, `Kind`, `UiTree`, `Limits`, `UiHost`, `UiAnswer`, the mouse, writing, the keyboard on the screen | Kept as they are. `Shown` gets the arrangement |
| `PlainText`, `spoken`, `Texts` | Kept. `Texts` gets the words of the stand-ins |
| `Theme::CALM` and `CLEAR` | `CALM` becomes the look `Plain`. `CLEAR` stays as `ui.clear-colours`. The sizes of a theme hold for parts without a place |
| The dark card with round boxes as the look of the engine | Goes. It is the look `Plain` only |
| `pieces.rs`, which lays parts out below each other | Kept for parts without a place, such as the rows of a list. Drawing an arrangement is new beside it |
| `pause` and `settings_page` in `nvengine-ui-bevy` | Move to the screens of `nvengine-ui` (#499 moves the pause). The settings page keeps making its rows from the declarations |
| Inter | Kept, for the look `Plain` and for letters that the free fonts lack |
| The example `menus` and its pictures | Kept. It gets `--look`, and writes the pictures that the owner looks at |
| The tests of both crates | Kept. A test of drawing counts colours at the places of the arrangement |

## The work

Groups that can be built side by side, in the form of [first-playable.md](first-playable.md#tasks).
Size: S about a day, M two or three parts, L four or more. Needs: `R` the root workspace only, `E`
the engine workspace without a graphics card, `P` it draws.

```mermaid
flowchart LR
  M2[M2 Reader of menu files] --> M3[M3 Tiles and values that follow]
  M3 --> M4[M4 The original files on the screen]
  M4 -- its first part --> M1[M1 Stand-ins of three screens]
  M4 -- its first part --> M7[M7 Films of ours]
  M1 --> M6[M6 First screen, loading, credits]
  M7 --> M8[M8 Films of the game]
  M1 --> M9[M9 to M14: one group for each family of menus]
  M4 --> B[Their bindings, menu by menu]
  M9 --> B
  M3 --> M15[M15 Menus of mods and scripts]
  M4 --> M15
  O[Owner: the requests, the pages] -.-> M5[M5 Fonts of the game] & M8 & B
```

**The order.** First the groups that bring the original menu files to the screen: M2 and M3, which
are filed as one, and beside them the first part of M4, which draws an arrangement. Then the rest
of M4: the first screen, the pause and the settings of both games from the player's files. The
tests of all three are made-up menu files of the same kind, written by the testkit from what
`menu-folder-inventory` counts. M1 gives the same three screens for where there are no files. M1
and M7 follow the first part of M4, and M5 waits only for its request.

**What the owner can look at.** A picture of a menu that is drawn from files of the game is made
from game data and never enters the repository, an issue or a pull request (rule 2 of
[AGENTS.md](../../AGENTS.md)). The owner sees the real menus by starting the engine with the own
installation. The pictures in the repository show made-up menu files and the stand-ins, and the lab
reports numbers for the real ones: tiles, bound parts, and parts without a tile.

| # | Goal | Paths | Waits for | Size | Shows that it works | Needs |
| --- | --- | --- | --- | --- | --- | --- |
| M1 | The stand-ins of the pause, the settings and the first screen in the arrangement and the colours of both games, as pictures, for where there are no files. Parts: the two looks with their palettes and the roles of fonts; the three screens with their stand-ins, the pages of the original settings and ours sorted in | `engine/crates/nvengine-ui/src/look/`, `screens/`, `docs/features/engine-menus.md` | #499 for the folder of screens and the pause; the first part of M4; #533 for pictures and fonts, with fills and Inter until then | M | `--example menus -- --look new-vegas --pictures <folder>` writes six pictures. A test reads that every entry of the spec is there, in its order, inside the screen and clear of the others; one walks each menu with the directions alone; one counts the tint at the places. The shares of the screen are one table of data, guesses until request `menu-layout-start-pause-settings` is answered, and no test holds them fast before that | P |
| M2 | A menu file as a document, written from [menu-files](../../specs/menus/menu-files.md): the reader, its limits and refusals, a writer of made-up files in `nvdata-testkit`, a fuzz target, and the count of request `menu-folder-inventory` as a tool of the lab that gives numbers and names of elements only, for the installations of both games | `crates/nvdata-menu/`, `crates/nvdata-testkit/src/menu/`, `crates/nvdev-lab/` | none | M | A made-up file is written and read back the same. Every refusal names its line. The seeds of the fuzz target run in the check | R |
| M3 | The tile tree: traits, every operator and form of `src` of the spec, the last value wins, templates and rows, values of scripts, clicks, paths for scripts, an end for circles | `crates/nvsim-menu/`, `catalogue/nvengine/ui_menus/` | the document types of M2, as its first small pull request | L | One test for each claim C6 to C24 of the spec. A property test: every made-up file settles. The bench of the aim | R |
| M4 | The original menu files on the screen. Parts, in this order: `Arrangement` and `Shown`, and drawing an arrangement with pictures of the player through `nvengine-assets`; the arrangement from tiles, tiles as buttons, the file of several pictures, the palette from the player's settings; bindings as data for each game; the first screen, the pause and the settings of New Vegas and of Fallout 3 bound; the fall back to a stand-in and the report | `engine/crates/nvengine-ui/src/arrange/`, `tiles/`, `engine/crates/nvengine-ui-bevy/src/`, `specs/menus/` | The first part: nothing. The others: M3; #499 for the screens; #539 for the game; requests `menu-folder-inventory` and `menu-bound-traits` for the three menus, and `menu-screen-units` before a real file stands at its place | L | A made-up first screen, pause and settings page, written by the testkit with the kinds of element that the real ones have, are drawn, filled and walked with a controller. A damaged one shows the stand-in and one line in the log. With the owner's files the lab gives numbers only, for each game: tiles, bound parts, parts without a tile, and bound parts that lie outside the screen, have no size or cover each other, which must be none among those that are shown at the same time | P |
| M5 | The fonts of the game | `specs/menus/`, `crates/nvdata-font/`, `engine/crates/nvengine-assets/src/convert/` | request `menu-font-file-layout`, on the owner's machine | M | A font made by the testkit is read and a line is measured. `sharp` breaks a text at the same places as `game` | R, then E |
| M6 | The first screen with its pictures and music, the loading screen from the records and as a stand-in, the list of free pictures, the credits | `engine/crates/nvengine-ui/src/screens/`, `engine/crates/nvengine-ui/src/art/`, `engine/crates/nvengine-ui-bevy/assets/` (the list only) | M1; #533; #439 for the music | M | A test fails for a row without a file. A made-up world of two places shows a picture that fits each. The credits list every row | E, then P |
| M7 | Films of ours: `FilmSource`, the player, a slide film, the film of the tests, on the screen and on a surface, with sound, ending it | `engine/crates/nvengine-video/`, `engine/crates/nvengine-render/` (the texture of a surface) | #439 for the sound; the first part of M4 for the screen | M | The film of coloured fields plays: a test compares the times of picture and sound, and that ending it frees the file | P |
| M8 | Films of the game: the container from the public description, then the decoder by the way of P29 | `specs/menus/`, `crates/nvdata-bink/`, `ports/ledger/` | request `film-container-header`; the owner's word on P29; M7 | L | Films made by the testkit, with every kind of block and both transforms of the sound that the decoder claims, decode to the pictures they were made from. With real files the lab compares a checksum of each decoded frame and of the sound with what the `ffmpeg` program of the owner gives for the same film (way E), and reports how many agree, never a frame | R, then P |
| M9 | The display while playing: the bars, the compass, the line for what can be used, messages, the target | `engine/crates/nvengine-ui/src/screens/` (one file each, as for all of M9 to M14) | M1; the rows of #506 | L | As for each of M9 to M14: the plain text of every screen from rows made by hand; a walk with the directions alone; the stand-in in both looks as pictures | E |
| M10 | The wrist computer with all pages, repair and weapon parts | as M9 | M1; the rows of things, quests and the map | L | as M9 | E |
| M11 | Container, trade, the box for a number, repair by a merchant, recipes, the wheel for a companion | as M9 | M1; trade and recipes in the simulation | L | as M9 | E |
| M12 | Conversation in the look of the games, reading, waiting and sleeping, with what several players need | as M9 | #499; M1 | M | as M9, for one player, the leader and one who does not lead | E |
| M13 | Making a character, rising a level, surgery and the barber | as M9 | M1; levels in the simulation; #504 for the figure | L | as M9 | E |
| M14 | Locks, computers and their word game, gambling, targeting | as M9 | M1; the rules of each in the simulation, which are not there | L | as M9 | E |
| M15 | Menus of mods: files joined from several mods, the script functions for tiles, the mod configuration menu | `crates/nvsim-menu/`, `crates/nvsim-script/`, `engine/crates/nvengine-ui/src/tiles/` | M3, M4, #436; the owner's word on P28; the page of the tool that joins files | L | Two made-up mods add to one menu in both orders. A made-up script drives a page of options through traits | R, then E |

The bindings of a menu are the last part of its group in M9 to M14, after M4: request
`menu-bound-traits` for that menu, the data file, and a test with a made-up file that has the same
names. Of the 15 groups, 2 are `R` only, 8 end with `E` and 5 with `P`. M9 to M14 share no file,
because every screen is one file.

## Open points

Provisional, and easy to change: P24 (which look counts), P25 (a broken file), P26 and P27 (the
settings), P28 (what a script reads in a session), P29 (the films), P30 (the fonts). They are in the
[README](README.md#decisions) with their alternatives.

For the owner, beside those: what targeting does in a session, which the feature map asks already.

## For observation

Thirteen requests, the last one from 2026-12-27 and the others written with this page, in [specs/observations/](../../specs/observations/).
The first four read the player's files as data; the others are answered by a person at the original
game, with a ruler on the screen or with a documented script function.

| Request | Rung | Answers |
| --- | --- | --- |
| `menu-folder-inventory` | 2 | Which elements, traits, operators, entities and files the menu folders of both games use, as names and counts |
| `menu-font-file-layout` | 2 | How a font file is built |
| `film-container-header` | 2 | Which version, size, rate and sound the films have, and where they lie |
| `menu-default-colours` | 2 | The five colours of the interface as shipped, in both games |
| `menu-screen-units` | 3 | The size of the screen in the units of menu files, at five sizes of the picture; what a circle of traits does; what counts as true |
| `menu-time-and-keys` | 3 | For each menu: whether time stands, which key and button opens and closes it, and what moves through it; and each claim that was inferred from what a plugin changes |
| `menu-settings-options` | 3 | Every option of every page of the settings: its kind, the number of its values, its default |
| `menu-layout-start-pause-settings` | 3 | The places on the first screen, the pause, the lists of saves, the settings, a box and a loading screen |
| `menu-layout-display-while-playing` | 3 | The places of the display, of targeting and of the wheel for a companion |
| `menu-layout-wrist-computer` | 3 | The places on every page of the wrist computer |
| `menu-layout-other-menus` | 3 | The places in the menus for things, talk, the character, locks, computers and games |
| `menu-bound-traits` | 3 | Which id and which trait of a menu the program fills, menu by menu |
| `menu-half-solid-mixing` | 3 | How a menu mixes what is half solid with what is behind it, so how dark a shade and the edge of a letter are |

## Pages to save

Sites that refuse automated readers were not fetched. These pages would answer part of the open
questions; the cells are those of [source-archive.md](../source-archive.md#how-a-session-asks-for-a-page).

| Page | Address | Save into | Tabs or file | Needed for | Why |
| --- | --- | --- | --- | --- | --- |
| Category "Oblivion XML" with its pages on object, property and operator elements, on entities and on the talk page of property elements | `https://cs.uesp.net/wiki/Category:Oblivion_XML` | `cs-wiki/` | every page of the category | `specs/menus/menu-files.md` | The tutorial on menu files points there for hotrect, templates, text in pages and the traits it leaves out |
| Menu Classes; UI Functions; Template; Loading screen; ShowMessage; GetButtonPressed | `https://geckwiki.com/index.php?title=Menu_Classes` and the same form for the others | `geckwiki/` | the page | `specs/menus/list-of-menus.md`, `menu-files.md`, `loading-and-films.md` | The saved pages link them, and they are not in the archive |
| Fallout: New Vegas; Fallout 3 | `https://www.pcgamingwiki.com/wiki/Fallout:_New_Vegas`, `https://www.pcgamingwiki.com/wiki/Fallout_3` | `pcgamingwiki/` | the page | `specs/menus/start-pause-settings.md` | The options of the settings, wide screens, controllers and the folder of the films |
| UIO - User Interface Organizer | `https://www.nexusmods.com/newvegas/mods/57174` | `nexusmods-com/` | description and documentation | `specs/menus/menu-files.md`, group M15 | How a mod names the file that it adds to a menu |
| Fallout Fonts | `https://fallout.wiki/wiki/Fallout_Fonts` | `fallout-wiki/` | the page | #533 | Which published typefaces are near those of the games, for the choice of the free ones |

## Sources

- The manuals of the PC versions of [Fallout: New Vegas](https://store.steampowered.com/manual/22380)
  and [Fallout 3](https://store.steampowered.com/manual/22300), as the store serves them, read
  2026-12-25.
- The GECK wiki, from the saved pages of 2026-11-21: Tutorial: Understanding XML, MenuMode, and the
  pages of the script functions that the specs name.
- MultimediaWiki, read 2026-12-25: [Bink Container](https://wiki.multimedia.cx/index.php/Bink_Container),
  [Bink Video](https://wiki.multimedia.cx/index.php/Bink_Video),
  [Bink Audio](https://wiki.multimedia.cx/index.php/Bink_Audio).
- The merged specs under `specs/tweaks/`, `specs/original-faults/`, `specs/mcm/` and `specs/script/`.
- Not read: the code of any other engine, of a menu mod, of an extender or of FFmpeg, and no menu
  file, font or film of a game. Refused and not fetched: PCGamingWiki and the Construction Set wiki.
