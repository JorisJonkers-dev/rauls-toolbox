# The real sky

Summary: the engine shows the sun, the moon, the planets and the stars where they really stand at a date and a place, such as Las Vegas in October 2281.

The sky is worked out for a date, a time and a place on Earth: how high the sun is, how much of the moon is lit and which way
it leans, and which stars are up. The moon has the face that NASA photographed, and the Milky Way is a true photograph too. The
date and the place are those of the game: Las Vegas for New Vegas, and Washington for Fallout 3.

## State

Partly built. The engine draws the sky and takes the date, the hour and the place from the game that runs. Missing: a program
that plays a game with it. Until then the sky is seen in an example with a clock that you can turn.

## How to use it

In a checkout, in the folder `engine`:

```sh
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture
```

A window opens on [a small made-up world](engine-first-picture.md) on 19 October 2281 at 13:00 in Las Vegas. The place, the
date, the time and the phase of the moon are in the lower left corner. A minute goes by in every second.

| Key | Does |
| --- | --- |
| Space | stops the clock, and lets it run again |
| Left, Right | an hour back or on |
| Down, Up | a day back or on |
| P | goes to the other place |
| M | looks at the moon through a lens, and back |
| R | shows the plain sky, and the real one again |

Words after `--` write a picture to a file and open no window:

```sh
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture -- picture night.png washington 2277-08-19 22:54 moon
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture -- picture band.png las-vegas 2281-10-31 18:30 225 up=24 wide=62
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture -- map stars.png las-vegas 2281-10-19 22:00
mise exec -- cargo run -p nvengine-render-wgpu --example first_picture -- moons year.png 2281
```

- `picture` is the world under the sky, seen towards the `sun`, the `moon` or a side in degrees from north. Words with a number
  change the view: `up=20` is how high it looks and `wide=60` how much it shows, both in degrees, and `lens=1` puts the moon through
  a lens into a corner. `sun=5`, `moon=5`, `stars=200` and `milky-way=100` are the settings below, and `real=0` is the plain
  sky.
- `map` is the whole sky, with the horizon as a circle and the names of what is bright. North is at the top and **east is on
  the left**, as for somebody who lies on the ground and looks up.
- `moons` is the moon on each day of a year.

In a program of the engine there are six [settings](engine-settings.md):

| Setting | Values | Default |
| --- | --- | --- |
| `sky.real`: whether the sky is the real one | on, off | on |
| `sky.place`: from where it is seen. `game` is where the game is set | `game`, `las-vegas`, `washington` | `game` |
| `sky.sun-size`: how many times its real size the sun is drawn | 1 to 10 | 5 |
| `sky.moon-size`: the same for the moon | 1 to 10 | 5 |
| `sky.stars`: how strong the stars are, in percent. With 100 all are equally wide, and with more the bright ones get larger | 0 to 400 | 200 |
| `sky.milky-way`: how bright the Milky Way is, in percent | 0 to 300 | 100 |

## What happens

