# The progress site

`tally site` writes the progress pages of all catalogues into one folder: the data, the pictures and plain HTML pages
that work without JavaScript. The Vue site shows the same pages from the same data (ADR 0058), at the same addresses.

```sh
tally site --out site --date 2026-12-24 --results tally-results.json --history old/history.json
```

| Option | Meaning |
| --- | --- |
| `--out <dir>` | The site folder. Everything goes into `<dir>/progress/`, and nothing else in `<dir>` is touched |
| `--date <YYYY-MM-DD>` | The day the counts are of. tally reads no clock |
| `--results <file>` | The test results (`tally ingest`). Without them no feature is proven |
| `--history <file>` | The series so far, usually `progress/history.json` of the site that is live now. It takes the place of the one that `<dir>` has already. Without it, that one goes on, and an empty folder starts a new series. A history that cannot be read is an error, so that no day is lost by accident |

## Files and addresses

Every link inside is relative, so the folder works under any base path. `<theme>` is `light` or `dark`. The names are
fixed: the README and the pages workflow link to them.

| Path in `<dir>/progress/` | What it is |
| --- | --- |
| `progress.json` | The state of today, all levels |
| `history.json` | The counts of each day |
| `style.css` | The look of the pages, with the colours of the pictures |
| `index.html` | The tracks |
| `<track>-<theme>.svg` | One bar: the track |
| `<track>/index.html` | A track |
| `<track>/capabilities-<theme>.svg` | A bar per capability |
| `<track>/trend-<theme>.svg` | The counts over time |
| `<track>/<capability>/index.html` | A capability and the table of its features |
| `<track>/<capability>/feature-sets-<theme>.svg` | A bar per feature set |
| `tooling/index.html` | The project's own tools, linked from the foot of every page only |

The row of a feature in the table of a capability has the HTML id `<catalogue>.<feature id>`, so
`progress/raul/play/#app.play.launch.start` links to one feature.

A track without a feature has only its page and the picture of its bar. A capability without a feature has no file.
A file that an earlier run wrote and this one does not write stays, so publish an empty folder that was written once.

## `progress.json`

Schema `tally-progress.v1`, the same document as `tally report --tracks --depth 3`, with the date. The examples here are
what a small test repository gives; a test compares them.

```json
{
  "schema": "tally-progress.v1",
  "tool": "tally 0.0.0",
  "date": "2026-12-24",
  "results": false,
  "tracks": [
    {
      "id": "raul",
      "title": "Raul",
      "summary": "The mod manager.",
      "counts": {
        "total": 3,
        "not_built": 2,
        "built": 1,
        "tested": 0,
        "proven": 0,
        "usable": 1,
        "works_another_way": 1,
        "needs_game": 1
      },
      "catalogues": [
        {
          "id": "app",
          "name": "The app"
        }
      ],
      "empty_catalogues": [],
      "capabilities": [
        {
          "id": "play",
          "title": "Play",
          "summary": "Start the game with your mods.",
          "counts": {
            "total": 3,
            "not_built": 2,
            "built": 1,
            "tested": 0,
            "proven": 0,
            "usable": 1,
            "works_another_way": 1,
            "needs_game": 1
          },
          "feature_sets": [
            {
              "id": "play.launch",
              "catalogue": "app",
              "title": "Starting the game",
              "counts": {
                "total": 3,
                "not_built": 2,
                "built": 1,
                "tested": 0,
                "proven": 0,
                "usable": 1,
                "works_another_way": 1,
                "needs_game": 1
              },
              "features": [
                {
                  "id": "play.launch.start",
                  "title": "Start the game",
                  "stage": "built",
                  "needs_game": true,
                  "ported_from": "old-launcher"
                },
                {
                  "id": "play.launch.shortcut",
                  "title": "Make a shortcut",
                  "stage": "not_built",
                  "works_another_way": true,
                  "reach": "old programs"
                },
                {
                  "id": "play.launch.resume",
                  "title": "Go on from the last save",
                  "stage": "not_built",
                  "later": true
                }
              ]
            }
          ]
        }
      ]
    },
    {
      "id": "engine",
      "title": "Engine",
      "counts": {
        "total": 0,
        "not_built": 0,
        "built": 0,
        "tested": 0,
        "proven": 0,
        "usable": 0,
        "works_another_way": 0,
        "needs_game": 0
      },
      "catalogues": [],
      "empty_catalogues": [],
      "capabilities": []
    }
  ],
  "sources": [
    {
      "id": "old-launcher",
      "name": "old-launcher",
      "license": "MIT",
      "counts": {
        "total": 1,
        "not_built": 0,
        "built": 1,
        "tested": 0,
        "proven": 0,
        "usable": 1,
        "works_another_way": 0,
        "needs_game": 1
      }
    },
    {
      "name": "Own work",
      "counts": {
        "total": 2,
        "not_built": 2,
        "built": 0,
        "tested": 0,
        "proven": 0,
        "usable": 0,
        "works_another_way": 1,
        "needs_game": 0
      }
    }
  ],
  "tooling": [
    {
      "id": "checker",
      "name": "The checker",
      "counts": {
        "total": 1,
        "not_built": 0,
        "built": 1,
        "tested": 0,
        "proven": 0,
        "usable": 1,
        "works_another_way": 0,
        "needs_game": 0
      },
      "feature_sets": [
        {
          "id": "rules.list",
          "catalogue": "checker",
          "title": "Rules",
          "counts": {
            "total": 1,
            "not_built": 0,
            "built": 1,
            "tested": 0,
            "proven": 0,
            "usable": 1,
            "works_another_way": 0,
            "needs_game": 0
          },
          "features": [
            {
              "id": "rules.list.links",
              "title": "Find a broken link",
              "stage": "built"
            }
          ]
        }
      ]
    }
  ],
  "without_track": []
}
```

