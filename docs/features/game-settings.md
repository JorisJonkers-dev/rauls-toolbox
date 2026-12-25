# Game display and options settings

Summary: show and change a Profile's display settings and game options in the INI files the game reads (`raul settings display`, `raul settings game`).

The game keeps its options in INI files in the Profile's run folder. `raul settings display` shows and changes the four
options of the picture: the size, full screen or a window, the wait for the display (V-sync) and the frame rate limit.
`raul settings game` shows and changes all of them: these four, upscaling, the look, shadow distance, anisotropy, field
of view, subtitles, audio and mouse. Both change only the options they are given.

## State

Built in the new `raul` program. The older commands `raul-legacy display` and `raul-legacy game` stay until the two command
lines merge. Two keys (`iAdapter`, `bBorderless`) are never written, because their meaning for this game is not confirmed
(see Limits).

## How to use it

```sh
raul settings display show                      # the current Instance and its active Profile
raul settings display set --resolution 1920x1080 --window windowed --vsync on --frame-rate 60
raul settings game show --profile Default --json
raul settings game set --fov 90 --subtitles on --dry-run    # only show what would change
raul settings game set --volume 60 --all-profiles
```

The options of `raul settings game set`:

| Option | Values |
| --- | --- |
| `--resolution` | `<width>x<height>`, each 320 to 16384 pixels |
| `--window` | `fullscreen`, `windowed` |
| `--vsync`, `--upscaling`, `--subtitles`, `--music`, `--mouse-acceleration`, `--vertical-match`, `--invert-y` | `on`, `off` |
| `--frame-rate` | 0 (no limit) to 1000 |
| `--look` | `original`, `modern` |
| `--shadow` | 1 (near) to 5 (very far) |
| `--anisotropy` | 1 (off), 4, 8, 16 |
| `--fov` | 60 to 110 degrees |
| `--volume` | 0 to 100 |
| `--sensitivity` | 1 to 10, in steps of 0.1 |

The older commands:

```sh
raul-legacy display show --instance ~/raul/inst --profile Default
raul-legacy display set --resolution 1920x1080 --window windowed --vsync on --frame-rate 60 \
  --instance ~/raul/inst --profile Default
raul-legacy game show --instance ~/raul/inst --profile Default --json
raul-legacy game set --values "$(cat settings.json)" --instance ~/raul/inst --profile Default   # the options to change; the others keep their value
```

| Old | New |
| --- | --- |
| `raul-legacy display show`, `set` | `raul settings display show`, `set` |
| `--frame-rate unlimited` | `--frame-rate 0` |
| `raul-legacy game show`, `set --values <json>` | `raul settings game show`, `set` with an option for each value |

`--all-profiles` and `--profile` cannot be used together.

## What happens

- The settings are in the Profile's run folder, `<instance>/run/<profile>`, in `Fallout.ini`, `FalloutPrefs.ini` and
  `FalloutCustom.ini`. The old commands show a missing line as Raul's own default.
- `raul settings ... set` shows each line that would change with its old and its new value, such as
  `FalloutPrefs.ini [Display] iSize W: 1920 -> 1280`, and asks first. It holds the lock of the Instance, so it does not
  run while the game does. An option that has the value already changes nothing.
- Only the lines of the options that are named are written; every other byte of the files stays. When one file cannot be
  written, those before it are put back.
- Only files in the folder of the Profile are written. When that folder or a file in it is a link to somewhere else, the
  command refuses, because those may be the settings of another program.
- `raul settings ... show` prints the words that `set` takes. An option without a line in the files is `(not set)`: the
  game then uses its own value `[hypothesis]`. A value that Raul does not know is shown as the file says it.
- A value out of range is refused (exit 2) and nothing is written.
- A file the change needs may not exist yet (the game makes it at its first start); `Fallout.ini` can be made from
  `Fallout_default.ini`. When a needed file is missing the command refuses and says which file. With `--all-profiles` a
  Profile without its files is named and left alone, and the others are changed. When one Profile cannot be written, the
  Profiles before it keep their new values, and the message says so.
- A missing Profile or an Instance that cannot be opened is refused (exit 2). A usage error (no option, an unknown option,
  a size that is no size) exits 5; a failed write exits 4.
- `raul-legacy game set` writes a line for every option: one that `--values` does not name gets the value that was read,
  or Raul's own default when the files had no line for it.

## Limits and known faults

- Only the keys in the settings page are mapped; a key it does not know is left alone.
- `iAdapter` and `bBorderless` are not written: the model lists them with `written: false` until confirmed.
- The commands need a Profile that has been placed for a launch or has a run folder
  ([profile-launch.md](profile-launch.md)); a missing `FalloutPrefs.ini` is not made.

## Where it lives

- Component page: [raul](../components/raul.md).
- Crates: [`raul-core`](../../crates/raul-core/) (`display`, `game_settings`, `game_ini`), [`raul-jobs`](../../crates/raul-jobs/src/settings/) (`settings`), [`raul-cli-legacy`](../../crates/raul-cli-legacy/src/display.rs) (`display.rs`, `game.rs`).
- Tests: unit tests of `raul-jobs` (`settings/game.rs`) and of `raul-core` (`game_settings/change.rs`); `crates/raul-cli-legacy/tests/display.rs` and `game.rs`.
