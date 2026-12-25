# nvengine-sky

The real sky: the sun, the moon, the planets and the stars as they stand at a date, a time and a place on Earth. [nvsim-almanac](../../../crates/nvsim-almanac) works out where everything is. This crate adds how bright it is and in which colours, and hands both to the scene of [nvengine-render](../nvengine-render). A backend draws it.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#rendering), and the choice in [ADR 0059](../../../docs/adr/0059-the-sky-is-the-real-one.md).

| Item | Is |
| --- | --- |
| `SkyPlugins` | The one plugin group of this crate |
| `SkyTime` | Resource: the date and the time that the sky shows, in the standard time of the place. The program sets it. Without one the sky is the plain one. |
| `REAL` | The setting `sky.real`. It adds to the picture, so it starts off. |
| `PLACE`, `PLACES` | The setting `sky.place`: Las Vegas, where it starts, or Washington |
| `MOON_MAP`, `MOON_CREDIT` | NASA's map of the moon as the bytes of its file, and the words that name its source |

[The real sky](../../../docs/features/engine-sky.md) says how to see it.

## A frame

One system runs after the mirrors and before the scene is made. It asks the almanac only when the sky would look different: another place, another day, or so many seconds that the sky turned by the eight-thousandth part of the height of the picture. That is an eighth of a line on a screen with a thousand lines. Otherwise the scene keeps the same `Arc`, by which a backend knows that nothing changed. The stars are read once for each year.

At the normal height of a picture that is every two seconds of the clock of the game. Working the sky out takes about a seventh of a millisecond.

## How it looks

`src/look.rs` has every number of brightness and colour, in one table for twelve heights of the sun and a few constants. **They are a choice of this engine.** They come neither from the game nor from a measurement:

- By night the ground gets far more light than a real one, or nobody could walk there. A full moon makes it lighter, and hides the faint stars.
- The moon is as bright as a white wall at night, and pale by day.
- Bright and faint stars are closer to each other than in nature, because a screen has fewer steps than an eye.

What is not a choice: where everything stands, how large it is, which part of the moon is lit and which side of it is seen, and in what order the stars come out.

## NASA's map

`assets/lroc_color_2k.jpg` is NASA's, byte for byte, and not under the licence of this repository. The credit and the terms are in [notices/nasa-svs](../../../notices/nasa-svs/NOTICE.md). A test compares its SHA-256. The map goes to the backend as a file, because a backend gets nothing but the scene, and knows best what it makes of it.

## Open

- **Nobody sets the date but the example.** The calendar of the simulation will (#440).
- No weather, no clouds and no climate records of the game. When the sun rises in the original game, and which moon it shows, is not looked at here.
- The Milky Way and the light of cities are left out, and the moon never darkens in an eclipse: the almanac has the places for one, and the light is not worked out.
