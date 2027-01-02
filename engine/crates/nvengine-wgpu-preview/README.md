# nvengine-wgpu-preview

The real picture beside each option of the picture: what the player had, and what he would get. The engine draws it, with everything that draws the game and with the value itself.

Role: `adapter`. What a player sees of it is in [graphics-previews.md](../../../docs/features/graphics-previews.md).

| Item | Is |
| --- | --- |
| `PreviewPlugins` | The one plugin group of this crate. It comes after those of the backend, of its plants and its particles, and of the menus. |
| `views` | The table that says for each option what its preview shows: from where, at what hour, and in what air |
| `MeasuredFor` | For how long each picture is measured. A test sets it to nothing. |
| `PreviewSystems` | When the camera is turned. Whatever asks from where the scene is seen comes after it. |

## How it is drawn

There is no second camera for the world. While the settings are open, the camera of the scene draws into a picture as large as its place on the page, and a camera of its own draws the menus to where the first one drew before. So all that is on the camera, each effect and each pass, is in the preview without a list of them, and there is never more than one picture of the world in a frame.

1. The focus comes to an option, or its value changes. `Settings::hold_before` puts the value from before in force, and the picture "before" is drawn until every shader is there and it was measured for a quarter of a second.
2. That picture is kept. The value that is tried is in force again, and from now on the picture "after" is drawn in every frame.
3. The focus goes to something that changes nothing that one sees. Then the camera rests.
4. The settings close. The camera, the time of the day and the place get back what they had, and a value that was not applied is dropped.

Until the picture "after" is whole, both sides show the one from before, so nothing flickers.

**In a game** the preview is the world around the player, from his eyes. It stands still behind the pause, so both pictures are of the same moment. Behind the page stays the last picture of the game.

**Without a game** it is the made-up place in `src/landing.rs`: a ferry landing at a lake of which a pond is left, with a road of stones, a long row of lamps, wires, a house with a chimney, a barn with gaps in its wall, a meadow with bushes, a camp fire, and flat hills. Code makes it, with its textures. It is shown through `SceneStage` and `Place` of [nvengine-render](../nvengine-render), so it is drawn as every place of a game is. That file is the one place where another scene can take over: `show.rs` wants the things, the ground, the lamps, the water, the plants and the fire from it, and the height of the ground. The time stands still there, so the two pictures differ only by the option.

## An option of your own

A new option of the picture needs a line in `VIEWS` in `src/views.rs`. Without one, a test fails and says what to write. It reads the code of every crate of the engine, so it needs no graphics driver and finds an option also when no program has its crate yet. The rule for a view: somebody who does not know the word sees at the size of the page what it does. So choose what shows the option best: something thin for edges, the sun behind a roof for rays, a lamp at night for a glow.

| Of a view | Is for |
| --- | --- |
| `needs` | Another option without which this one does nothing: a switch that has to be on (`needs`), or a choice that has to have a word (`needs_word`). While that is not so, the page says what is needed |
| `enlarged` | What is too fine for the page. It shows a part of the picture of the game with each pixel three times as large, and the whole picture on the full screen |
| `compares` | The two values of the test and of the sheet, when the lowest and the highest value of the option say little |
| `weather` | An option that counts in the light of a weather of the game only, a clear one, one with thick clouds, or one with rain. The made-up place has no weather, so its light is taken for one. The lamps in the barn burn too, and one sees them through its gate |
| `is_faint` | What changes a pixel by one step of a screen only, so the test takes that for a difference |
| `turns` | The camera turns slowly to and fro while the view is shown, so that what moves is seen smeared. Both pictures begin their swing at the same moment, so they are seen from the same direction at the same moment. While the page asks for less motion, the camera stands still and the page says so |

`tests/drawn.rs` then looks at whether enough of the picture with the lowest value differs from the one with the highest. This writes both into files, and the page around them:

```sh
cd engine
mise exec -- cargo run -p nvengine-wgpu-preview --example previews -- <folder> only=graphics.god-rays pages=yes
```

With `new-vegas=<data folder>` or `fallout-3=<data folder>` the page is that of your own game. Such pictures show the work of others, so keep them for yourself.
