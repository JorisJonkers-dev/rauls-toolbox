# nvsim-almanac

The sky as it really is. For a date, a time and a place on Earth this crate says where the sun, the moon, the planets and the stars are, and how the moon looks. The engine draws its sky from it.

Role: `domain`. No file, no clock, no process, and no other crate.

```rust
use nvsim_almanac::{Civil, NotADate, Place, Sky, altitude};

fn is_it_night() -> Result<bool, NotADate> {
    // Half past nine in the evening of 19 October 2281, by the clocks of Las Vegas.
    let date = Civil::new(2281, 10, 19, 21.5 * 3600.0)?;
    let sky = Sky::at(date, Place::LAS_VEGAS);
    Ok(altitude(sky.sun.direction) < 0.0)
}
```

| Item | Is |
| --- | --- |
| `Civil` | A date of the Gregorian calendar and the seconds since midnight, in the standard time of a place. There is no summer time. `from_game` makes it from a date of the game |
| `Place` | Latitude, longitude and time zone. `WASHINGTON` and `LAS_VEGAS` are the places of the two games, and `Place::named` finds one by its word |
| `Sky` | Sun, moon and the five planets that an eye can see, as the place sees them, and the turn from the fixed stars to its horizon |
| `Body` | Direction, distance, half of the size, and brightness |
| `Moon` | A `Body`, and how much is lit, its age, the name of its phase, its libration, the angles of its axis and of its lit side, and the turn that puts a map of the moon on a ball |
| `stars` | The 8,266 stars down to magnitude 6.5 in a year, each with its direction, brightness, colour, and for 89 of them the name |
| `Moment` | The same instant without a calendar, for a step through time and for comparisons |
| `refracted` | Where something seems to be through the air |

## Frames and units

- **A direction has the length 1, with x to the east, y up and z to the south**, which is the frame of the engine. `from_stars` and `from_map` are three rows; `turn` applies them. One function has no place and so no horizon: `Moon::from_earths_centre` gives its directions in the frame of the stars.
- Angles are in radians. A name or a comment says it when they are in degrees: `Place`, and `Moon::libration` as on a map.
- The frame of the stars is the equator of the year 2000 (J2000), as star catalogues have it.
- The air is not in a direction. Put it through `refracted` for what an eye sees: the sun at the horizon stands half a degree higher.

## Dates of the game

`Civil::from_game` gives the real date with the same year, month and day. The game counts its months from 0 `[documented]` ([time-and-cell-reset](../../specs/world/time-and-cell-reset.md), claim C2). Whether it has a 29 February is an open question there; this crate takes it that it has none `[hypothesis]`. Then the sky moves on by two days in the night from 28 February to 1 March of a leap year, the first time in 2284. The other way, to count the days that have passed, would keep the moon even and let the date in the game and the sky drift apart by a day in every four years.

## A map of the sky

```
cargo run -p nvsim-almanac --example sky_map -- --place las-vegas --date 2281-10-19 --time 18:30 > sky.svg
```

It draws the whole sky over `las-vegas`, `washington` or any place such as `52.09,5.12,1` (degrees north, degrees east, hours from UTC), by day and by night: sun, moon and planets, the stars by their brightness and colour, the Milky Way, and the names of the brightest. Next to it are the moon as it looks and the times at which sun and moon rise and set. No picture is in the repository.

## Stars

`data/stars.txt` is a table of numbers from Wikidata, which is free under CC0. [notices/bright-stars](../../notices/bright-stars/README.md) has the terms, where Wikidata has its numbers from, the reasons against other catalogues, and how to make the table again. `stars` reads the table each time; keep what it gives, and ask again when the year changes.

## How exact it is

Good from 1900 to 2400. `Civil` takes the years 1900 to 3000, but after 2400 nothing was compared. The largest differences found:

| What | Compared with | Largest difference |
| --- | --- | --- |
| Moon in 2021, seen from the centre of the Earth, all 8,760 hours | [Moon Phase and Libration, 2021](https://svs.gsfc.nasa.gov/4874), NASA's Scientific Visualization Studio | Place 0.003 degrees; lit part 0.006 per cent; age 0.0006 days; size 0.27 of 1,900 seconds of arc; distance 45 km; libration 0.006 degrees; angle of the axis 0.005 degrees |
| Sun, Las Vegas and Washington, every 37 hours of 2277 and 2281 | [Horizons](https://ssd.jpl.nasa.gov/horizons), NASA's Jet Propulsion Laboratory | 0.001 degrees |
| Moon, the same | the same | 0.004 degrees; brightness 0.01 magnitudes; libration 0.009 degrees |
| Planets, the same | the same | Mercury 0.003, Venus 0.02, Mars 0.035, Jupiter and Saturn 0.25 degrees |
| Brightness of the planets, the same, but 2021 for Mars, Jupiter and Saturn, because Horizons has none for later centuries | the same | 0.06 magnitudes |

In 1901, 2100 and 2399 the differences in place are about the same (Mars 0.037 and Venus 0.022 degrees at most). The stars leave out the yearly swing of 20 seconds of arc that comes from the flight of the Earth.

The moon is half a degree wide, so its place is right to a hundredth of its size, and Jupiter and Saturn may be off by half of it. Their formulas are the simple ones that JPL publishes for the years up to 3000.

**What nobody knows is how the Earth will turn.** It slows down, but not evenly. The difference between the clock and the even time of the planets was 69 seconds in 2021, and the usual forecast for 2281 is eleven minutes. If the forecast is wrong by five minutes, the moon stands 0.05 degrees elsewhere, and everything else is as good as unchanged.

**The same input gives the same bits on every system.** The functions of the standard library, such as the sine, may differ in the last bit between two systems. So this crate has its own in `src/maths.rs`, made only from the operations that every processor does alike. Tests hold the bits.

### Compare again

- **NASA's table.** The file `mooninfo_2021.json` is linked from the page [Moon Phase and Libration, 2021](https://svs.gsfc.nasa.gov/4874). In December 2026 that link was dead, and the Internet Archive had a copy: `https://web.archive.org/web/2022id_/https://svs.gsfc.nasa.gov/vis/a000000/a004800/a004874/mooninfo_2021.json`. Then `cargo run -p nvsim-almanac --example compare_moon -- mooninfo_2021.json`. The table measures the way that the light has gone between the moving Earth and the moon, which is up to 38 km more or less than the distance at one moment.
- **Horizons.** Ask `https://ssd.jpl.nasa.gov/api/horizons.api` for an observer table with `CENTER='coord@399'`, `COORD_TYPE='GEODETIC'`, `QUANTITIES='4,9,10,13,14,15,17,20,30'`, `ANG_FORMAT='DEG'`, `EXTRA_PREC='YES'`, `CSV_FORMAT='YES'`, `APPARENT='AIRLESS'` and `RANGE_UNITS='KM'`. The bodies are 10 (sun), 301 (moon), 199, 299, 4, 5 and 6 (the planets), and 499, 599 and 699 for the brightness of the last three. Then `cargo run -p nvsim-almanac --example compare_horizons -- table.txt`.
