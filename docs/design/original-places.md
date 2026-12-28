# Original places, drawn completely from their files

Status: draft for the owner's review, 2026-12-26, Task #562. The decisions D1 to D42, S1 to S11 and
P1 to P30 of the [README](README.md#decisions) hold here. P31 to P39 are new, provisional, and stand
[below](#open-points) until the README has them. A type marked `today` exists in the code; every
other name is a proposal. A number that is called an aim is a choice of this engine and says nothing
about the original games.

The owner said on 2026-12-26 that the engine has to work completely with the original files of
Fallout: New Vegas and Fallout 3 and be able to use all of them: the two games are played in a new
engine. [Menus like those of the original games](menus-like-the-original.md) says what that means
for the menus. This page says it for what the eye sees of a place: which records and files hold the
look, what the engine makes of them today, what it will make of them, and in which groups of work.

Today the engine draws land with its textures, models at rest, the real sky with sun, moon and
stars, and shadows ([a first picture](../features/engine-first-picture.md)). People (#504) and the
whole surface of a model (#556) are in work. [first-playable.md](first-playable.md) left out the
far view, water and weather. They are here.

## The rules

1. **Nothing of the game is in the repository or in the program** ([LEGAL.md](../../LEGAL.md), rules
   1, 2 and 6): no file, no picture made from one, no shader of the games, no text. The look comes
   from the player's installation while the engine runs.
2. **Files first.** What a record or a file says is drawn as it says it, for New Vegas, for
   Fallout 3 and for both in one. Every kind has a row in [the table](#every-record-and-file), so
   that none can be forgotten.
3. **What is not known is not made up.** A meaning that no public page gives is a `[hypothesis]`
   with the measurement that settles it. Until then the code has a value of ours in one place,
   marked as such.
4. **The real sky is on from the start** ([ADR 0059](../adr/0059-the-sky-is-the-real-one.md)). The
   weather of the game is drawn under it. The switch chooses between the real sky and the sky of
   the original, and changes nothing that counts in the game.
5. **What counts is in the simulation, what only looks is in the engine** (D1). Whatever a script,
   a rule, a save or another player can find out is worked out without a screen and is the same on
   every machine. No setting of the picture changes it.
6. **An addition starts off** ([PLAN.md](../PLAN.md) 8.7). What the original does not have is a
   setting that is off. The real sky is the one exception. The look `Beautiful` of
   [graphics.md](graphics.md) puts a named set of additions on at once, when the player chooses it.
7. **A place always appears.** A record that cannot be read costs one thing its look, never the
   place (P6). The report names the plugin and the record.
8. **The game decides through its data.** Nothing here asks which game is played. A weather with
   four times of day and one with six are told apart by the record itself.

## From a file to the picture

```mermaid
flowchart LR
  subgraph FILES[The player's files]
    PL[Plugins] --> REC[nvdata-records: typed values]
    VFS[nvdata-vfs: which file wins] --> RD[nvdata-nif, -dds, -tree, -lod: readers]
  end
  REC --> FORMS[Forms of nvsim-light, -weather, -scenery, -world]
  FORMS --> STATE[(State: the weather that is on, water, lamps that are on, modifiers of a player)]
  STATE --> COUNT[What counts: light on a person, in water, the day by the climate]
  FORMS -- rows that never change --> MIR
  STATE -- rows and events --> MIR[Mirrors: nvengine-places, nvengine-sky]
  ALM[nvsim-almanac: the real sky] --> SKY[nvengine-sky]
  MIR --> SCENE[SceneFrame today: plain data]
  SKY --> SCENE
  RD --> AST[nvengine-assets] --> BACK
  SCENE --> BACK[The wgpu backend and its parts]
  SCENE --> DIG[DigestBackend today: a hash for tests]
```

There is one way from a record to the engine, and it is the one of today: a form in a crate of the
simulation, and a row for whoever reads ([data-and-identity.md](data-and-identity.md)). That holds
for records that only look, such as grass, too (P37). Scripts read and set their values through
documented functions, so they are values that a script can find out (D1). A form is in no store, no
hash and no save, so this costs memory only: some hundreds of records for each kind.

## Parts

| Crate | Role | Workspace | Holds | State |
| --- | --- | --- | --- | --- |
| `nvsim-light` | `domain` | root | The light of a room with its template, lamps and placed lamps, image spaces and their modifiers, the light on a person | new |
| `nvsim-weather` | `domain` | root | Weathers, climates and what regions say of them; the weather that is on, the wind, the day by the climate | new; [PLAN.md](../PLAN.md) 8.3 names it |
| `nvsim-scenery` | `domain` | root | Forms and rows of what only looks: the look of water, grass, trees, rooms and portals, marks for the far land, impacts, effect shaders, addon nodes. No store | new |
| `nvsim-world` | `domain` | root | `today`: cells, land, references. New: where water is and of which kind | grows, after #525 |
| `nvdata-lod` | `domain` | root | The settings file of the far land and the lists of far trees, moved from `lodwright-core` as `nvdata-land` was | new |
| `nvdata-nif` | `domain` | root | `today`: shapes, skins, animations, solid shapes, and with #556 surfaces. New: particle systems, lamps in models, bounds, nodes with several forms | grows |
| `nvengine-assets` | `adapter` | engine | `today`: textures, models and animations of the player made ready for drawing. New: particle systems | grows |
| `nvengine-render` | `adapter` | engine | `today`: `SceneFrame`. New: one file for each kind of thing of a place | grows |
| `nvengine-places` | `adapter` | engine | The mirrors of light, water, plants, far land, marks and emitters, and what is seen through rooms and portals. One folder for each, found by the build. No renderer | new |
| `nvengine-sky` | `domain` | engine | `today`: the look of the real sky. New: the weather in the picture, and the sky of the original | grows |
| `nvengine-particles` | `domain` | engine | A particle system as a function of its file, its seed and its age. No Bevy | new |
| `nvengine-render-wgpu` | `adapter` | engine | `today`: the backend. New: lamps, fog, the normal and gloss of the ground, the sky of the game, marks, effects on a person | grows, three groups |
| `nvengine-wgpu-seam` | `adapter` | engine | What the backend and its parts share: the mark of the camera, the set of systems, the values of a view, what a part needs of the camera, the pictures of the normals and the movement, the marks of the lights | `today` |
| `nvengine-wgpu-screen`, `-far`, `-water`, `-particles`, `-plants` | `adapter` | engine | One part of the backend each, with its own shaders, example and drawing test | new |

**The backend becomes a small family (P36).** P11 keeps Bevy's render graph inside the wgpu
backend. That backend is one crate today, and every Task in it waits for the one before it
([first-playable.md](first-playable.md#building-side-by-side)). So a kind of thing that has shaders
of its own gets a crate of its own, a **part**. A part is a Bevy plugin that reads the scene of the
frame and nothing else of the engine. It gets four things from one small crate, the **seam**,
`nvengine-wgpu-seam`: the mark of the camera, the set of systems after which the scene is in, the
values of the view that every surface shares (fog, light around, wind, time, the square of near
cells), and a way to say what it needs of the camera, such as a picture of the depths, of the
normals or of the movement. It finds the sun and the lamps by their marks. Nothing outside the
family sees Bevy's renderer, as before. The program lists the parts.

V0 makes the seam, before any group draws: its types, and the one shared piece of shader that every
material of a place calls for fog and the light around. In V0 that piece changes nothing; V1 gives
it its body, and the backend fills the values. So a part is built and tested against the seam
alone, with an example that fills the values itself, and waits neither for V1 nor for the
backend. After V0 only V1 edited the seam, and then once package G5 of [graphics.md](graphics.md),
which is done. From here on a part that needs something more of the seam asks for it in a Task of
its own.
The other way is one folder for each part inside the one crate, found by the build: fewer crates,
but every part builds and tests the whole backend.

What the backend draws today stays in it: the ground, models, people and the sky. Lamps and fog
are terms of its materials, and marks and effects on a person are drawn on its surfaces, so they
belong there too. Clouds and the sky of the game are drawn into the pass of the sky itself,
between the stars and the air, and share its shaders, so they are no part either. These are the
three groups that touch the backend.

The arrows are allowed by [architecture.md](../architecture.md): a `domain` crate uses `domain`
crates only, an `adapter` may use both, and `nvengine-*` may use `nvdata-*` and `nvsim-*`.
`lodwright-*` is a family of Raul, so the engine takes its readers from `nvdata-lod` and not from
there.

## What counts and what only looks

A value counts when a script, a rule, a save or another player can find it out. Then it is state of
the simulation: hashed, saved, the same on every machine, worked out without a screen.

| Value | Why it counts | Where |
| --- | --- | --- |
| The weather that is on, the one that goes, and how far the change is | Scripts read and set it; sounds and rules follow its class `[documented]` ([jip-weather](../../specs/script/jip-textures-water-weather-worldspace.md) C6, C9) | `nvsim-weather`, store `weather` |
| What chose it: the climate, a region with its priority and override, or a script | Scripts change the lists and the priority `[documented]` ([jg-weather](../../specs/script/johnnyguitar-sound-and-weather.md) C10, C11; [jip-climate](../../specs/script/jip-challenge-class-climate.md) C6, C9) | the same |
| The draw of the next weather | It must be the same on every machine. It takes the seed of the simulation | the same |
| The class of a weather: none, pleasant, cloudy, rainy, snow | `[documented]` (fopdoc, WTHR). Conditions of the base game ask for it `[hypothesis]`; their pages are [asked for](#pages-to-save) | a form |
| The speed and the direction of the wind | A script reads and sets the direction `[documented]` (jip-weather C9) | store `weather` |
| Morning, day, evening and night by the climate | A documented function answers "is it night" from the times of the climate `[documented]` ([showoff-actors](../../specs/script/showoff-actors.md), the claim on `IsNight`) | a pure function of the clock and the climate |
| The phase of the moon by the climate | A script reads it `[documented]` (wiki, GetMoonPhase). How it follows from the days is a `[hypothesis]` (`moon-phase-rule`) | the same |
| The light on a person and at a point, from 0 to 100 | Noticing uses it, and it is worked out every 3 seconds `[documented]` ([noticing](../../specs/actors/noticing.md) C10) | `nvsim-light`, system `light.amount` |
| Which lamps are on | A lamp is a reference that can be switched off (#525), and a lamp can start off `[documented]` (fopdoc, LIGH) | `nvsim-world` today, read by `nvsim-light` |
| The values of a room, a template, a lamp, a weather, a water or an image space that a script has set | Documented functions set them and read them back `[documented]` (wiki, SetInteriorLightingTraitNumeric and its neighbours) | a store of changed fields beside the form, in the crate of the form |
| Where water is, how high and of which kind | Swimming, diving above a share of 0.875 `[documented]` (wiki, GetWaterImmersionPerc), harm and effects of a water `[documented]` (fopdoc, WATR). A script sets the height `[documented]` (wiki, SetCellWaterHeight) | `nvsim-world`, with the share in `nvsim-physics` |
| The image space modifiers that are on for a player | A script puts one on and takes it off, and a save must bring the screen back. For each player | `nvsim-light`, store `modifiers` |
| The effect shaders that play on a person, how see-through and how bent a person is | A script reads which play `[documented]` (wiki, GetPlayingEffectShaders); hidden people are harder to notice (noticing, C15) | `nvsim-actors` |
| Where a door leads | #525 | `nvsim-world` |

**Only looks**, on each machine for itself, neither saved nor hashed: every colour on the screen,
the place of sun, moon and stars, clouds, each drop and flake, the moments of lightning that no
script asked for, the flicker of a lamp, shadows, fog, the surface and the waves of water, grass,
the sway of plants, the far land, particles, marks of shots and blood, what rooms and portals
hide, and how an image space bends the picture. A lightning that a script asks for is an event
(S3), and each machine shows it.

Three things follow.

- **The light that counts never comes from the picture.** It is worked out from the records and
  the state: the light of the room or of the weather, and the lamps that are on and near. How the
  original adds them up is a `[hypothesis]` (`light-amount-rule`). The flicker of a lamp is left
  out of it until that request says otherwise.
- **The setting of the sky changes nothing that counts.** Each player may have another one. So
  the simulation takes its day, its night and its moon from the climate of the game, whatever the
  screen shows (P33). With the real sky a script can call it night some minutes before the sky is
  dark. ADR 0059 accepted that for the sun, and it holds for the moon too.
- **Weather is kept for each climate or region that a player is in**, not once for the game: two
  players in two worlds have two weathers. The original has one player and one weather. A player
  who walks into another region sees the change as in the original. A weather that a script sets
  holds for the whole worldspace of the player for whom the script runs, over what its regions
  drew, until a script lets it go (P39). With one player that is the original. When a script lets
  it go is on pages that are [asked for](#pages-to-save).

## The real sky and the weather of the game

The real sky gives the places: where the sun, the moon and the stars stand at this date and hour
at this place on Earth. The files of the game give the weather under it: clouds, fog, wind, rain,
the colours of the light, and the look of the screen. The game that a worldspace belongs to says
the place (#549).

| | `sky.real` on, the start | `sky.real` off, with a game (P31) | off, in a made-up world without a weather |
| --- | --- | --- | --- |
| Where sun, moon and stars stand | The almanac | The clock and the climate of the game | The plain sky of today |
| Their pictures | Ours: the disc, NASA's moon, the stars, ESO's Milky Way | The files that the climate names: the sun, its glare, the moons by their phase, the model of the night sky | none |
| The dome | The air of the real sky | The three colours of the weather: above, below and at the horizon | one colour |
| Clouds | The four layers of the weather in its colours, in step with the real sun, in front of the stars | The same, in step with the climate | none |
| From where the light comes, and shadows | From the real sun or moon | From the sun of the game | a fixed direction |
| The colour and strength of the light | The colours of the weather, in step with the real sun | The colours of the weather, in step with the climate | constants |
| Fog | As the weather says. The sky takes its colour at the horizon | As the weather says | none |
| Rain, snow, dust, lightning, wind, sounds, image spaces | From the weather | From the weather | none |
| What a script is told | The same in all three: the day, the night and the moon of the climate | | |
| Pictures that are compared with the original | never | always | the tests of today |

- **In step with the real sun** means: the weather has a colour for each of several times of the
  day, six in New Vegas and four in Fallout 3 `[documented]` (fopdoc, WTHR of both games). With
  the real sky the engine takes the colour by where the real sun stands, not by the clock: the
  colours of the morning while the sun rises through the horizon, those of the day above it, those
  of high noon at its highest point, and so on. So no light of the day falls under a dark sky.
  The angles are aims in `nvengine-sky/src/look.rs`.
- **The light keeps the colours of the game.** The levels were built for them. The real sky only
  says from where the light comes and how much of the sun or the moon is up. In a made-up world
  without a weather the real sky lights with its own colours, as today.
- **Built after that: the fog of the weather**, with the numbers of the files. The colour of the fog and that of the horizon differ in the files, and
  the horizon of the real sky is a third one. So the real sky goes over into the fog, and the fog keeps its colour.
- **Built after that: the clouds**, from the files of the game under both skies. Which picture is on which part of the model
  comes from the shapes and the pictures themselves
  ([C41 and C42](../../specs/weather/weather-climate-and-day.md), `clouds-of-a-weather`).
- **Built after that: the sky of the original for `sky.real` off**, on the model of the air, with the sun, its glare, the moon and the
  stars of the files, and all colours in step with the climate. How it mixes and where the sun and the moon stand is a `[hypothesis]`
  ([C45 to C49](../../specs/weather/weather-climate-and-day.md), `sky-of-the-files`).
- **Built after that: rain, snow and lightning**, by the class of the weather. When they come, how they go and what a flash lights is a
  `[hypothesis]` ([C51 and C52](../../specs/weather/weather-climate-and-day.md), `what-falls`).
- **Off is no longer the plain sky when a game is played.** ADR 0059 says that the sky of the
  original can come beside the real one. It is the files of the game, so it is used (rule 2). The
  plain sky stays for made-up worlds and for tests. This needs a line in the ADR.
- **A weather is not an addition.** It is what the files say, so it is on with both skies.
- **Built since #748, and with #755 also at night: the light.** Outside, the light around and that of the sun are those of
  the weather that is on, mixed by where the real sun stands and by how far one weather has gone over
  into another, in both looks. How the two are added is a `[hypothesis]`
  ([C36](../../specs/weather/weather-climate-and-day.md), `light-of-a-weather`). In the enhanced look
  `graphics.natural-shading` lets a side that the sun grazes be as light as in the real world. The
  colours of a weather for the night are about as bright as those for the day, and the modifiers of
  its image space for the night make them blue and darker, by about a third in the main weathers of
  both games. So the two belong together, and the light of the moon is as strong as its lit share.

## Point by point

Each point says what the files hold, what the engine does, and what waits.

### Light inside

**The files.** A cell has a colour of the light around, a colour of one directed light with two
angles and a fade, and fog with a colour, a near and a far distance, a power and a distance at
which drawing ends `[documented]` (fopdoc, CELL of both games; wiki,
GetInteriorLightingTraitNumeric). A cell can name a template with the same ten values, and nine
bits say which of them the template gives `[documented]` (fopdoc, CELL; wiki,
GetLightingTemplateTraitNumeric). A lamp has a radius, a colour, an exponent for how it fades with
distance, an angle of view, a fade value and flags: dynamic, can be carried, takes light away,
flicker and pulse, each fast or slow, spot, a spot with a shadow, off at the start `[documented]`
(fopdoc, LIGH of both games; wiki, GetLightFlag, GetLightTraitNumeric). A placed lamp can have a
number for its radius `[documented]` (fopdoc, REFR), which is added to that of the lamp `[observed]`
(`lights-of-rooms`). The model format knows lamps inside a model
`[documented]` (PyFFI, the list of blocks); whether files of the games have them is counted
(`place-block-counts`).

**What the engine does.**

- The light around and the directed light of the cell, with each value from the template where its
  bit says so. A room has no sun: its directed light is the only one, and it throws no shadow
  `[hypothesis]` (`room-shadows`).
- Every lamp of the cell that is on and near enough, through Bevy's clusters. How bright it is at
  a distance comes from its radius and its exponent, in a rule of ours in the material of the game
  (#556), because Bevy's lamps fade by the square of the distance alone. The curve is a
  `[hypothesis]` (`lamp-falloff`). A lamp that takes light away goes the same way with its sign.
- Flicker and pulse are functions of the time, the same for the same lamp at the same moment, so a
  test can read them. Their shape is a `[hypothesis]` (`lamp-flicker`).
- A spot lights its cone. A spot with the mark for a shadow throws one, by Bevy's shadow maps.
- **Light from outside.** A model can say that its glow comes from outside, and a placed thing can
  name a lamp or a region as the source `[documented]` (surfaces, C30; fopdoc, REFR). With a
  region, the weather of that region gives the colour, that of its sunlight `[documented]` (wiki,
  Interior Emittance, a short tutorial). So a window and a beam of light follow the hour. A cell that is marked to
  behave like the outside `[documented]` (fopdoc, CELL) has a sky and a weather of its own
  climate `[hypothesis]` (`room-like-outside`).

**Left out for now.** Shadows from other lamps (an addition, off). Lamps inside models, until the
count says that there are some; then they come with the particles, whose groups hold the reader
of models. Light that comes back from walls.

### Light outside and night

**The files.** A weather has, for each time of the day, a colour for the light around, for the
sunlight, for the sun, for the stars, for the fog, and three for the sky `[documented]` (fopdoc,
WTHR; wiki, GetWeatherRGBColor). A climate has the times at which the sun begins and ends to rise
and to set, a sun and a glare picture, a model of the night sky, which moons there are and how long
a phase lasts `[documented]` (fopdoc, CLMT; wiki, GetClimateTraitNumeric and
GetClimateNightSkyModel). The record keeps each time as one byte; that it counts in steps of ten
minutes is a `[hypothesis]` (`climate-timing-unit`). How a colour goes from one time to the next is
a `[hypothesis]` (`day-parts`).

**What the engine does.** As [above](#the-real-sky-and-the-weather-of-the-game): the direction
from the real sun or moon, the colours from the weather. At night the directed light has the colour
that the weather has for the night, as strong as the share of the moon that is up and lit, and none
without a moon. The light around is that of the weather and never less, so a night without a moon
is as dark as the files make it. The stars and the Milky Way fade behind clouds.

**Left out for now.** The glow of a city on the clouds. Shade under the tops of trees, for which a
worldspace names a picture `[documented]` (fopdoc, WRLD).

### Fog, distance and image spaces

**The files.** Fog outside has a near and a far distance for the day and for the night and a
power for each `[documented]` (fopdoc, WTHR; wiki, GetWeatherTraitNumeric). A room has its own
(above), and a water has fog above and below its surface `[documented]` (fopdoc, WATR). That the
share of fog at a distance is the way between near and far, raised to the power, is a
`[hypothesis]` (`fog-curve`). An image space has numbers for the adapting of the eye, for the
glow of bright spots, for saturation, contrast, brightness and a tint `[documented]` (fopdoc,
IMGS; wiki, GetImageSpaceTrait). A cell and a worldspace name one `[documented]` (fopdoc, CELL,
WRLD). A modifier changes each of those numbers by a factor and a sum that follow a curve over its
duration, and adds a blur, double sight, a blur from the middle, a depth of field, a tint and a
fade `[documented]` (fopdoc, IMAD; wiki, GetImageSpaceModTrait). A weather names one modifier for
each time of the day `[documented]` (fopdoc, WTHR).

**What the engine does.**

- **Fog** is one function in the materials of the game, so the ground, models, water, particles
  and the far land fade alike. With a power of 1 its share grows as that of Bevy's linear fog; the
  power is one number more. It is mixed in the numbers of a screen and not as light, which is a
  `[hypothesis]` (`fog-curve`). The sky fades into the same colour at the horizon. Past the clip
  distance of a room nothing is drawn.
- **An image space** is the look of the screen in a place: the one of the cell, else that of the
  worldspace, else none. The modifiers that are on change it: those of the weather by the time of
  the day, and those that the simulation holds for the player.
- Adapting, the glow and the depth of field are Bevy's. Saturation, contrast, brightness, tint,
  fade, double sight and the two blurs are one pass of ours over the picture, plain sums that a
  test can check with a grey picture. Which sums the original makes of its numbers is a
  `[hypothesis]`, and so is its curve from light to screen (`image-space-curve`). No shader of the
  game is read for it, ever.

**Built since #755: the colours of a place**, in both looks. The image space of a room and of a
worldspace, the modifiers of the weather mixed by its times of the day, and the pass with
saturation, tint, brightness, contrast and fade. The claims are in
[image-spaces.md](../../specs/weather/image-spaces.md).

- **The formula is one of three**, chosen by its picture, and says so. In the numbers of light instead
  of the screen New Vegas gets dark and brown. With the tint as a flat colour both games lose their
  dark parts.
- **The eye and the glow are no part of it in the original look** until `image-space-eye` is
  answered: both stay off there. In the enhanced look they are ours, and the numbers of a place move
  them from the middle of all places, up to a bound.
- **The factor of the sun is read and not used.** With it and without an eye Fallout 3 is burned out.
- **`graphics.colour-filter`** is how much of the tint is seen, 100 in both looks. The original has no
  such setting; many players take the orange of New Vegas away with a mod.
- **`graphics.lights-keep-colour`** is an addition, on in the enhanced look. At night the numbers of the
  Capital Wasteland, 0.55 of the saturation and 0.63 of a green tint, leave a flame a fifth of its colour, and
  it is grey. The modifier of a weather replaces the numbers of the worldspace, so nothing counts twice there.
  So the original look keeps the grey fire until the original game was seen (`image-space-curve`). In the
  enhanced look what shines by itself keeps its own hue where the place leaves it less colour than it has. A
  warm day leaves it more: the tint takes the blue of the sky behind a flame out of it, and with its own hue
  such a flame would be pink. So this pass never gives a pixel less colour. The option also decides what a
  flame adds to the picture: its light with it, and its number without it, as the games do `[hypothesis]`.
  Numbers that are added go over white at once, which gives a yellow heart in the original look and a pink one
  in the enhanced look by day. So with the option the hue of a bright fire is moved from red to yellow, and no
  farther. A material says in the alpha of the picture, which nobody sees, how bright its own light is,
  and the pass reads it. A wall in the light of a fire takes a little from the alpha instead, by how
  much of the hue of its light is that of lamps: how far apart the largest and the smallest of the three
  numbers of the lamps are, as a part of the largest number of all light. So a white lamp gives nothing,
  a fire by day little, and a wall beside a fire at night most of its hue. Smoke before it gives back by
  its alpha what it hides. A beam of light in the dust has a mark, because nothing in the files tells it
  from a flame `[observed]`: of the unlit surfaces that add their light, nearly all have the same block,
  the same mixture and a fade, whether the name of their picture says fire, beam or haze. So only what
  is bright enough counts, and a strong beam keeps some of its colour.
- **Not built:** a modifier that a script or an effect switches on. Its record is read with its curves,
  and nothing of the simulation says yet which ones are on. Blur, double sight and the depth of field
  are not read.

**Left out for now.** The blur of movement. The night sight and the blur when hit, which come with
the fights.

### Weather

**The files.** A weather has four layers of clouds, each with a picture, a speed and a colour for
each time of the day; a speed of the wind; how fast it comes and goes; a glare of the sun; when
rain or snow fades in and out; when, how often and in which colour lightning comes; its class; a
model of what falls; and sounds of four kinds: plain, for what falls, for wind and for thunder
`[documented]` (fopdoc, WTHR; wiki, GetWeatherTraitNumeric, GetWeatherTexture,
GetWeatherPrecipitationModel). A climate lists weathers, each with a chance and perhaps a global
`[documented]` (fopdoc, CLMT). A region can list weathers the same way, with a priority and a mark
that it overrides, and sounds by the class of the weather `[documented]` (fopdoc, REGN). A cell
lists its regions `[documented]` (fopdoc, CELL). When the game draws anew, what the volatility of
a climate does, and how the direction of the wind is chosen are each a `[hypothesis]`
(`weather-choice`, `wind-direction-rule`).

**What the engine does.**

- **Which weather.** For the place of each player: the region of the cell with the highest
  priority that lists weathers, else the climate of the worldspace or of the parent that it takes
  the climate from. The draw is by the chances, in `nvsim-weather`.
- **The change.** The old weather goes over into the new one in the time that the weather says, or
  that a script has set `[documented]` (jip-weather C9). Every colour, distance and speed is mixed
  by the share.
- **Clouds** are four layers on the dome, each moving at its speed, lit and coloured as the table
  of the sky says.
- **What falls** is drops and flakes of this engine around the camera, as dense as the fade says, because no
  weather of the two games names a model `[observed]`
  ([what-falls-counted](../../specs/observations/what-falls-counted.md)). A mod that names one gets the drops of the engine too,
  until the particles ([below](#particles-and-textures-that-move)) can play it around the camera. Emitters that stand in the world and
  rain are particles like any other ones.
- **Under a roof it is dry.** The simulation knows every solid shape around the camera, so it says how high the highest one is over each
  of 256 by 256 points, half a metre apart. That is worked out beside the game when the camera went 16 metres, and the graphics card gets
  it as numbers: a drop below the roof of its point is not drawn. A picture of the depths from above would show each leaf, and drawing
  all things once more would make a frame stutter. `rain-shelter` still asks what the original does.
- **The ground gets wet** in the shaders of the ground and of things, by how long it has rained and where no roof is. What is rough keeps
  55 in 100 of its number and what is smooth 80. On what is level water stands, in patches some metres wide where the bumps are flat,
  and elsewhere is a film that counts a third. It mirrors as water does, 2 in 100 from straight above and more the flatter one looks,
  but a film at most 30 and standing water at most 60, so the ground and its shadows are seen through it. What it mirrors is the sky from
  above, never brighter than the mean of the sky, and something as dark as houses along the ground. So a road gets darker by the rain.
  It has a setting of its own, `graphics.wet-surfaces`.
- **Lightning** is a flash of the light around and of the clouds in the colour of the weather,
  at moments that hang on the time of the place alone. The sound for thunder is to come. It never flashes more than twice in a second.
  Its switch is beside the other ones for comfort in the settings, and Reduce motion switches it off too.
- **Sounds** of the weather and of the region go to `nvengine-audio` as sounds that last, with
  the share of the change as their loudness.

**Left out for now.** Rings of drops on water, and splashes. Houses in the water that stands on a road. Clouds that throw shadows.

### Water

**The files.** A cell has a mark that it has water, a height, a kind of water and a picture of
noise; a worldspace has a kind, a height by default, a kind and a height for the far water, a
picture of noise and marks for no far water and no far noise `[documented]` (fopdoc, CELL, WRLD;
wiki, GetCellFlag, GetWorldspaceFlag). A kind of water has an opacity, two marks (harms,
mirrors), a sound, an effect on who is in it, a harm, and the look: a colour for shallow and for
deep water and one for the mirror image, how strongly it mirrors by the angle, the strength of the
sun on it, fog above and below, three layers of noise each with a direction, a speed, a scale and
a height, and numbers for rain and for waves around things `[documented]` (fopdoc, WATR of both
games; wiki, GetWaterTrait). Water can also be placed as a thing with a model, with marks for
what it mirrors and what is bent behind it `[documented]` (fopdoc, PWAT), and an activator can
name a kind of water `[documented]` (layout `acti`).

**What the engine does.**

- A surface at the height of the cell, one piece for each cell that has water, and placed water as
  its model. Bevy has no water; it is a material of ours.
- The colour goes from shallow to deep by how much water is below, from the picture of the depths.
  The three layers of noise move the surface. It mirrors by the angle: the sky always, and with
  the mark for mirroring also what is on the screen, by Bevy's reflections in screen space, where
  the step of quality allows.
- Below the surface: the fog and the colour of the water for the camera, and the surface seen from
  below.
- What counts (where water is, how deep somebody is in it, harm) is in the simulation and waits
  for nothing here.

**Left out for now.** A true mirror image of land and people, which the marks of placed water ask
for. Bent light behind water. Rings and waves around things. The water of the day, of the night
and of below that a kind can name, which the page calls unused `[documented]` (fopdoc, WATR).

### Particles and textures that move

**The files.** The model format has particle systems: a system with its data, emitters in the
shape of a box, a cylinder, a ball or a mesh, and modifiers that are applied one after the other
for age and death, gravity, drag, colour, growing and fading, turning, new particles from old
ones, and things that particles bounce off `[documented]` (PyFFI, the list of blocks). Their
fields are in the public description of the format; the spec is not written (`specs/nif/particles`
in V8a). An addon node is a record with a model, a number and a limit of particles `[documented]`
(fopdoc, ADDN); that a model fastens one by a node with the same number is a `[hypothesis]`
(`addon-node-index`). Textures that slide, turn and change with time are in the spec of #556 (C40
to C43). A controller that shows a row of pictures one after the other, one that shows and hides,
and one that changes a shape are named and not read yet.

**What the engine does.**

- A particle system is a function of its file, a seed and its age, in a crate without Bevy. So the
  number of particles and the box around them are tests without a graphics card. It runs on the
  processor, on other threads, and the backend draws all particles of a kind as one batch of
  squares that face the camera (P34).
- Fire, smoke and steam are models with such systems, placed like any thing `[hypothesis]`
  (`place-block-counts` says how many). They need nothing more than that.
- A limit for each system from its file, one for an addon node from its record, and one for the
  whole picture from the budget.
- A thing that moves by itself (a fan, a sign) plays the movement of its file. The reader of
  animations has it `today`.

**Left out for now.** Particles that fade where they touch a wall. Shots, explosions and casings,
which come with the fights; their records are in the table.

### Marks on surfaces

**The files.** An impact has a model, a duration, a way to turn, a sound, and the data of a mark:
least and most width and height, depth, shine, a colour, a texture set and whether its alpha is
mixed or tested `[documented]` (fopdoc, IPCT; wiki, GetImpactDataTrait). A set of impacts names
one for each material that is hit `[documented]` (layout `ipds`). A texture set can carry the same
data of a mark `[documented]` ([jip-textures](../../specs/script/jip-textures-water-weather-worldspace.md)
C2). That a mark placed in the editor is a reference to such a texture set is a `[hypothesis]`
(`place-record-counts`). A placed thing can list marks that lie on it `[documented]` (fopdoc,
REFR). A shape of a model can be marked as a mark itself (surfaces, C48).

**What the engine does.** Placed marks and marks of shots are Bevy's clustered decals, a box that
throws its texture on what is inside. Where a graphics card lacks what they need, a flat piece
just above the surface takes their place. Marks inside a model are drawn by the material of #556.
The engine keeps a number of them and lets the oldest go first; which one the original lets go is
a `[hypothesis]` (`mark-limit`). Marks are not saved.

**Left out for now.** Blood on walls and on bodies, and marks that stay on things that move.

### Grass, plants, trees and wind

**The files.** A land texture lists grasses `[documented]` (fopdoc, LTEX). A grass has a model, a
density, a least and a most slope, a distance from water with a rule, ranges for place, height and
colour, a period of its wave and three marks `[documented]` (fopdoc, GRAS; wiki,
GetGrassTraitNumeric). So grass grows where its land texture lies; how the opacity of the texture
and the density give the places is a `[hypothesis]` (`grass-placement`). A tree is a record with a
file of the tree program, a picture of leaves, seeds, numbers for leaves and for how it rocks and
rustles, and the size of its flat picture `[documented]` (fopdoc, TREE; wiki, Tree). The file
holds settings and no mesh, and how a tree grows from them is not public
(`docs/research/faces-lips-and-trees.md`, which comes with #538). Far trees are a list of
places and one picture with all kinds ([the far land](#the-far-land)).

**What the engine does.**

- Grass of a cell is grown when the cell comes near, on another thread, as a function of the land,
  the grasses and the place of the cell. The same cell gives the same grass, on every machine and
  after every load. All blades of one kind are one batch.
- Grass sways by its period and the wind of the weather, as a move of its upper corners. That is
  cheap, so it is not put off.
- A tree of a tree record is drawn as two crossed flat pictures of its kind, in the size of its
  record (P35). The picture that a tree record names is one of leaves `[documented]` (wiki, Tree).
  A picture of the whole tree lies in the folder `textures/trees/billboards`, with the name of the
  tree file: 3 of 3 records of New Vegas and 9 of 9 of Fallout 3 have one `[observed]` (the records
  and the names in the archives, counted on 2026-12-27). A tree of a mod that lacks it has the
  picture of the far trees, and one that has neither is left out and named in the report until
  V13. A tree that is a plain model is a thing like any other.
- The normal and the gloss of the land textures are not here. The ground is a material of the
  backend, so V1 draws them with the lamps, for which the ground needs them. V9 edits nothing of
  the backend.

**Left out for now.** Trees grown from their file, and their sway. Group V13 follows the count of
how many trees need it (`tree-file-layout` of #538).

### The far land

**The files.** For each worldspace: blocks of land as models for squares of 4, 8, 16 and 32 cells
with a colour and a normal picture each, blocks of far things with one shared picture, lists of far
trees for squares of 8 cells with a list of kinds and one picture, and a settings file that names
the south-west cell ([terrain](../components/lodwright/spec/terrain-lod.md),
[objects and trees](../components/lodwright/spec/object-lod.md) and
[settings](../components/lodwright/spec/lod-settings.md) of lodwright, each with its tag). A
placed thing has marks for "seen from afar" and "high priority", three numbers for the distance
that no page explains, and marks for a stand-in and for full shading far away `[documented]`
(fopdoc, REFR; layouts `refr` and `stat`). V5 does not use the three numbers until
`place-record-counts` and a page say more. A region can list stand-ins `[documented]` (fopdoc,
REGN). A worldspace says whether it takes the far land of its parent `[documented]` (fopdoc,
WRLD).

**What the engine does.**

- **One reader for the files of the game.** lodwright writes the kinds of file of the game at the
  places of the game (its specs above), so its files need no second reader, and whichever file
  wins in `nvdata-vfs` is drawn. A file of another tool that the reader cannot read costs that
  block, and the report names it (rule 7).
- **Which block.** The coarsest level far away, a finer one nearer, by the distance in cells, with
  a setting for each of land, things and trees that works while playing.
- **Near and far never show the same thing.** The seam has the square of near cells. A far
  block is cut along it, pixel by pixel, so there is no gap and nothing lies twice, and the
  square moves when a cell comes or goes. A far tree is left out by its cell. How the original
  joins the two is a `[hypothesis]` (`near-far-change`); ours needs no answer to be right.
- **Far water** is one sheet at the far height in the far kind, unless the worldspace says no. It
  is drawn by the water part with the one material of water, and cut at the same square. So the
  far land holds no water of its own.
- A world without these files has no far land. The load report says so and names `raul lod
  generate`, which makes them.

**Left out for now.** A soft change between two levels. Lit windows far away at night. Far land
made from the plugins while playing.

### Doors, rooms and portals

**The files.** A door names the door it leads to and where one stands there `[documented]`
(fopdoc, REFR). Placed boxes and balls bound groups of things, placed planes hide what is behind
them, and placed rooms are joined by portals `[documented]` (fopdoc, REFR). A public paper from
the making of Fallout 3 says how they work: a bound that lies wholly behind a plane is not drawn,
and from inside a room only what is seen through its portals is drawn, portal after portal
`[documented]` (wiki, Occlusion Culling). The model format has bounds of its own `[documented]`
(PyFFI, the list of blocks).

**What the engine does.**

- **A door to another place shows nothing of it** `[hypothesis]` (`door-view`): the other cell is
  another space. The engine reads the files of the place behind the nearest doors ahead of time,
  within the budget of memory, so that the loading screen is short. That is no state.
- **Rooms, portals, bounds and planes** decide what is in the scene of a frame. It is a pure
  function over plain data in `nvengine-places`, with tests that never lose a thing that can be
  seen. It changes no picture, only its cost, so it is not among the first groups. Whether a
  closed door hides what is behind its portal is a `[hypothesis]` (`portal-door`).

**Left out for now.** Hiding things behind other things without the help of the level's author.

### Effects on a person

**The files.** An effect shader has a fill with a picture that moves and fades, an edge with its
own colour and fade, particles that leave the surface, holes that grow by a picture, and models
that are added `[documented]` (fopdoc, EFSH; wiki, GetEffectShaderTraitNumeric). A magic effect
names a lamp and two effect shaders `[documented]` (layout `mgef`). A shape can bend what is
behind it (surfaces, C47).

**What the engine does.** The parts of a person are drawn once more with a material for the fill
and the edge, with holes cut by the picture and its threshold over time, and with the particles of
the particle crate. How see-through somebody is, is the alpha of the same material. The glow of a
thing is in the material of #556.

**Left out for now.** Bending of the picture behind a hidden person. It needs a copy of the
picture behind, which Bevy has, and comes when the fights need it.

## What Bevy gives, and what it lacks

The engine has Bevy 0.20.1 (`engine/Cargo.toml`, `engine/Cargo.lock`). Read for this: the
documentation of that version and the notes in its own crates.

| Need | Bevy gives | Used for | It lacks, so it is ours |
| --- | --- | --- | --- |
| Many lamps | Point and spot lights sorted into clusters; 204 in a view where a card has no storage buffers, more elsewhere | Every lamp of a place | The fade of the game, lamps that take light away, flicker |
| Sun and moon | One directed light with shadow maps in up to four steps | `today`, three steps | nothing |
| Light around | One colour for a view | The room or the weather | nothing |
| Fog | Fog by distance: linear, two exponential kinds, one of the air. Fog with volume | The linear case | The power of the game |
| The screen | Adapting of the eye, glow, depth of field, blur of movement, colours, a pass of one's own | Image spaces | The sums and the curve of the game, double sight, the blur from the middle |
| Marks | Decals in clusters (need bindless textures), decals as flat pieces (need the picture of the depths) | Marks | Their number and age |
| See-through things | Sorting by distance; exact order as a setting of the camera, at a cost of memory | Sorting `today`; exact order as an addition, off | The marks of a file for its own order |
| Water | Nothing. Reflections in screen space and a copy of the picture behind | The mirror image, later the bending | The surface, its colours and waves |
| Particles | Nothing | | All of it |
| Land, grass, weather, clouds | Nothing. Many equal shapes are drawn as one batch | Grass, far trees | All of it |
| What is not seen | Leaving out what is outside the view | `today` | Rooms, portals, bounds and planes |
| A sky | An air of its own | Not used: the sky is the real one | Clouds |

Not used at first, because they are additions and start off: fog with volume, dark corners,
shadows of contact, exact order of see-through things, shadows from lamps without the mark. All of them but
the third are packages of [graphics.md](graphics.md#the-order).

## Limits

The machines are those of the [rendering map](../research/engine-map-rendering-2026-12-24.md):
**middle** is six cores from 2020 or later, 16 GB, an SSD and a card with 8 GB, at 1920 by 1080;
**small** is a hand-held with a built-in chip and 16 GB for both, at 1280 by 800. Half of all
frames take at most 8.3 ms on the middle one and 16.6 ms on the small one. Every number below is an
aim for the worst place of its kind and is measured by the bench of each group. They are the budget of the look
`Original`; that of `Beautiful` is in [graphics.md](graphics.md#the-two-looks-and-the-four-presets).

That map gives each set a time, and they add up to 8.1 ms. It leaves out the far land (1.5 ms in
the [map of the world](../research/engine-map-world-2026-12-24.md)) and the shadows of the sun (2
ms), which are on from the start under the real sky. With them it is 11.6 ms, 3.3 ms more than a
frame. So this table shares the frame out anew, and the two maps need its numbers. Its second
column says what each row has in the maps.

The numbers of the maps are aims as well, provisional until the first bench has run, so no
measured number is lowered here. One number is measured: the shadows of today cost 0.7 ms on a
Radeon RX 7900 XTX at 1920 by 1080 (README of `nvengine-render-wgpu`), a card well above the
middle class. Nearly every row is smaller than in the maps. This is where the 3.3 ms come from:

- **Shadows give 1.7 ms.** The maps have 0.8 for shadows and 2 more for the sun. Here the sun and
  the moon have 1.1, and a lamp throws a shadow only where its record marks a spot for it (P38).
  The preset of the middle class draws the farthest of the three steps at half its size; the
  preset of today, with three full steps, is the one above it. This is the boldest number of the
  table.
- **Water gives 0.4 ms.** The preset of the middle class mirrors the sky in water and not the
  things around it, which are the step above.
- **Particles give 0.4 ms.** The limit of the middle class is 10,000 in view and not 20,000, at
  the cost for each that the map has.
- **Grass gives 0.2 ms.** 70,000 blades in view and not 100,000, at the cost for each that the map
  has.
- **Models, lamps, land, marks and the screen give 0.7 ms together**, each a tenth or two, for no
  reason but the sum. Their benches say first whether that holds.
- 0.1 ms of it is kept free.

**The far land keeps its 1.5 ms.** A far block inside the square of near cells is not drawn, but a
block that crosses the square is drawn and cut, and with the camera at a corner of the square
several cross it at once. The bench of V5 measures that case. If it takes less, the time goes back
in this order: things in water, particles, grass.

A group whose bench misses its aim says so in its pull request. Then its part goes one step down
in the preset of that class, or this table is shared out anew in the same change. The sum stays.

| Part | Card, middle | In the maps | Card, small | Main thread, middle | Memory of the card, middle | small |
| --- | --- | --- | --- | --- | --- | --- |
| Models and people nearby | 1.7 ms | 2 ms, with the effects on people | 3.6 ms | 1.0 ms | 2,000 MB | 1,250 MB |
| Land nearby | 0.5 | 0.6 | 1.0 | with the row above | with the row above | |
| Grass and trees | 0.5 | 0.7 | 0.7 | 0.2 | 50 | 30 |
| Far land, things and trees | 1.5 | 0.5 and 1 | 2.6 | 0.2 | 350 | 250 |
| Lamps | 1.0 | 1.2 | 2.0 | 0.3 | 0 | 0 |
| Shadows of sun and moon | 1.1 | 0.8 and 2 | 2.0 | with Bevy's own | 50 | 20 |
| Sky and clouds | 0.3 | 0.3 | 0.6 | 0.1 | 80 | 60 |
| Water, near and far | 0.4 | 0.8 | 0.8 | 0.1 | 40 | 20 |
| Particles and what falls | 0.4 | 0.8 | 0.8 | 0.3 | 30 | 20 |
| Marks | 0.2 | 0.3 | 0.4 | 0.1 | 30 | 20 |
| Effects on people | 0.1 | in the first row | 0.2 | with the first row | with the first row | |
| The screen | 0.5 | 0.6 | 1.0 | 0.1 | 120 | 80 |
| Rooms and portals | 0 | 0 | 0 | 0.5 | 0 | 0 |
| Bevy's own work for a frame | | | | 1.0 | | |
| Kept free | 0.1 | 0 | 0.9 | 0.1 | 250 | 250 |
| **Together** | **8.3 ms** | **11.6 ms** | **16.6 ms** | **4.0 ms** | **3,000 MB** | **2,000 MB** |

The maps have numbers for the middle class only; those of the small one are ours. The main thread
of the small machine has twice the time of each row, 8 ms. The simulation has its
own budget: the weather takes less than 0.01 ms in a tick, and the light on 50 people, each every
3 seconds and never all in one tick, less than 0.05 ms.

**What goes first on a weak machine**, in this order, each as a step of a preset. The preset of
the middle class starts below the full one in steps 2 to 5, as said above:

1. Additions that somebody switched on: shadows from lamps, exact order, dark corners.
2. Reflections of things in water; the sky stays in it.
3. The density of grass, then how far it reaches.
4. The number of particles, by halves.
5. Shadows: the farthest step, then the size of the maps.
6. How far things and trees of the far land reach.
7. How far a lamp is seen, from the farthest on.
8. The number of marks.

**What never goes:** the light of a room, the colours of a weather, fog, the image space, the
surface of water, the far land itself, and the weather that is on. A place stays itself, with less
in it. Nothing steps down by itself at first: the backend reports the time of each part after a
frame, and a later Task can choose a preset from that.

## Mods

| A mod | How it reaches the picture |
| --- | --- |
| Changes a record: a weather, a climate, the light of a room, a lamp, a water, an image space, a grass | The record that wins is the form. Nothing is special about it |
| Replaces a file: a texture, a picture of clouds, a model with particles | The file that wins in `nvdata-vfs` |
| Brings far land of its own, or made by a tool | The same kinds of file. The one that wins is drawn |
| Sets values while playing, through documented functions of the extenders | Rows of the function table over the stores of `nvsim-weather`, `nvsim-light` and `nvsim-world` |
| Is a code mod that changes a rule | Three hooks (D9), each added with the spec of its rule: `weather.pick` (the list with its chances in, a list out), `weather.change-seconds` and `light.amount`. Commands for the weather and the wind go through the gate (D8). Events: the weather changed, lightning struck, somebody went into water |
| Is a code mod that only shows | It reads the rows of the weather and the light with its permission. It may ship values for the effects that the engine offers, as data with a type and a range (D40) |
| Replaces the shaders of the game, or draws by a program of its own | Not run. The shader files of the game are never read, and no program is loaded ([ADR 0042](../adr/0042-no-windows-plugin-loading-in-the-engine.md)). Raul names such mods |

## Every record and file

State today: **read** means that a layout or a reader gives its values; **kept** that the
simulation or the engine holds them; **drawn** that they reach the picture; **nothing** that
nobody reads it. "Both" is New Vegas and Fallout 3. The layouts of this repository hold for both
games except four records that `layouts/fo3/` replaces: containers, default objects, packages and
regions. Only the region is in this table, and its two layouts differ in the sub-records of its
icon and its colour alone, not in its weathers. A weather needs no second layout: its two tables of colours are
read as rows of any length, and the form divides the length by the ten kinds of colour, or by the
four layers of clouds, and gets four times of the day or six. The modifiers of the two more times
are sub-records of their own, which a weather of Fallout 3 does not have. Where a weather has
four times, the day stands for high noon and the night for midnight.

The table was compared with the public lists of the record types of both games, 110 for New Vegas
and 93 for Fallout 3. Neither list has a record for plants that can be picked `[documented]`
(fopdoc, the list of records of each game). So such a plant is a thing of one of the kinds below,
with a model like any other; of which kind is counted by `place-record-counts`.

**Records of a place**

| Record | Game | What it says of the look | State today | Group |
| --- | --- | --- | --- | --- |
| CELL: flags, place on the grid | both | Inside or outside, has water, behaves like the outside, which quarters of land are hidden | kept; the hidden quarters are drawn | V1, V6; the quarters wait for `land-hidden-quadrants` |
| CELL: light, template and its bits | both | Light and fog of a room | read | V1 |
| CELL: water height, kind, noise | both | Water | read | V6 |
| CELL: image space | both | The look of the screen | read | V4 |
| CELL: climate, regions | both | Weather | read | V2 |
| CELL: acoustic space, music (ASPC, MSET, MUSC) | both | Sound of a place, not on this page | read | with the sounds (#439) |
| WRLD: climate, parent and what it takes from it | both | Weather; whose land, far land, water and image space count | read; the parent is kept | V2, V5 |
| WRLD: water, far water and its height, default heights, noise, marks | both | Water near and far | read; the heights are kept | V6 |
| WRLD: image space | both | The look of the screen | read | V4 |
| WRLD: picture of the shade of trees | both | Shade under trees | read | later |
| LAND | both | The ground | drawn | done (#422) |
| LTEX | both | The texture set of the ground, its shine, its grasses | kept; the colours are drawn | V1 for normal and gloss, V9 for the grasses |
| TXST | both | Six textures, marks, data of a mark | read; the colours are drawn | #556, V10 |
| LGTM | both | A template of light for rooms | read | V1 |
| LIGH | both | A lamp | read; its model is drawn | V1 |
| REFR: base, place, angles, scale | both | What stands where | kept, drawn; it turns with #525 | #525 |
| REFR: switched off at the start, a parent that decides | both | Whether it is there | read | #525 |
| REFR: radius, source of the glow | both | A lamp with its own radius; glow from a lamp or a region | read | V1 |
| REFR: where a door leads | both | Doors | read | #525, V12 |
| REFR: box and ball, bound, room, linked rooms, portal, plane, linked planes | both | What is hidden | read | V7 |
| REFR: seen from afar, high priority, data for the distance, stand-in, full shading | both | The far land | read | V5 |
| REFR: mirrored or bent by which water, water that is lit | both | Water | read | V6 |
| REFR: marks that lie on it; a reference to a texture set | both | Placed marks | read | V10 |
| REFR: the seed of a tree | both | Trees | read | V13 |
| ACHR, ACRE | both | People and creatures, not on this page | read | #504, #525 |
| PGRE, PMIS | both | A shot that lies armed or flies in a place, as a placed thing with its model | PGRE read; PMIS nothing, it has no layout | with the fights |
| The kinds of thing with a model (STAT, ACTI, DOOR, CONT, FURN, MSTT, TACT, TERM and all that one can carry) | both | A model at a place | kept, drawn | done; the water of an ACTI is V6 |
| SCOL | both | Many placements of statics as one thing, with one model for all of them | kept, drawn | done |
| ADDN | both | A model with particles that other models fasten | read | V8b |
| ANIO | both | A thing in the hand of somebody who moves, not on this page | read | with the people |
| TREE | both | A tree | read | V9, V13 |
| GRAS | both | A grass | read | V9 |
| WTHR | both; four times of the day in Fallout 3, six in New Vegas | Colours, clouds, fog, wind, what falls, lightning, sounds, modifiers | read | V2, V3 |
| CLMT | both | Which weathers, the times of the sun, sun and moons, the night sky | read | V2, V3 |
| REGN: weathers, sounds, stand-ins | both | Weather of a region; far stand-ins | read | V2, V3, V5 |
| REGN: things, grasses, points of its border | both | What the editor used to fill a region `[hypothesis]` (`place-record-counts`) | read | none until the count |
| WATR | both | A kind of water | read | V6 |
| PWAT | both | Placed water | read | V6 |
| IMGS | both | An image space | read | V4 |
| IMAD | both | A modifier of it, with its curves | read | V4 |
| EFSH | both | An effect shader | read | V10 |
| MGEF: lamp, effect shaders | both | What an effect shows on a person | read | V10 |
| IPCT, IPDS | both | What a hit leaves: a model, a mark, a sound, by material | read | V10, with the fights |
| EXPL, PROJ | both | A lamp, a model, a modifier and impacts of an explosion and a shot | read | with the fights |
| DEBR, BPTD | both | Pieces and blood | read | later |
| CAMS, CPTH | both | A modifier for a camera shot, and its path | read | with targeting |
| GLOB | both | A global that a chance of a weather names | kept | V2 |
| SOUN | both | The sounds of a weather, a region and a water | read; played by #439 | V3, V6 |
| Faces, hair, eyes, races | both | People, not on this page | read | #504, #538 |
| LSCR | both | A loading screen | read | [menus](menus-like-the-original.md) |
| Every other record type | both | Nothing of the look of a place: rules, people, things one carries, speech, paths | read | V14 lists each one, so that a type nobody thought of is seen |

**Files**

| File | Game | What it says of the look | State today | Group |
| --- | --- | --- | --- | --- |
| Plugins and archives | both | Hold all of the above | read | done |
| Model: shapes | both | The form of a thing | drawn | done |
| Model: surfaces, textures that move, shapes that face the camera | both | How a surface takes the light | read with #556; the colours are drawn | #556 |
| Model: skins | both | People | read, kept | #504 |
| Model: particle systems, emitters, modifiers | both | Fire, smoke, steam, rain | named and left out | V8a, V8b |
| Model: a row of pictures, showing and hiding, a shape that changes | both | Things that change | named and left out | V8a |
| Model: lamps | both | A lamp inside a model | named and left out | After the count: V8a reads them, and V8b puts them into the list of lamps that V1 draws |
| Model: bounds, rooms and portals of the format | both | What is hidden | named and left out | V7 |
| Model: a node with several forms by distance, a node that shows one of its children, a node that fades | both | Simpler forms nearby | read as plain nodes | V7 |
| Model: properties of sky, water, tall grass, far land and far trees | both | Which shader of the game a shape asks for | read with #556 | V3, V6, V9, V5 |
| Model: a texture thrown on a place, fog as a property, fog with volume, a camera | both | Not known to be used | named and left out | none until `place-block-counts` |
| Animation file | both | A thing that moves by itself | read, kept | V8b |
| Texture: colours | both | | drawn | done |
| Texture: directions and gloss, glow, height, surroundings with six sides | both | | read; drawn with #556 | #556 |
| Texture: clouds, sun, glare, moons, noise of water | both | Sky and water | read | V3, V6 |
| Tree file | both | The settings of a tree | read by #538 | V9 flat, V13 grown |
| Far land: blocks of four levels, their colour and normal pictures | both | Land far away | read and written by lodwright | V5 |
| Far things: blocks, one shared picture | both | Buildings and rocks far away | the same | V5 |
| Far trees: lists, the list of kinds, one picture | both | Trees far away | the same | V5, V9 |
| Settings file of the far land | both | Where the blocks begin | the same | V5 |
| The simpler model beside a full one | both | What a maker of far things takes. The engine does not read it while playing `[hypothesis]` | read by lodwright | none |
| Settings files of the game: sections for the display, grass, water, far land, marks and weather | both | Distances, numbers and switches | read by `nvdata-ini`; nothing uses them | each group for its keys, by `place-ini-keys` |
| Sounds of weather and water | both | | played by #439 | V3, V6 |
| Shader files of the game | both | The shaders of the original | never read | never (rule 1) |
| Files of faces and lips | both | People, not on this page | read by #538 | #504 |
| Films on a surface | both | | | [menus](menus-like-the-original.md), M7 and M8 |
| Any other kind | | | The table of real files (#540) lists each kind that nobody reads, with its number | V14 |

**Nothing may be missing.** V14 puts the record types and the kinds of file of these two tables
into the lane as a list of data. The report then names every type and kind that an installation has
and the list lacks, and how many places the engine draws completely: all records of the place read,
and nothing of its models left out. A flat tree (P35) counts as drawn, and a tree without a far
picture is named, so the count does not wait for V13.

## The work

Groups that can be built side by side, in the form of
[first-playable.md](first-playable.md#tasks). Each is at most 6,000 lines; the number is an
estimate. Needs: `R` the root workspace only, `E` the engine workspace without a graphics card, `P`
it draws.

A group is several Tasks, and a Task stays in one area of `areas.toml`: a spec in `specs`, a crate
of the simulation in `nvsim`, a reader in `nvdata`, the engine in `engine-app`, rows of the
catalogue in `nvengine`. The parts of a group are named in the order in which they land. The
feature page goes with the part that a player can see (rule 13 of `AGENTS.md`). Each group moves
its rows of `catalogue/nvengine/rendering/` and `catalogue/nvengine/distant_lod/` with its last
part.

```mermaid
flowchart LR
  V0[V0 The frame of a place and the seam for parts] --> V1[V1 Light of a place]
  V0 --> V3[V3 The sky of the game]
  V2[V2 The weather that is on] --> V3
  V1 -- backend --> V3 -- backend --> V10[V10 Marks, effects on a person]
  V1 -- its first part --> V4[V4 Image spaces] & V11[V11 Light that counts]
  V2 --> V11
  V2 -- its rows --> V4
  V0 -- fields and seam --> V5[V5 Far land] & V6[V6 Water]
  V0 -- fields and seam --> V4 & V9
  V0 -- fields --> V7[V7 Rooms and portals] & V12[V12 Behind doors]
  V8a[V8a Particles in files] --> V8b[V8b Particles in the picture]
  V0 -- fields and seam --> V8b
  V5 -- its reader --> V9[V9 Grass and trees] --> V13[V13 Trees that grow]
  V8b --> V10
  V1 & V3 & V4 & V5 & V6 & V7 & V8b & V9 & V10 & V11 & V12 --> V14[V14 A place, whole, without V13]
  X1[#504 people] -.-> V0
  X3[#556 second half] -.-> V1
  V8a -- the reader of models --> V7
  X2[#525] -.-> V6 & V12
  X2 -. lamps that are switched .-> V1
```

**The first three are V1, V2 and V3**, with the small V0 in front. After them an original place
looks most like itself, because they change every pixel of every place, and every other group adds
something to a part of the picture. A room without V1 has the light of a fixed sun, the same in
every room of both games; with it each room has its own colours, lamps and fog. The open land
without V2 and V3 has one light and an empty sky by day; with them it has the colours, the clouds
and the fog of its weather at its hour. Image spaces (V4) change every pixel too and come fourth,
only because their curve has to be measured before they can be right. The far land (V5) is next:
it fills the gap between the last cell and the sky.

**The backend** is touched by three groups, one after the other: V1, V3, V10. They follow #504
and the second half of #556, which hold it now. Of [graphics.md](graphics.md), G7 comes after V1, and G10
and G11 after V10; each adds a folder of its own. Everything else draws in a part of its own.

**What can start today:** V2 as a whole, which is ticket #575; the seam of V0; V8a when #556 has
left `nvdata-nif`; and the specs and the forms of V1, V4, V5, V6, V9 and V10, which are in the root
workspace and wait for nothing. The mirrors wait for the fields of V0, which wait for #504. A part
that draws waits for the seam alone. No group waits for a page that is not saved yet: its spec
writes a `[hypothesis]` where the page is missing ([pages to save](#pages-to-save)).

| # | Goal | Paths | Waits for | Lines | Made-up files show | Only real files show | Needs |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V0 | The frame of a place: every new kind of thing as a field of `SceneFrame` in a file of its own with its numbers for the digest; the seam for parts, `nvengine-wgpu-seam`, with its types and a shared piece of shader that changes nothing yet; the empty crates `nvengine-places` and `nvsim-scenery` with folders that the build finds; their lines in `areas.toml` | `engine/crates/nvengine-render/src/place/`, `engine/crates/nvengine-testkit/src/digest.rs`, `engine/crates/nvengine-wgpu-seam/`, `engine/crates/nvengine-places/`, `crates/nvsim-scenery/`, `areas.toml` | #504, which holds the frame and the digest. The seam waits for nothing and lands first | 1,200 | The hash of a scene changes with each new field and with nothing else. A made-up part of twenty lines draws through the seam, without the backend | nothing | E |
| V1 | Light of a place. Parts: the spec and the forms of room light, templates and lamps; the mirror with flicker and pulse; in the backend lamps in clusters with the fade of the file, lamps that take away, the light of the room, fog with its power as the body of the shared piece of the seam, and the normal and gloss of the ground | `specs/light/`, `crates/nvsim-light/`, `engine/crates/nvengine-places/src/light/`, `engine/crates/nvengine-render-wgpu/`, `engine/crates/nvengine-wgpu-seam/`, `catalogue/nvengine/rendering/lighting.toml` | V0; for the backend #504 and #556; #525 for lamps that are switched, which the mirror reads and does not edit | 5,200 | A room of boxes: points on a wall against numbers worked out by hand, at three distances and three exponents. A template gives exactly the values of its bits. 1,000 lamps with 100 in view stay in the budget, and none goes out because another came near | How many rooms and lamps there are, and the most lamps in one view. Whether the fade and the flicker are those of the original (`lamp-falloff`, `lamp-flicker`) | R, E, P |
| V2 | The weather that is on (#575). Parts: the spec; forms of weather, climate and region; the store with the draw, the change and the wind; the day by the climate; the rows of the documented functions; the save; then, as a Task of its own, the join in `nvsim-game` | `specs/weather/`, `crates/nvsim-weather/`, `crates/nvsim-game/src/domains/weather.rs` | none; a page that is missing is a `[hypothesis]` in its spec | 4,200 | A made-up weather with four times of the day and one with six give the same kind of form. The same seed gives the same weathers for a year on three systems. A region with a higher priority wins. Two players in two worlds have two weathers, and one hash on both machines. Two players in two regions of one world both get the weather that a made-up script sets | How often the original draws and what volatility does (`weather-choice`); the unit of the times (`climate-timing-unit`); four or six times in the plugins of both games in one (`weather-times-of-day`) | R |
| V3 | The sky of the game. The light by day (#748) and at night (#755), the fog outside, the clouds, the sky of the original, rain, snow and lightning are built. Parts: the weather mirror with the colours by the real sun or by the climate, and its sounds; in the backend four layers of clouds over the real sky, the fog at the horizon, lightning; then the sky of the original for the switch: the dome, sun and glare, moons, the night sky | `engine/crates/nvengine-sky/`, `engine/crates/nvengine-render-wgpu/src/sky/`, `docs/features/engine-sky.md`, `docs/adr/0059-the-sky-is-the-real-one.md` | V0; rows of V2, made by hand at first; V1 for the backend. The sounds go through what #439 built | 5,500 | A day in a minute as 24 small pictures. A cloud of a made-up picture moves by its speed and hides a star. No colour jumps by more than 2 of 255 between two frames of a change. With the switch off the made-up sun is where the made-up climate puts it | The score of pictures with the switch off against the original (T3); how colours go between two times (`day-parts`) | E, P |
| V4 | Image spaces. The colours of a place are built (#755); the modifiers that a script switches on are not. Parts: forms of image spaces and modifiers, the store of modifiers of a player; the mirror, which also takes the modifier of the weather at its time of the day from the rows of V2; one pass of plain sums in the folder `image_space/` of the crate of the screen. Adapting, glow and depth of field are packages G3 and G9 of [graphics.md](graphics.md), which take the numbers from here | `crates/nvsim-light/src/screen/`, `engine/crates/nvengine-places/src/screen/`, `engine/crates/nvengine-wgpu-screen/src/image_space/` | G1 of graphics.md, which makes the crate; the first part of V1, which is its forms; V0 for its fields and the seam; rows of V2, made by hand at first | 4,000 | A grey picture of a known brightness in, a number out, for each value. A modifier at three moments of its curve. Two modifiers at once. A made-up weather changes the tint when its time of the day changes | The curve of the original (`image-space-curve`) | R, E, P |
| V5 | The far land. Parts: `nvdata-lod` moved through the ledger; the marks of references; which block at which level, and the square of near cells; the part that draws land, things and trees and cuts them at the square | `crates/nvdata-lod/`, `ports/ledger/`, `crates/nvsim-scenery/src/far/`, `engine/crates/nvengine-places/src/far/`, `engine/crates/nvengine-wgpu-far/` | V0 for its fields and the seam | 5,500 | A made-up world with far land from `lodwright-testkit`: a full turn changes no level, a walk over 32 cells shows no hole and no pixel of the sky below the horizon, and no thing is seen twice. A bench with the camera at a corner of the square of near cells, where several far blocks cross it | How many blocks of each world are read, and their memory; `near-far-change` | R, E, P |
| V6 | Water. Parts: where water is and of which kind, and how deep somebody is in it; the look of a kind; the mirror; the part with the surface, its colours, noise, mirror image and the view from below, and the far sheet | `crates/nvsim-world/src/water/`, `crates/nvsim-physics/src/water/`, `crates/nvsim-scenery/src/water/`, `engine/crates/nvengine-places/src/water/`, `engine/crates/nvengine-wgpu-water/` | V0 for its fields and the seam; #525 for `nvsim-world` | 5,000 | A pool: the colour at three depths, the horizon in the mirror image, the view from below. A far sheet ends where the near cells begin. The share of a body under water, without a screen | How many cells have water, of how many kinds; `water-look` | R, E, P |
| V7 | Rooms, portals, bounds and planes. Parts: a spec of the bounds in models and their reader; the forms; what is seen, as a pure function | `specs/nif/`, `crates/nvdata-nif/`, `crates/nvsim-scenery/src/rooms/`, `engine/crates/nvengine-places/src/visible/` | V0; `nvdata-nif` after #556 and V8a | 3,500 | Ten rooms in a row: only those behind portals in view are in the scene. For a thousand views at random, nothing that a ray from the camera reaches is ever left out | How many rooms, portals and planes the games have, and what a crowded place costs with and without them; `portal-door` | R, E |
| V8a | Particles in files: the spec from the public description, the reader, its writer for tests and a fuzz target; a row of pictures, showing and hiding | `specs/nif/particles.md`, `crates/nvdata-nif/src/particles/`, `crates/nvdata-testkit/` | `nvdata-nif` after #556 | 3,500 | Every kind of block is written and read back the same; a damaged one is refused or named | How many systems of which kinds the games have, and what is still left out (`place-block-counts`) | R |
| V8b | Particles in the picture. Parts: the rule as a function of file, seed and age; addon nodes; emitters in the scene; the part that draws; what falls from the weather; things that move by themselves | `engine/crates/nvengine-particles/`, `crates/nvsim-scenery/src/addon/`, `engine/crates/nvengine-places/src/emitters/`, `engine/crates/nvengine-wgpu-particles/` | V0 for its fields and the seam; V8a | 4,500 | The number and the box of the particles at five ages, without a card. One picture at a fixed age. 10,000 particles stay in the budget of the middle class | Whether smoke and fire look as in the original (T3); `addon-node-index` | E, P |
| V9 | Grass and trees. Parts: forms of grass, land texture and tree; the grass of a cell as a function; the part with batches, sway and flat trees | `crates/nvsim-scenery/src/plants/`, `engine/crates/nvengine-places/src/plants/`, `engine/crates/nvengine-wgpu-plants/` | V0 for its fields and the seam; the reader of V5 for the picture of trees | 4,500 | A hill with four textures: grass only where its texture lies, none on a slope that is too steep or too near to water. The same cell grows the same grass. 70,000 blades stay in the budget of the middle class | `grass-placement`; how many trees are tree files, how many are models, and how many kinds have no far picture | R, E, P |
| V10 | Marks, and effects on a person. Parts: forms of impacts, marks and effect shaders; which marks live; in the backend clustered decals with their stand-in, and the second material on a person; and the state that counts: which effect shaders play on whom, how see-through and how bent a person is, with their documented functions and the save | `crates/nvsim-scenery/src/marks/`, `crates/nvsim-scenery/src/effects/`, `crates/nvsim-actors/src/shown/`, `engine/crates/nvengine-places/src/marks/`, `engine/crates/nvengine-render-wgpu/` | V3 for the backend; V8b for the particles of an effect; the pages on these functions | 5,800 | A mark on each side of a box is seen on that side and on no other; the oldest goes at the limit. A fill, an edge and holes at three moments. An effect that a made-up script puts on is there after a save and a load | `mark-limit`; whether the kinds of mark work on Metal, DirectX and Vulkan | R, E, P |
| V11 | Light that counts: the light on a person and at a point, every 3 seconds, with its two documented functions and the hook | `crates/nvsim-light/src/amount/`, `crates/nvsim-game/src/domains/light.rs` | The first part of V1; V2 | 2,500 | A table of rooms, lamps, distances and hours gives the number, and one more lamp that gives light never makes it smaller. A lamp that takes light away has a case of its own, and whether it counts is part of the request | `light-amount-rule` | R |
| V12 | Behind doors: the files of the place behind the nearest doors are read ahead of time, within a budget | `engine/crates/nvengine-places/src/doors/` | V0; #525 | 1,000 | A made-up house: its room is in memory before the door is used, and gone when the player walks away | How much shorter a loading screen is | E |
| V13 | Trees that grow from their file | `crates/nvdata-tree/`, `engine/crates/nvengine-wgpu-plants/` | V9; the answer to `tree-file-layout` of #538 | open | | | |
| V14 | A place, whole: the program lists the parts; an example walks through a made-up room and land with all of it; the feature page; the list of types and kinds for the lane | `engine/crates/nvengine-app/`, `engine/crates/nvengine-systest/`, `crates/nvdev-systest/`, `docs/features/` | all but V13 | 1,500 | The example, as pictures of made-up places. The list of the lane is compared with the types of the bases of all references of a made-up plugin, so a type with a model that the list lacks fails the test | How many places of each game are drawn completely | P |

**Files that several want.**

| File | Rule |
| --- | --- |
| `engine/crates/nvengine-render-wgpu/` | #504, then #556, V1, G7 of graphics.md, V3, V10, then G10 and G11. No other group edits it |
| `engine/crates/nvengine-render/src/frame.rs`, `builder.rs`, the digest | #504, then V0 alone. After it a kind is its own file |
| `engine/crates/nvengine-places/`, `crates/nvsim-scenery/` | One folder for each group, found by the build. V0 makes the crates |
| `engine/crates/nvengine-wgpu-seam/` | V0, V1 and G5 of graphics.md made it, one after the other. A part that needs one more value asks for it in a Task of its own, or waits for V14 |
| `engine/crates/nvengine-assets/` | It is there `today`. #556 holds it; after it a new kind of converted thing is a file of its own: V8b for particle systems. V5 and V9 use the converters that are there |
| `crates/nvsim-light/` | V1 makes it; V4 and V11 have a folder each |
| `crates/nvsim-actors/` | V10 adds one folder, `src/shown/`, and edits no other file of it |
| `crates/nvdata-nif/` | #556, then V8a, then V7 |
| `crates/nvsim-world/` | After #525: V6 only. V1 and V11 read its rows of references and edit nothing in it |
| `crates/nvsim-game/` | A join is a small Task of its own, one at a time, as in first-playable |
| `areas.toml` | V0 adds the lines of all eight new engine crates at once, because its Task says so. The file lets a crate have its area before it exists. A new crate of the root workspace needs no line: its family is a pattern there |
| `engine/crates/nvengine-app/` | V14 only |
| `docs/features/INDEX.md` | Written by `cargo xtask features`. Whoever lands second runs it again |
| Lock files | No dependency from outside in the whole plan. A new crate adds its own lines to the lock file of its workspace, and its pull request says so |

Of the sixteen groups, 3 are `R` only, 3 end with `E` and 9 end with `P`. V13 is open, and nothing
waits for it. Without it they are about 57,000 lines. A group keeps its drawing part for its end,
so that a machine draws for one group at a time.

## Open points

Provisional, in the form of the README. In each row the recommended choice is the decision.

| # | Question | Decision | Alternatives |
| --- | --- | --- | --- |
| P31 | What the switch of the sky shows when it is off and a game is played | The sky of the original, from the files of the game. The plain sky stays for made-up worlds and tests | The plain sky, as today |
| P32 | What the weather of the game does under the real sky | It gives clouds, fog, wind, what falls, sounds, image spaces and the colours of the light, in step with the real sun. Sun, moon and stars of the game are not drawn | The real sky lights with its own colours; or the colours follow the clock of the game |
| P33 | What a script is told of day, night and moon | What the climate of the game says, whatever the sky shows, so that no setting of the picture changes the game | What the almanac says, for every player |
| P34 | How particles are worked out | A rule of ours on the processor, as a function of file, seed and age | A crate from outside that works on the graphics card |
| P35 | Trees of a tree file, until they can be grown | Two crossed flat pictures in the size of the record | Nothing in their place; or a tree that is only like the real one |
| P36 | Where a new part of the backend lives | In a crate of its own that reads the scene and the small crate of the seam. It makes P11 wider: "the wgpu backend" is then that crate and its parts, and still nothing else sees Bevy's renderer | In a folder of the one backend crate, as P11 reads today |
| P37 | How the engine gets records that only look | As forms and rows of a crate of the simulation, in no store, hash or save | A second way from the record table to the engine |
| P38 | Shadows from lamps | Only from a spot that its record marks for it. From others as an addition: off, and on in the look `Beautiful` for a number of lamps | From every lamp |
| P39 | Whose weather a script sets, with several players | That of the whole worldspace of the player for whom the script runs | That of every worldspace; or only that of this player's region |

## For the owner

Few, and only of taste or money. Each has the answer that this page builds on.

1. **Off means the sky of the original (P31)?** Recommended: yes. It is the only way in which the
   sun, the moons and the night sky of the game's files are used at all, and the checks against
   the original need it.
2. **Whose colours light the land under the real sky (P32)?** Recommended: those of the weather of
   the game, in step with the real sun. The places were built for them. The other way keeps the
   look of today and makes every weather look alike.
3. **Flat trees at first (P35)?** Recommended: yes, so that the land is not bare while nobody
   knows how the tree files grow.
4. **A particle rule of our own (P34)?** Recommended: yes. It costs about 1,500 lines and no
   dependency, and a test can read it. A crate from outside would have to be raised with every
   version of Bevy, and its rules are not those of the files.
5. **The order of the measurements.** They need the owner's machine and time. Recommended first:
   the [pages to save](#pages-to-save), then the counts of the lane (`place-record-counts`,
   `place-block-counts`), then `lamp-falloff`, `fog-curve` and `image-space-curve`, because V1, V3
   and V4 wait for them to be right, and they can share one recording.

## For observation

None of these is written yet. The group that needs one writes it from the template, with this
id. Rung 2 reads the player's files as data, through the lane `cargo xtask game-data`, and gives
numbers only. Rung 3 watches the running game, with a documented function of an extender or a
ruler on a picture that stays private, and waits for the capture machine (#52).

| Request | Rung | Answers | For |
| --- | --- | --- | --- |
| `place-record-counts` | 2 | For each game: how many records of each type of the table; how many references by the type of their base; how many have each field of rooms, portals, planes, glow, radius, far data, marks and water; the ranges of the three numbers for the distance | all |
| `place-block-counts` | 2 | Which blocks of particles, lamps, bounds, forms by distance and controllers the models have, as names and counts | V1, V7, V8a |
| `weather-times-of-day` (done) | 2 | How many times of the day the colours of a weather have, in both games and in both in one | V2 |
| `climate-timing-unit` | 2 | The range of the four times of a climate | V2 |
| `addon-node-index` | 2 | Whether the numbers in models are the numbers of addon nodes | V8b |
| `place-ini-keys` | 2 | The names of the keys that touch the look, and their values as shipped | each group |
| `lamp-falloff` | 3 | The brightness of a wall at ten distances from a lamp, for three exponents | V1 |
| `lamp-flicker` | 3 | The brightness of a lamp over ten seconds, for each of the four marks | V1 |
| `room-shadows`, `room-like-outside` | 3 | Whether the directed light of a room throws a shadow; what a room that behaves like the outside shows | V1 |
| `light-amount-rule` | 3 | The documented number for the light on a person, at steps from a lamp, by the hour outside, and in a room with the light around alone. It can share the room of the open request `actor-notice-parts` | V11 |
| [`fog-curve`](../../specs/observations/fog-curve.md) | 3 | The brightness of a white card at ten distances, for three powers | V1, V3 |
| [`shapes-of-the-sky`](../../specs/observations/shapes-of-the-sky.md) | 2 | done: which parts the models of the sky have, and which picture is on which | V3 |
| [`clouds-of-a-weather`](../../specs/observations/clouds-of-a-weather.md) | 3 | How clouds move, which colours they have, and how one weather's become the next one's | V3 |
| [`what-falls`](../../specs/observations/what-falls.md) | 3 | When it rains and flashes in a made-up weather, and what a flash lights | V3 |
| `day-parts` | 3 | The documented colour of the sky every ten minutes of a day | V3 |
| `light-of-a-weather` | 3 | The brightness of grey cards in the sun and in the shade of a made-up weather | #748, V4 |
| `weather-choice` | 3 | The weather every hour for thirty days, in a climate, in a region, and with two volatilities | V2 |
| `wind-direction-rule`, `moon-phase-rule` | 3 | The documented direction of the wind at each change; the documented phase each day | V2 |
| `image-space-curve` | 3 | Cards of known colours in, the numbers on the screen out, for each number of an image space alone, for two at once and for five image spaces | #755 |
| `image-space-modifiers` | 3 | What of a modifier counts, how several of them go together, and what lies between two times of the day | #755, V4 |
| `image-space-eye` | 3 | The time and the aim of adapting, the glow, and the factor of the sun | V4, G3 |
| `water-look` | 3 | The colour at three depths; what the mirror image holds | V6 |
| `near-far-change` | 3 | At which distance a far block goes, and whether both are ever seen | V5 |
| `grass-placement` | 3 | The number of blades on a flat test cell, for three densities and three opacities | V9 |
| `mark-limit`, `rain-shelter`, `door-view`, `portal-door` | 3 | Which mark goes first; whether rain falls under a roof; what is seen through a door; whether a closed door hides its portal | V10, V3, V12, V7 |

## Pages to save

The GECK wikis refuse automated readers and were not fetched. These pages are not in the archive;
the cells are those of [source-archive.md](../source-archive.md#how-a-session-asks-for-a-page).
No group waits for them. V2 and the specs of the other groups start today: a spec takes from the
saved pages of the functions what they say, and writes a `[hypothesis]` that names the missing
page where only that page gives the meaning. When the page is saved, the spec is corrected in a
small change of its own, and with it the code that followed the hypothesis. That can cost a second
look at a store or a row of V2; it is cheaper than a group that stands still. So saving them is
the first thing that the owner is asked for.

| Page | Address | Save into | Tabs or file | Needed for | Why |
| --- | --- | --- | --- | --- | --- |
| Weather; Climate; Region; Lighting Template; ImageSpace; ImageSpace Modifier; Water Type; Light; Grass; Effect Shader; Impact Data; Addon Node; Placeable Water | `https://geckwiki.com/index.php?title=Weather` and the same form for the others | `geckwiki/` | the page | the specs of V1, V2, V4, V6, V8b, V9, V10 | The windows of the editor say what each field does; the saved pages of the functions only name the fields |
| IsRaining; IsSnowing; IsPleasant; IsCloudy; GetCurrentWeatherPercent; ForceWeather; SetWeather; GetWindSpeed; IsInInterior | the same form | `geckwiki/` | the page | `specs/weather/` | The conditions of the base game on the weather |
| ApplyImageSpaceModifier; RemoveImageSpaceModifier; PlayMagicShaderVisuals; StopMagicShaderVisuals; SetActorRefraction; SetActorAlpha | the same form | `geckwiki/` | the page | V4, V10 | How a script puts a modifier or an effect shader on, and for how long |
| Room Bounds and Portal Basics; Bethsoft Tutorial Optimization | the same form | `geckwiki/` | the page | V7 | The saved page on hiding links them |
| Normal map | `https://cs.uesp.net/wiki/Normal_map` | `cs-wiki/` | the page | #556 | Named there already |

## Sources

Nothing is quoted. A name in the text stands for one of these.

| Name in the text | Address | Read |
| --- | --- | --- |
| fopdoc, *record* | `https://tes5edit.github.io/fopdoc/FalloutNV/Records/<record>.html`; for CELL, WTHR, WATR and LIGH also `https://tes5edit.github.io/fopdoc/Fallout3/Records/<record>.html` | 2026-12-26: CELL, WRLD, REFR, LIGH, WATR, WTHR, CLMT, REGN, IMGS, IMAD, GRAS, LTEX, TREE, EFSH, IPCT, ADDN, PWAT, EXPL |
| fopdoc, the list of records | `https://tes5edit.github.io/fopdoc/FalloutNV/Records.html` and `https://tes5edit.github.io/fopdoc/Fallout3/Records.html` | 2026-12-26 |
| wiki, *page* | `https://geckwiki.com/index.php?title=<page>`, from the saved copies | saved 2026-11-21: GetInteriorLightingTraitNumeric, SetInteriorLightingTraitNumeric, GetLightingTemplateTraitNumeric, GetLightTraitNumeric, GetLightFlag, GetWeatherTraitNumeric, GetWeatherRGBColor, GetWeatherTexture, GetWeatherPrecipitationModel, GetClimateTraitNumeric, GetClimateNightSkyModel, GetMoonPhase, GetImageSpaceTrait, GetImageSpaceModTrait, GetWaterTrait, GetWaterImmersionPerc, SetCellWaterHeight, GetCellFlag, GetWorldspaceFlag, GetGrassTraitNumeric, GetEffectShaderTraitNumeric, GetPlayingEffectShaders, GetImpactDataTrait, Interior Emittance, Occlusion Culling, Editing MultiBounds, Tree |
| layout *record* | `crates/nvdata-records/layouts/fnv/<record>.json`, which names its own sources | in this repository |
| PyFFI, the list of blocks | https://pyffi.sourceforge.net/apidocs/pyffi.formats.nif.NifFormat-class.html | 2026-12-26 |
| surfaces | `specs/nif/surfaces.md`, which comes with #556 | its draft, 2026-12-26 |
| Bevy | https://docs.rs/bevy/0.20.1, its modules `pbr`, `post_process`, `light` and `core_pipeline`, and the notes in those crates | 2026-12-26 |

Also read: the specs and maps that the text links, the READMEs of the crates named here, and the
tickets #504, #525, #538, #540, #549 and #556. Not read: the code of any other engine, of a
weather or graphics mod or of an extender, no shader of a game, and no file of a game.