- **A game begins on its own day.** New Vegas begins on 13 October 2281 and Tale of Two Wastelands on 17 August 2277,
  because they count their days from there
  ([`GetGameDaysPassed`](https://geckwiki.com/index.php?title=GetGameDaysPassed&oldid=40378)) `[documented]`. That Fallout 3
  begins on 17 August 2277 too is a guess `[hypothesis]`: it begins with scenes of the years before, and nobody has looked
  yet what its calendar says there.
- **A saved game keeps its date.** So does one of New Vegas that was saved before each game had a day of its own. One of
  another game from that time counted from the day of New Vegas, and counts from its own after it is loaded. Whoever joins a game
  of somebody else has the date of that game.
- **A save of another game is not loaded.** The engine says of which game it is and which one runs, and nothing changes.
- **The place is that of the game.** Tale of Two Wastelands has both: the sky of Washington over the lands of Fallout 3,
  and that of Las Vegas over those of New Vegas and over a land that a mod adds. In a house the sky stays that of the land
  outside. With `sky.place` you choose one of the two cities for good.
- **The time is the standard time of the place**, the whole year. There is no summer time.
- **Sun and moon are drawn five times as large as they are.** The real size, half a degree, looks lost on a screen. Only the disc is
  larger: its middle, its phase, its lean and the light on the ground stay. With 1 in the settings they have their real size.
- **The light on the ground comes from the sun, and at night from the moon** when it is up. Low light is red.
- **The light has the colours of the weather of the game**: how strong the sun is, how light the shade, and how light a night is. The
  levels of the games were built for that light, so a dry street in full sun is bright, and at night you see where you go. The moon
  adds what the weather gives for it: a full moon that is high the whole of it, a half moon a fourth, and a night without one has only
  the light around. The colours of the morning, the day, noon, the evening and the night follow the real sun, and one weather goes
  over into the next. That the game adds the light of the sun and that of the shade as
  this engine does is a guess `[hypothesis]`. A made-up world without a weather keeps the light of the real sky.
- **Far away everything fades into the fog of the weather.** How near it begins, how thick it is and which colour it has is what the
  files say for this weather, by day and at night. At the horizon the sky goes over into the same colour, so far hills
  have no hard edge against it, and in a thick fog the stars are gone. What is dark and close by stays dark: a thin fog lays no veil
  over it. How the fog gets thicker with the distance and how it is mixed with what is behind it is a guess `[hypothesis]`, and that
  the sky takes part in it is a choice of this engine.
- **The clouds are those of the weather.** A weather of the game has up to four layers of them, two high ones and two along the horizon,
  each with its picture, its colour for the time of the day and its speed. They are drawn in front of the sun, the moon and the stars,
  so in a storm none of these is seen. They fade into the fog at the horizon like the land, and while the weather changes, the clouds of
  the one go over into those of the next. Which layer is where, how fast it moves and to which side is a guess `[hypothesis]`. Nothing is
  drawn in place of a picture that your files do not have. A made-up world without a weather has no clouds.
- **Under thick clouds the sky is grey, and the sun and the moon are not seen.** Then the air has the colours of the weather and not the
  blue of the real sky, and no beam of light stands in it. How thick they are comes from the pictures of the weather. Nearly half of the
  weathers of both games are that thick, and under all others the sky stays as it was. Where the change begins is a choice of this
  engine.
- **With the enhanced look the light is soft under a grey sky** (`graphics.soft-light-under-clouds`). In a rainy, snowy or cloudy weather
  with thick clouds half of the sunlight is taken. Two thirds of that come down from the whole sky, so the shadow of a post is weak and
  the ground is about a sixth darker. A wall in the sun gets half of it, an underside nothing, and a room under a roof gets no lighter by
  clouds. Nor does a side that is turned away from the sun, because only the shadows of the sun tell the engine where something is over a
  place.
  The usual fine weather of both games has clouds too and keeps its hard shadows: there it is at most a tenth. That it has them in the
  games is a guess `[hypothesis]`. With the original look shadows are as hard under every sky.
- **Each place colours the picture as the game says.** A desert is warm and sandy, a room has a tint of its own, and the weather
  changes it from the morning over noon to the night. That is so in both looks, and the sky gets the same colours as the land.
  How the game works out the colours is a guess `[hypothesis]`, chosen by its picture. With **Colour filter**
  (`graphics.colour-filter`) you take the tint away, in part or whole. A made-up world has none.
- **With the enhanced look** a side that the sun only grazes is as light as in the real world (`graphics.natural-shading`). With the
  original look it is darker. A room follows the same setting with its lamps.
- **At night a fire stays orange in the enhanced look** (`graphics.lights-keep-colour`), and so do lamps and signs that glow. What the
  files say for a night of the Capital Wasteland leaves a flame a fifth of its colour under a green tint, so in the original look it is
  grey `[hypothesis]`. The light of a fire on the ground or a wall stays orange too, the more of the light there is that of the fire. So
  it goes over into the colours of the place farther away, and by day it is lost. A white lamp changes nothing.
  With the option fire also adds its light to what is behind it, so it stays orange before a bright sky. Without it fire adds its
  number, as in the games `[hypothesis]`. Where many flames are behind each other a fire has a yellow heart in both looks. The signs
  of a casino have a little more colour with the option.
- **Houses, posts and all else throw shadows** away from the sun or the moon. They are long when it is low and turn with the hours. The
  light of the one goes out before that of the other comes. Without either there is none. Far from the camera a shadow has not all of
  a low thing, such as a foot: it loses some centimetres of the height.
- **Stars come out in the order of their brightness** as the sun goes down, and the full moon hides the faint ones. Nothing is
  seen through the dark side of the moon, which has a faint light of its own around a new moon.
- **The Milky Way turns with the stars.** It is bright on a night without the moon, best in the direction of its middle: low in the
  south in August, and in the south-west in the evening of October. Dusk and the light of the moon make it fade, and a full moon
  nearly hides it.
- **How bright a night is in a made-up world without a weather, is a choice of this engine**, so that the ground can be seen. So are all
  colours of the sky.
- **The real sky is on from the start**, as soon as a program knows the date. The original game has another sky. With the setting off
  you see [that one](#the-sky-of-the-original-game), and pictures that are compared with the game are made that way. A made-up world
  without a weather has the plain sky then.
- Nothing in the game changes. The sky is only looked at.

## The sky of the original game

Switch off **Real sky** (`sky.real`) to see the sky that the files of your game have. It changes at once, in the middle of a game too.

- **The air has the three colours of the weather**: one at the horizon, one above it and one at the top. How they lie on the sky is in
  the model of the game, and the skies of New Vegas and of Fallout 3 are not the same.
- **The sun, its glare, the moon and the stars are the pictures of the game.** The sun and its glare have the colour of the weather, so
  they are orange in the evening and nearly gone in a storm.
- **Behind a hill the sun has no glare.** The less is seen of the sun, the weaker is its glare, and it comes back within a sixth of a
  second. The glare of the real sun does the same.
- **The day goes by the climate of the game**, and not by the date: in most lands the sun rises from five to nine or from six to eight.
  The sun goes from the east over the south to the west. The moon goes the same way at night, comes out high above the horizon, and has
  the phase of the game, which changes every three days.
- **The light and the shadows come from this sun and this moon.** The light, the fog, the clouds and the colours of the picture follow
  the same hours.
- The settings for the size of the sun and the moon, for the stars and for the Milky Way are for the real sky alone. So are beams of
  light in the air.

Which colours and pictures there are is in the files. How they mix, where the sun and the moon stand and how large they look is a
guess `[hypothesis]`, from the names and numbers of settings of the game. It waits for somebody who measures it in the original.

## Rain, snow and lightning

- **With Rain and snow (`graphics.rain-and-snow`) drops and flakes fall** in every weather that is one with rain or snow by its file.
  The enhanced look has it on, and the original look off, because in the files no weather of the two games says what falls
  `[observed]`. So how a drop looks is a choice of this engine.
- **The wind drives them**, and a stronger one more. Snow is slow and sways, and a flake right before the eye is out of focus. Both have
  the light of the place, so a flake is grey in a shadow and hardly to be seen before a white sky.
- **They come and go with the weather**: while it changes, the shower gets denser, and at the end it gets thin and stops.
- **Under a roof it is dry**, on a porch, under a bridge and in a room.
- **With Wet ground (`graphics.wet-surfaces`) stone, sand and things under the open sky get darker** in the rain, and water
  stands in the hollows of level ground and mirrors the sky. That takes 20 seconds, and after the rain it takes three minutes until all
  is dry. Snow makes nothing wet. It is on in the enhanced look too.
- **Lightning lights the clouds and the land for a moment**, in the colour of the weather and as often as it says. It is on in both
  looks, and it never flashes more than twice in a second. **Lightning flashes** (`ui.lightning`) under **Interface** switches it off, for
  whom flashes of light do harm, and so does [Reduce motion](engine-menus.md#the-settings) beside it. Nothing there shows you a flash.
- When it comes, how long a flash lasts and how bright it is are not in the files. They are a guess `[hypothesis]`, and a
  [request](../../specs/observations/what-falls.md) asks the game.
- While the game rests, the drops stand still.

## NASA's part in it

The map of the moon is from the [CGI Moon Kit](https://science.nasa.gov/svs/cgi-moon-kit). Credit: **NASA's Scientific
Visualization Studio** (visualizer Ernie Wright, scientist Noah Petro). It is in the repository as NASA publishes it, with its
[notice](../../notices/nasa-svs/NOTICE.md). NASA has nothing to do with this project and does not support it.

The moon was compared with NASA's [Moon Phase and Libration, 2021](https://svs.gsfc.nasa.gov/4874), for one hour of each month
of that year. The lit part, the lean and the side that is seen agree.

## ESO's part in it

The Milky Way is a photograph of the whole sky, [The Milky Way panorama](https://www.eso.org/public/images/eso0932a/).
Credit: **ESO/S. Brunier**, under [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). It was changed: turned to its right
place, without its bright stars and planets, and on black. The [notice](../../notices/eso-milky-way/NOTICE.md) says each change, and
anybody can make the picture again from ESO's file. ESO has nothing to do with this project and does not support it.

A player reads both credits in the settings, in the description of `sky.real`.

## Limits and known faults

- **The real sky does not know the sky of the original game**: when its sun rises and sets, its moon and its stars. Of the files of
  that sky it uses the clouds, and the colours of the air under thick ones.
- **In the sky of the original** the glare does not hang on where you look, and it is not in front of a hill or a house. How much
  weaker it gets when a part of the sun is hidden is a guess. The stars stand still.
- **What a roof is comes from the solid shapes of things**, up to 48 metres and more around the camera. So it rains through the crown of
  a tree and through a cloth that nobody can stand on, and farther away all ground is wet. Whether the original game keeps rain out is
  not known: `rain-shelter` in [the design](../design/original-places.md) asks it.
- No drop splashes or makes rings on water, plants and people stay dry, and rain and thunder make no sound yet.
- **Standing water is no true mirror.** From above it has the colour of the sky at the horizon, and along the ground it is as dark as
  houses and hills are in that light. No cloud and no house can be made out in it. Where it stands is a
  pattern on level ground and not the lowest places of a road, because a road has no hollows in the files.
- **The storm of Honest Hearts is switched on by a script** in the original, with emitters of its own. The engine runs no such script
  yet, so there one sees the drops of this engine. A flash that a script asks for is not shown either.
- Lightning is a flash on the clouds and the land. There is no bolt.
- The clouds throw no shadow on the land, and the sun does not light their rims.
- How thick the clouds are is one number for the whole sky. So under a sky that is nearly closed the sun does not come out when a hole
  is in front of it.
- When two players are in two parts of one land with a weather each, both see the light of the first one's.
- No light of a city that hides the stars.
- **No eclipses yet.** The moon does not cover the sun. With both drawn five times as large it would do so at many new moons at which
  it passes the sun by in truth.
- The photograph is of 2008 and 2009. Its faint stars stay where they were then, which nobody can see.
- The moon is a smooth ball. Its mountains throw no shadows, which NASA's pictures show where day and night meet.
- Below the horizon there is no ground yet, and the sky just gets darker. So where the ground ends one still sees an edge.
- A star does not twinkle.
- Shadows end 150 metres from the camera, and those of the sun and the moon have the same sharp edge.
- At more than 200 pictures in a second the shadow of what moves is up to a hundredth of a second behind it, so that the pictures come
  faster.

## Where it lives

- Crates: [`nvengine-sky`](../../engine/crates/nvengine-sky/) (brightness, colours, settings),
  [`nvsim-almanac`](../../crates/nvsim-almanac/) (where everything is) and
  [`nvengine-render-wgpu`](../../engine/crates/nvengine-render-wgpu/) (the drawing and the example).
- Why: [ADR 0059](../adr/0059-the-sky-is-the-real-one.md).
- Tests: `engine/crates/nvengine-render-wgpu/tests/picture/sky.rs` finds the sun, the moon and a bright star in the picture,
  and compares the moon with NASA's table.
