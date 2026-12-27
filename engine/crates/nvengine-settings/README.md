# nvengine-settings

The settings of the engine. A setting is declared by the crate that uses it, next to its use, and everybody who shows settings reads that one declaration: the settings page, the console and Raul.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#settings).

| Item | Is |
| --- | --- |
| `SettingKey` | The name of a setting with the type of its value. The crate that uses the setting has it as a constant. |
| `SettingDef` | A setting: its name, what it is called, what it does in plain words, its values, its default, when a new value counts (`TakesEffect`), whose it is (`Owner`), and whether it adds something to the picture |
| `SettingDefs` | All of them. Two with one name, a default that is no value of the setting, and an addition to the picture that does not start off are refused. |
| `SettingsDocument` | All of them for a program that shows them, as a versioned document |
| `Settings` | Every setting with the value in force and the value that somebody chose. The two differ until a new value counts. |
| `SettingsFile` | The file with what the player chose, `engine-settings.toml` |
| `SettingsPlugins` | The one plugin group of this crate. It keeps `Settings` as a resource and writes the file after a change. |
| `declare`, `use_file` | How a plugin declares its settings, and how whoever starts the engine says where the file is |

The kinds and the values of a setting are those of [nvplay-contract](../../../crates/nvplay-contract): a switch, a whole number in a range, one of a list of words, and a text. So the settings can go into what the engine tells a launcher as they are.

## How to declare a setting

```rust
pub const LAMPS: SettingKey<bool> = SettingKey::new("example.lamps");

declare(app, [SettingDef::switch(LAMPS, "Lamps", "Whether the lamps burn.", false).graphics_addition()]);
```

Call `declare` in the plugin that uses the setting. A fault in a declaration is a fault in the code, so the engine does not start with it.

A setting belongs to the player and counts at once, unless its declaration says otherwise. A setting that changes what the simulation does is one `of_the_game`: it is saved with the game.

`Settings::get` gives the value in force. Read it when you need it and keep no copy; what is expensive to make from settings can be made again when `Settings::revision` is another one. `Settings::set` chooses a new one and answers when it counts.

A preset, such as a look of [nvengine-looks](../nvengine-looks), sets many settings at once with `Settings::give`. A given value takes the place of the default and never that of a choice. It is in no file, because the next start works it out again. It is for settings of the player that count at once.

**A value can be tried before it is chosen.** `Settings::try_out` puts it in force, and nobody has chosen it: it is in no file and `is_chosen` knows nothing of it. `take_tried` makes a choice of all that is tried, and `drop_tried` brings back what was there. Only a setting of the player that counts at once can be tried, which `can_try` says. `hold_before` puts the value from before in force for a moment, so that a preview can draw both.

## The file of the player

`engine-settings.toml` has what the player chose, and nothing else. A setting that is not in it has its default, also when a later engine has another default.

- **Whoever starts the engine says in which folder it is.** It is one file for all games on the machine, so it is never in the folder of an Instance or of the saves. It is not the `settings.toml` or the `config.toml` of Raul, and it has nothing to do with the settings of the original game.
- **It is written after a frame in which somebody chose something**, by a task beside the frames, so no frame waits for the disk. What is chosen while it writes comes with the next write, and the engine does not end before everything is there. When a write fails, the run log says so. The next change tries again, and so does the end of the engine.
- **It is written whole**, so a crash or a full disk leaves the old one.
- **It loses nothing that the player did not change.** A name that nobody knows can be of a mod that is not there now, and a value that does not fit can be of a newer engine. Both stay in the file, `Settings::left_aside` names them, and the default counts. The run log has them too. Comments and the order of the lines are not kept.
- **A setting of the game is refused in it**, because every save has its own value. It is named in the same way.
- **A file that cannot be read** is kept as `engine-settings.toml.damaged` when the next change is written.
- **A file of a newer engine** is not read and never replaced. Changes then hold until the engine ends.
