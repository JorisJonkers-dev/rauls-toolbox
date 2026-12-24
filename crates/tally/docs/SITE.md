# The progress site

`tally site` writes the progress of all catalogues into one folder.

```sh
tally site --out site --results tally-results.json
```

| Option | Meaning |
| --- | --- |
| `--out <dir>` | The site folder. Everything goes into `<dir>/progress/`, and nothing else in `<dir>` is touched |
| `--results <file>` | The test results (`tally ingest`). Without them no feature is proven |

## Files

`<theme>` is `light` or `dark`. The names are fixed: the README and the pages workflow link to them.

| Path in `<dir>/progress/` | What it is |
| --- | --- |
| `<track>-<theme>.svg` | One bar: the track |
| `<track>/capabilities-<theme>.svg` | A bar per capability |
| `<track>/<capability>/feature-sets-<theme>.svg` | A bar per feature set |

A track without a feature has the first picture only. A capability without a feature has none.

## Pictures

- The stages are "Not built", "Built", "Tested" and "Proven on Linux, Windows and macOS".
- A bar shows its four stages from the most done on the left, and "n of m" next to its name. A bar with a total of 0
  says "0 of 0" and has no filled part.
- Under a bar, only when the number is not 0: "n need the game to prove" and "n work another way".
- A picture has no background, a title and a description in words. It shows no id.
- The colours are in `src/palette.rs`. Its tests compute their contrast on light and dark pages and the distance
  between every two stages, also with each kind of colour blindness.
