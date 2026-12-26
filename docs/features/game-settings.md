# Game display and options settings

Summary: show and change a Profile's display settings and game options in the INI files the game reads (`raul settings display`, `raul settings game`).

The game keeps its options in INI files in the Profile's run folder. `raul settings display` shows and changes the four
options of the picture: the size, full screen or a window, the wait for the display (V-sync) and the frame rate limit.
`raul settings game` shows and changes all of them: these four, upscaling, the look, shadow distance, anisotropy, field
of view, subtitles, audio and mouse. Both change only the options they are given. For Fallout 3 there are fewer
([below](#fallout-3)).

## State

Built. Two keys (`iAdapter`, `bBorderless`) are never written, because their meaning for this game is not confirmed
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

`--all-profiles` and `--profile` cannot be used together.

## What happens

- The settings of New Vegas are in the Profile's run folder, `<instance>/run/<profile>`, in `Fallout.ini`, `FalloutPrefs.ini` and
  `FalloutCustom.ini`.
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

## Fallout 3

Fallout 3 is played by its own engine, so its settings are where that engine reads them: in the Profile when `local-settings` is on
([Profile switches](profile-launch.md)), else in the Wine prefix of the Instance. Start the game once, so that the files are there. On
Windows the game reads them in your own Documents, which Raul does not change, and the command says so.

| Option | Line `[documented]` |
| --- | --- |
| `--resolution` | `FalloutPrefs.ini [Display] iSize W`, `iSize H` |
| `--window` | `FalloutPrefs.ini [Display] bFull Screen` |
| `--vsync` | `Fallout.ini [Display] iPresentInterval` |
| `--anisotropy` | `FalloutPrefs.ini [Display] iMaxAnisotropy` |
| `--fov` | `Fallout.ini [Display] fDefaultFOV` |
| `--subtitles` | `FalloutPrefs.ini [GamePlay] bGeneralSubtitles` |
| `--sensitivity` | `FalloutPrefs.ini [Controls] fMouseSensitivity` |
| `--invert-y` | `FalloutPrefs.ini [Controls] bInvertYValues` |

The source is the list of the [default values of every line](https://stepmodifications.org/forum/topic/8957-fallout-3-default-values-for-all-valid-ini-settings/)
of these files. The other options are not in it, so Raul refuses them for Fallout 3 (exit 2), names them and changes nothing.

## Limits and known faults

- Only the keys in the settings page are mapped; a key it does not know is left alone.
- `iAdapter` and `bBorderless` are not written: the model lists them with `written: false` until confirmed.
- The commands need a Profile that has been placed for a launch or has a run folder
  ([profile-launch.md](profile-launch.md)); a missing `FalloutPrefs.ini` is not made.

## Where it lives

- Component page: [raul](../components/raul.md).
- Crates: [`raul-core`](../../crates/raul-core/) (`display`, `game_settings`, `game_ini`), [`raul-jobs`](../../crates/raul-jobs/src/settings/) (`settings`).
- Tests: unit tests of `raul-jobs` (`settings/game.rs`) and of `raul-core` (`game_settings/change.rs`).
