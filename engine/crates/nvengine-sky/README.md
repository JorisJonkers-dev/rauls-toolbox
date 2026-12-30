# nvengine-sky

The real sky: the sun, the moon, the planets and the stars as they stand at a date, a time and a place on Earth. [nvsim-almanac](../../../crates/nvsim-almanac) works out where everything is. This crate adds how bright it is and in which colours, by day in the light of the weather of the game, and hands all of it to the scene of [nvengine-render](../nvengine-render). A backend draws it. With the real sky off it works out that of the original game from the weather and the climate.

Role: `adapter`. The design is in [engine-side.md](../../../docs/design/engine-side.md#rendering), and the choice in [ADR 0059](../../../docs/adr/0059-the-sky-is-the-real-one.md).

| Item | Is |
| --- | --- |
| `SkyPlugins` | The one plugin group of this crate |
| `SkyTime` | Resource: a date and a time that a program wants to see in place of those of the game, in the standard time of the place. Without one the sky has the time of the game that runs, and without a game it is the plain one. |
| `REAL` | The setting `sky.real`. It starts on, which the owner chose. **Whoever compares a picture with the original game or with an earlier one switches it off first.** |
| `PLACE`, `WHERE_THE_GAME_IS`, `PLACES` | The setting `sky.place`: where the game is set, which is the default, or always one of the two cities |
| `SUN_SIZE`, `MOON_SIZE` | The settings `sky.sun-size` and `sky.moon-size`: how many times their real size the two are drawn, 5 at the start |
| `STARS`, `MILKY_WAY` | The settings `sky.stars` and `sky.milky-way`: how strong they are, in percent |
| `MOON_MAP`, `MOON_CREDIT` | NASA's map of the moon as the bytes of its file, and the words that name its source |
| `MILKY_WAY_MAP`, `MILKY_WAY_CREDIT` | The same for the Milky Way, a photograph by ESO/S. Brunier. `GALAXY` says how it lies among the stars. |

[The real sky](../../../docs/features/engine-sky.md) says how to see it.

## The time and the place of the game

`src/of_game.rs` follows the clock of the game that runs, and the space in which the camera is (`CameraSpace` of [nvengine-world](../nvengine-world)). Which game is set where says the table of `nvplay-contract`, and [nvsim-almanac](../../../crates/nvsim-almanac) knows the place by that name. No file here names a city.

- **In a worldspace** the sky is that of the game whose plugin first had it. With one game that is always the same place. In Tale of Two Wastelands it changes when the player travels.
- **A worldspace of a mod** counts to the game that runs, so in Tale of Two Wastelands its sky is that of New Vegas.
- **In a room** the sky stays that of the last worldspace. A game that begins or is loaded in a room takes it from the plugin of the room by the same two rules.
- **The clock does not change with the place.** Both have the time that the game shows.

## The light of the weather

`src/weather.rs` follows the weather that the simulation has in the worldspace of the camera (`WeatherRow` of [nvsim-weather](../../../crates/nvsim-weather)). Its form gives the light around and that of the sun for six times of the day, and the height of the real sun chooses between them: from 2 degrees down the colours of its rising or its setting, at 14 degrees those of the day, and at its highest place of this day those of noon. While one weather goes over into another, the colours of both are mixed.

- **What the numbers mean** is claim C36 of [the spec](../../../specs/weather/weather-climate-and-day.md), a `[hypothesis]`: a surface shows its colour multiplied by the sum of the two, in the numbers of a file. `SkyState::is_of_weather` says so to a backend.
- **The night has it too.** From 2 degrees above the horizon to 8 below it the light around goes over into that of the weather at night, and from there to the lowest place of the sun into that at midnight. The weather also has a colour for what comes from one side. By day that is the light of the sun, and at night that of the moon: all of it when the moon is full and high, a fourth when half of it is lit, and none when it is not up. In the files a night is about as bright as the day, and the look of the screen for the night makes it dark and blue. With the light of the real sky in its place a night was darkened twice.
- **A midnight without a light around** was never filled in, which is so in 42 of the 109 weathers of the two games together. There the night counts, for every kind of colour.
- **Without a weather**, in a made-up world or a room, everything is as before.
- **What else of a weather goes by the time of the day** asks `WeatherNow`: which weathers are on, each at which time and with which share. There the night counts from 8 degrees below the horizon and midnight at the lowest place of the sun. It is there also when the sky is the plain one. The look of the screen in [nvengine-places](../nvengine-places#the-look-of-the-screen) is the first to use it.
- **Two players** in two regions of one worldspace can have two weathers. The rows do not say which player the camera belongs to, so both see that of the first.

## The fog of the weather

`WeatherFog` is the fog where the camera is, for [nvengine-places](../nvengine-places#the-light), which puts it into the scene. Everything in the place fades into it by its distance, and the sky does at the horizon.

- **The numbers are those of the record**: a colour for each time of the day, chosen as for the light around, and a near end, a far end and a power for the day and for the night. The morning, the noon and the evening have those of the day `[hypothesis]`, claim C38 of [the spec](../../../specs/weather/weather-climate-and-day.md). Between the day and the night, and between two weathers, all of them go over evenly.
- **A fog that ends where it begins is none.** Then the one that goes gets thinner and is gone at the end, and does not stop at once.
- **The colour of the fog is not that of the horizon**, neither in the files nor of the real sky here. So the sky takes the colour of the fog, and not the other way round.

## The clouds of the weather

`WeatherClouds` is what [nvengine-places](../nvengine-places) puts into the scene: the model of the game with the shapes of the clouds, and a layer for each picture that a weather names. A layer has its colour for the time of the day, its speed and the share of its weather.

- **Which picture is on which shape**, how the speed is meant and how a colour counts are claims C41 to C44 of [the spec](../../../specs/weather/weather-climate-and-day.md). All but one are a `[hypothesis]` with a request that asks the game.
- **While one weather goes over into another** a layer is there twice, once for each weather, with two shares that are 1 together. Whoever draws them mixes the two pictures. Drawing one over the other would let the sky through between two grey ones.
- **With the plain sky** they are there too, because a weather has them whatever stands behind.

**How thick they are** is one number for the whole sky. `CloudPictures` has the thickness of each picture, and whoever reads the files writes it, because this crate knows none. The two layers that are domes count, and the two rings at the horizon do not. While they hide less than 45 parts in 100 of the sky, nothing changes. From there to 80 the air goes over into the colours that the weather has for the sky, and `SkyState::clear` goes down to 0: then the disc of the sun and the moon, the glow around them and every beam in the air are gone. The two numbers are a choice of this engine, in a gap that the weathers of both games leave: 57 of the 109 hide at most 42 parts, and all others at least 72 `[observed]` ([shapes-of-the-sky](../../../specs/observations/shapes-of-the-sky.md)).

**How much they spread the light of the sun** is another number, `SkyState::spread`, because the usual weathers of both games are of the class pleasant, have such clouds and, as far as anybody remembers, hard shadows: a `[hypothesis]`, with the request [clouds-of-a-weather](../../../specs/observations/clouds-of-a-weather.md). So it goes to 1 only in a weather of the class cloudy, rainy or snow, and in a fine one whose clouds hide all of the sky. Under the clouds of any other weather it is a fifth of that. Of the 109 weathers 26 are at 1, 26 at a fifth and 57 at 0 `[observed]`.

## Rain, snow and lightning

`src/weather/storm.rs` works out `WeatherStorm`: how much rain and snow falls, from 0 to 1, and how often lightning comes and in which colour. It rains in a weather of the class rainy and snows in one of the class snow. While one weather goes over into another, the bytes of both records say when what falls begins and ends. All of that is a `[hypothesis]`: claims C51 and C52 of [the spec](../../../specs/weather/weather-climate-and-day.md). `nvengine-places` makes the flashes of it and puts both into the scene.

## A frame

Four systems run after the mirrors and before the scene is made. Three of them are the ones above, and the last one asks the almanac only when the sky would look different: another weather, another place, another day, or so many seconds that the sky turned by the eight-thousandth part of the height of the picture. That is an eighth of a line on a screen with a thousand lines. Otherwise the scene keeps the same `Arc`, by which a backend knows that nothing changed. The stars are read once for each year.

At the normal height of a picture that is every two seconds of the clock of the game. Working the sky out takes about a seventh of a millisecond.

## The sky of the original

`src/of_files.rs` works out the sky of the original as `WeatherDome`, when `sky.real` is off and a weather is on: a `DomeState` for the picture and a `LightState` for the land. `nvengine-places` puts both into the scene. With the real sky on there is none, and a made-up world without a weather has the plain sky.

| From | Comes |
| --- | --- |
| The weather | The three colours of the air, the colours of the sun and of the stars, and the share of the glare |
| The climate | The four times of the day, the pictures of the sun and its glare, the model of the night sky, whether there is a moon, and its phase |
| Constants of this file | The way of the sun and the moon and the sizes of their pictures, from settings that both games have with the same numbers. What they mean is a `[hypothesis]`: claims C47 and C48 of [the spec](../../../specs/weather/weather-climate-and-day.md) |

**Everything of a weather goes by the climate then.** `TheSun` is where the light, the fog, the clouds and the look of the screen find the time of the day. With the real sky off it gets the height that the real sun has at the same colours, so none of them has to know which sky is on. A climate whose times do not follow each other counts as one with a day from six to eight.

## How it looks

`src/look.rs` has every number of brightness and colour, in one table for twelve heights of the sun and a few constants. **They are a choice of this engine.** They come neither from the game nor from a measurement:

- By night the ground gets far more light than a real one, or nobody could walk there. A full moon makes it lighter, and hides the faint stars. Where a weather is on, its colours say how light the ground is.
- The moon is as bright as a white wall at night, and pale by day. A full moon has a glow in the air around it.
- Bright and faint stars are closer to each other than in nature, because a screen has fewer steps than an eye. The bright ones are drawn larger instead, so that Orion and the Big Dipper stand out.
- The sun and the moon are five times as large as they are. The real size looks lost on a screen.
- The Milky Way is half as bright as the photograph shows it, on a night without the moon. It goes with the faintest stars: dusk and the moon hide it.

What is not a choice: where everything stands, which part of the moon is lit and which side of it is seen, and in what order the stars come out. A larger disc changes neither its middle nor the light on the ground.

## NASA's map

`assets/lroc_color_2k.jpg` is NASA's, byte for byte, and not under the licence of this repository. The credit and the terms are in [notices/nasa-svs](../../../notices/nasa-svs/NOTICE.md). A test compares its SHA-256. The map goes to the backend as a file, because a backend gets nothing but the scene, and knows best what it makes of it.

## The Milky Way

`assets/milky_way.jpg` is a photograph of the whole sky, [The Milky Way panorama](https://www.eso.org/public/images/eso0932a/) of **ESO/S. Brunier**, changed, and under CC BY 4.0 like the original. The credit, the terms and every change are in [notices/eso-milky-way](../../../notices/eso-milky-way/NOTICE.md). The example `milky_way` makes it from ESO's file. Run it in `engine/`; it gives the same bytes each time:

```sh
curl -O https://cdn.eso.org/images/large/eso0932a.jpg
mise exec -- cargo run --release -p nvengine-sky --example milky_way -- eso0932a.jpg crates/nvengine-sky/assets/milky_way.jpg
```

It finds the bright stars in the photograph and compares them with the almanac. The photograph has the equator of the galaxy as its middle line, turned by 3.8 degrees, and with that turned back half of 176 bright stars are within 0.1 degrees of their places. Then it takes the stars, two planets and the dark sky away. A test looks for the Magellanic Clouds, the galaxy in Andromeda and two nebulae in the result.

## Open

- The original games have no real sky, so nothing says what a player of Tale of Two Wastelands should see in a worldspace that a mod adds to Fallout 3.
- The model that a weather can name for what falls is not played, and a flash that a script asks for is not shown. The climate records of the game are not read here. When the sun rises in the original game, and which moon it shows, is not looked at here.
- The light of cities is left out. There are no eclipses: the moon does not cover the sun, which with both drawn five times as large would happen far too often, and it does not darken in the shadow of the earth.
