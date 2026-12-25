# nvsim-almanac

The sky as it really is. For a date, a time and a place on Earth this crate says where the sun, the moon and the planets are, how the sky of the stars is turned, and how the moon looks. The engine draws its sky from it.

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
| `Civil` | A date of the Gregorian calendar and the seconds since midnight, in the standard time of a place. There is no summer time |
| `Place` | Latitude, longitude and time zone. `WASHINGTON` and `LAS_VEGAS` are the places of the two games |
| `Sky` | Sun, moon and the five planets that an eye can see, as the place sees them, and the turn from the fixed stars to its horizon |
| `Body` | Direction, distance, half of the size, and brightness |
| `Moon` | A `Body`, and how much is lit, its age, the name of its phase, its libration, the angles of its axis and of its lit side, and the turn that puts a map of the moon on a ball |
| `Moment` | The same instant without a calendar, for a step through time and for comparisons |
| `refracted` | Where something seems to be through the air |

## Frames and units

- **A direction has the length 1, with x to the east, y up and z to the south**, which is the frame of the engine. `from_stars` and `from_map` are three rows; `turn` applies them.
- Angles are in radians. A name or a comment says it when they are in degrees: `Place`, and `Moon::libration` as on a map.
- The frame of the stars is the equator of the year 2000 (J2000), as star catalogues have it.
- The air is not in a direction. Put it through `refracted` for what an eye sees: the sun at the horizon stands half a degree higher.

## How exact it is

Good from 1900 to 2400. The largest differences found:

| What | Compared with | Largest difference |
| --- | --- | --- |
| Moon in 2021, seen from the centre of the Earth, all 8,760 hours | [Moon Phase and Libration, 2021](https://svs.gsfc.nasa.gov/4874), NASA's Scientific Visualization Studio | Place 0.003 degrees; lit part 0.006 per cent; age 0.0006 days; size 0.27 of 1,900 seconds of arc; distance 45 km; libration 0.006 degrees; angle of the axis 0.005 degrees |
| Sun, Las Vegas and Washington, every 37 hours of 2277 and 2281 | [Horizons](https://ssd.jpl.nasa.gov/horizons), NASA's Jet Propulsion Laboratory | 0.001 degrees |
| Moon, the same | the same | 0.004 degrees |

The moon is half a degree wide, so its place is right to a hundredth of its size.

**What nobody knows is how the Earth will turn.** It slows down, but not evenly. The difference between the clock and the even time of the planets was 69 seconds in 2021, and the usual forecast for 2281 is eleven minutes. If the forecast is wrong by five minutes, the moon stands 0.05 degrees elsewhere, and everything else is as good as unchanged.

**The same input gives the same bits on every system.** The sine, the arc tangent and the logarithm come from `src/maths.rs`, which uses only the operations that every processor does alike. A test holds the bits.

### Compare again

- **NASA's table.** The file `mooninfo_2021.json` is linked from the page [Moon Phase and Libration, 2021](https://svs.gsfc.nasa.gov/4874). In December 2026 that link was dead, and the Internet Archive had a copy: `https://web.archive.org/web/2022id_/https://svs.gsfc.nasa.gov/vis/a000000/a004800/a004874/mooninfo_2021.json`. Then `cargo run -p nvsim-almanac --example compare_moon -- mooninfo_2021.json`. The table measures the way that the light has gone between the moving Earth and the moon, which is up to 38 km more or less than the distance at one moment.
- **Horizons.** Ask `https://ssd.jpl.nasa.gov/api/horizons.api` for an observer table with `CENTER='coord@399'`, `COORD_TYPE='GEODETIC'`, `QUANTITIES='4,9,10,13,14,15,17,20,30'`, `ANG_FORMAT='DEG'`, `EXTRA_PREC='YES'`, `CSV_FORMAT='YES'`, `APPARENT='AIRLESS'` and `RANGE_UNITS='KM'`. The bodies are 10 (sun), 301 (moon), 199, 299, 4, 5 and 6 (the planets). Then `cargo run -p nvsim-almanac --example compare_horizons -- table.txt`.
