# Game display and options settings

Summary: show and change a Profile's display settings and game options in the INI files the game reads (`raul-legacy display`, `raul-legacy game show|set`).

The game keeps its options in INI files in the Profile's run folder. `raul-legacy display` shows and changes the four display
settings (window size, window mode, V-sync, frame rate cap). `raul game` shows and changes the larger set of the Game
settings page: display, upscaling, shadow distance, anisotropy, field of view, subtitles, audio, mouse and controls.
`raul-legacy display set` changes only the settings it is given. Both keep every line that is not a mapped option as it was.

## State

The `raul` commands on this page are in `raul-legacy`, the old Toolbox command line, until it and `raul` merge.

Built in the old Toolbox command line (`raul-legacy display`, `raul-legacy game`). Not in the new `raul` program
([raul-commands.md](raul-commands.md)). Two keys (`iAdapter`, `bBorderless`) are shown but never written, because their
meaning for this game is not confirmed (see Limits).

## How to use it

```sh
raul-legacy display show --instance ~/raul/inst --profile Default
raul-legacy display set --resolution 1920x1080 --window windowed --vsync on --frame-rate 60 \
  --instance ~/raul/inst --profile Default
raul-legacy game show --instance ~/raul/inst --profile Default --json
raul-legacy game set --values "$(cat settings.json)" --instance ~/raul/inst --profile Default   # the options to change; the others keep their value
```

`--frame-rate unlimited` removes the cap. `--json` prints one document. `--all-profiles` and `--profile` cannot be used together.

## What happens

- The settings are in the Profile's run folder, `<instance>/run/<profile>`, in `Fallout.ini`, `FalloutPrefs.ini` and
  `FalloutCustom.ini`. A missing line reads as the default.
- `display set` checks the values first: a side must be 320 to 16384 pixels, and a frame rate cap 0 (no limit) to 1000. A
  value out of range is refused and nothing is written.
- A file the change needs may not exist yet (the game makes it at its first start); `Fallout.ini` can be made from
  `Fallout_default.ini`. When a needed file is missing the command refuses and says which file.
- A missing Profile or an Instance that cannot be opened is refused (exit 2) with a code in the JSON document. A file that
  cannot be read or written is reported as such.
- `game set` changes only the options `--values` names; every other option keeps the value the Profile's files hold. With
  `--all-profiles` the named options are written into every Profile, each over its own other options (the `settings` of
  that document are the options named).
- A usage error (an option that needs a value, an unknown option) exits 5; a failed write exits 4.

## Limits and known faults

- Only the keys in the settings page are mapped; a key it does not know is left alone.
- `iAdapter` and `bBorderless` are not written: the model lists them with `written: false` until confirmed.
- The command needs a Profile that has been placed for a launch or has a run folder
  ([profile-launch.md](profile-launch.md)); a missing file is not made.

## Where it lives

- Component page: [raul](../components/raul.md).
- Crates: [`raul-core`](../../crates/raul-core/) (`display`, `game_settings`, `game_ini`), [`raul-cli-legacy`](../../crates/raul-cli-legacy/src/display.rs) (`display.rs`, `game.rs`).
- Tests: `crates/raul-cli-legacy/tests/display.rs` and `game.rs`; unit tests of `raul-core`.
