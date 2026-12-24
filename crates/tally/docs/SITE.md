# The progress site

`tally site` writes the progress of all catalogues into one folder.

```sh
tally site --out site --date 2026-12-24 --results tally-results.json --history old/history.json
```

| Option | Meaning |
| --- | --- |
| `--out <dir>` | The site folder. Everything goes into `<dir>/progress/`, and nothing else in `<dir>` is touched |
| `--date <YYYY-MM-DD>` | The day the counts are of. tally reads no clock |
| `--results <file>` | The test results (`tally ingest`). Without them no feature is proven |
| `--history <file>` | The series so far, usually `progress/history.json` of the site that is live now. Leave it out only to start a new series: a file that is named and cannot be read is an error, so that no day is lost by accident |

## Files

`<theme>` is `light` or `dark`. The names are fixed: the README and the pages workflow link to them.

| Path in `<dir>/progress/` | What it is |
| --- | --- |
| `history.json` | The counts of each day |
| `<track>-<theme>.svg` | One bar: the track |
| `<track>/capabilities-<theme>.svg` | A bar per capability |
| `<track>/trend-<theme>.svg` | The counts over time |
| `<track>/<capability>/feature-sets-<theme>.svg` | A bar per feature set |

A track without a feature has the first picture only. A capability without a feature has none.

## Pictures

- The stages are "Not built", "Built", "Tested" and "Proven on Linux, Windows and macOS".
- A bar shows its four stages from the most done on the left, and "n of m" next to its name. A bar with a total of 0
  says "0 of 0" and has no filled part.
- Under a bar, only when the number is not 0: "n need the game to prove" and "n work another way".
- The trend shows the features of today: every day is drawn as its share of the total of today, so a feature that is
  added lowers the whole line evenly. What was not known on a day was not built either. A day holds until the next one.
- A picture has no background, a title and a description in words. It shows no id.
- The colours are in `src/palette.rs`. Its tests compute their contrast on light and dark pages and the distance
  between every two stages, also with each kind of colour blindness.

## `history.json`

Schema `tally-history.v1`: one entry per day, the oldest first. It holds counts, never shares.

```json
{
  "schema": "tally-history.v1",
  "days": [
    {
      "date": "2026-12-24",
      "results": false,
      "tracks": {
        "engine": {
          "not_built": 0,
          "built": 0,
          "tested": 0,
          "proven": 0
        },
        "raul": {
          "not_built": 1,
          "built": 1,
          "tested": 0,
          "proven": 0
        }
      }
    }
  ]
}
```

A later run of the same day replaces its entry. A day before the last one is refused. To draw a trend, divide the counts
of every day by the total of today, so a feature that is added lowers the whole line evenly. A day without results has
no proven features, because nobody knows them.