| Key | Meaning |
| --- | --- |
| `date` | The day of the counts, `YYYY-MM-DD`. `tally report --tracks` has none |
| `results` | Whether test results were given. When false, nothing can be proven, and a page says so |
| `tracks[]` | Every track of `tracks.toml`, in its order, also one without a feature |
| `capabilities[]` | In the order of `tracks.toml`; one without a feature is left out |
| `summary` | One line for a card. Optional |
| `counts` | `total` is the sum of the four stages; `usable` is built or further, the n of "n of m", where m is `total`. `works_another_way` is part of `not_built`; `needs_game` is part of `built` and `tested` |
| `catalogues[]`, `empty_catalogues[]` | Which catalogues give the counts, and which name the track without a feature in the total. `name` is optional |
| `feature_sets[]` | `id` is unique together with `catalogue` |
| `features[]` | `stage` is `not_built`, `built`, `tested` or `proven`. `later`, `works_another_way` and `needs_game` are there only when true. `reach` is there only for a feature that works in the old programs only, and is then `old programs` |
| `sources[]` | Where the code of the features of the tracks came from: `id` and `name` are the id of the source in `ports/sources.toml`, `license` is its licence there, and `counts` follow the stages and the rule of totals of the tracks. The project's own work is the last row, with the name `Own work` and no `id` and `license`. A source without a feature in a total has no row; the others come with the most features first |
| `features[].ported_from` | The source the code came from ([the catalogue format](FORMAT.md)); absent for the project's own work |
| `tooling[]` | The catalogues of the project's own tools: `id`, `name`, `counts`, `feature_sets[]` |
| `without_track[]` | Catalogues that are in no count of the document |
| `broken[]` | Those of `without_track` that have a mistake. Left out when there is none |

A reader of the document ignores keys it does not know. A change that would break one gets a new schema name.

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
          "not_built": 2,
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

`tally site` writes no plain page for the sources. The Vue site has one, made from `sources[]` and the features.

## What a page shows

Both sites use the same words and the same order.

- The stages are "Not built", "Built", "Tested" and "Proven on Linux, Windows and macOS", in this order in a legend.
- A bar shows its four stages from the most done on the left, and "n of m" next to its name. A bar with a total of 0
  says "0 of 0" and has no filled part.
- Under a bar, only when the number is not 0: "n need the game to prove" and "n work another way".
- The table of a capability lists the features that are not built first, then built, tested and proven; inside a stage
  they keep the order of the document. The stage of a deferred feature reads "Not built, later".
- Next to the stage of a feature, when it holds: "Works in the old programs", "Works another way" and "Needs the game to
  prove".
- No page shows an id, or the name of a file, a crate or a function. Titles come from the catalogues.
- Without results a page says "No test results yet, so nothing counts as proven".
- A `summary` of `tracks.toml` stands under its title. The page of the project's own tools is linked from the foot only.

## Pictures

- The trend shows the features of today: every day is drawn as its share of the total of today, so a feature that is
  added lowers the whole line evenly. What was not known on a day was not built either. A day on which more was
  built than there is today fills the picture. A day holds until the next one.
- A picture has no background, a title and a description in words. It shows no id.
- The colours are in `src/palette.rs`. Its tests compute their contrast on light and dark pages and the distance
  between every two stages, also with each kind of colour blindness.
