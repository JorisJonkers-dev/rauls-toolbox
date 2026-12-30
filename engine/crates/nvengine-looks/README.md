# nvengine-looks

The two looks of the picture and its four steps of quality. A look says what is drawn, a step how fine. Both are settings of the player, and what they mean is one table: for each look and step the value of every setting that they set.

Role: `adapter`. The design is in [graphics.md](../../../docs/design/graphics.md#the-two-looks-and-the-four-presets).

| Item | Is |
| --- | --- |
| `LooksPlugins` | The one plugin group of this crate |
| `Look`, `Quality` | `original` and `enhanced`; `low`, `medium`, `high` and `ultra` |
| `LOOK`, `QUALITY` | The settings `graphics.style` and `graphics.preset`. They start as `original` and `high`, which is the picture without this crate. |
| `Line`, `add_line` | The line of one setting in the table, from the crate that declares it |
| `Table::faults` | Everything that is wrong with the table, for a test |
| `Looks` | Which look and step are shown now. `switch` shows the other look and changes no setting; the key F8 does the same. |
| `Costs`, `Cost` | What each effect costs on the graphics card, by the part that draws it and by the setting beside which it can be shown |

## A line

```rust
declare(app, [SettingDef::number(GLOW, "Glow", "How strong bright things glow.", 0..=100, 0).graphics_addition()]);
add_line(app, Line::of(GLOW).beautiful([30, 40, 50, 50]));
```

The values are those for low, medium, high and ultra. Where a look has none, the setting has its default. So nobody edits this crate for a new effect, and a look never names a setting that is not there.

- **An addition to the picture has no value in the original look.** `Table::faults` finds one that has.
- **A setting of the game, and one that counts later, cannot be in the table**, because a look changes nothing in the game and is seen at once.
- Two lines are here, for crates that do not know this one: `world.cells-around` with 2, 3, 4 and 6 cells, and `ui.display-shade`, which is on in the enhanced look. A test of `nvengine-app` checks both names against a whole game.

## Which value counts

1. What the player chose for this setting.
2. What the table says for the look and the step.
3. The default.

So a player who switches one effect on by hand has it in the original look too. A comparison with the original game runs with the original look and without such a change.

The table goes to the settings with `Settings::give` ([nvengine-settings](../nvengine-settings)). So who draws reads `Settings::get` as always, a single change of the player stays with every look and step, and the file of the player has only what the player chose. It happens before the first frame, and in each frame between the input and the ticks.

## Before and after

The key F8, or another one that the player chose for `graphics.toggle-style`, shows the other look while playing, and the next time the first one again. Nothing is written, so the next start has the look of the settings. Who chooses another look on the page of settings meanwhile sees that one.

The step stays the same, and so does every single change. Both looks have it.

## What an effect costs

Whoever draws an effect writes its time into `Costs`; [nvengine-wgpu-screen](../nvengine-wgpu-screen#what-an-effect-costs) does it for everything on the screen. An effect that is off is not listed. One that is on and was not measured says so and is never shown as a zero, and neither is a part of which one effect was not measured.

## Tests

The tests need no graphics card. They press the key, read the file of the player, and compare what a backend is given of the made-up street with and without this crate. `every_line_of_the_table_names_a_setting_that_takes_its_values` is for the lines that are here, and `tests/table.rs` of [nvengine-wgpu-screen](../nvengine-wgpu-screen) looks at those of every folder there.

## Open

- `nvengine-app` does not list `LooksPlugins` yet.
- The page of settings shows the two settings by their declarations. It does not show `Costs` yet.
- The first look of a new installation is one constant in `src/look.rs` (P47).
