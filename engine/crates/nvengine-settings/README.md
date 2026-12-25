# nvengine-settings

The settings of the engine. A setting is declared by the crate that uses it, next to its use, and everybody who shows settings reads that one declaration: the settings page, the console and Raul.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#settings).

| Item | Is |
| --- | --- |
| `SettingKey` | The name of a setting with the type of its value. The crate that uses the setting has it as a constant. |
| `SettingDef` | A setting: its name, what it is called, what it does in plain words, its values, its default, when a new value counts (`TakesEffect`), whose it is (`Owner`), and whether it adds something to the picture |
| `SettingDefs` | All of them. Two with one name, a default that is no value of the setting, and an addition to the picture that does not start off are refused. |
| `SettingsDocument` | All of them for a program that shows them, as a versioned document |

The kinds and the values of a setting are those of [nvplay-contract](../../../crates/nvplay-contract): a switch, a whole number in a range, one of a list of words, and a text. So the settings can go into what the engine tells a launcher as they are.

## How to declare a setting

```rust
pub const LAMPS: SettingKey<bool> = SettingKey::new("example.lamps");

SettingDef::switch(LAMPS, "Lamps", "Whether the lamps burn.", false).graphics_addition()
```

A setting belongs to the player and counts at once, unless its declaration says otherwise. A setting that changes what the simulation does is one `of_the_game`: it is saved with the game.
