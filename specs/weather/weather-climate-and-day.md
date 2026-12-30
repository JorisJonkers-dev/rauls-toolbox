---
topic: weather-climate-and-day
system: weather
status: draft
---

# Weather, climate and region: which weather is on, how it changes, the wind, day and night, and the moon

## Scope

What the records of weathers, climates and regions say, which weather is on at a place, how one becomes the next, the wind, day and night by the climate, and the phase of the moon. The functions of the script extenders are in [jip-textures-water-weather-worldspace](../script/jip-textures-water-weather-worldspace.md), [jip-challenge-class-climate](../script/jip-challenge-class-climate.md) and [johnnyguitar-sound-and-weather](../script/johnnyguitar-sound-and-weather.md), and are not repeated here. Of how a weather looks its light, its fog, its clouds, its sky, what falls and its lightning are here. The clock is in [time-and-cell-reset](../world/time-and-cell-reset.md).

## Claims

**What a weather is**

### C1

- claim: A weather has ten rows of colours, one for each kind of colour, and in a row one colour for each time of the day. In New Vegas a row has six times: the rising of the sun, the day, its setting, the night, high noon and midnight. In Fallout 3 it has the first four of them. The colours of each of the four layers of clouds have the same times.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/WTHR.html
- method: read 2026-12-26; also read https://tes5edit.github.io/fopdoc/Fallout3/Records/WTHR.html (read 2026-12-26)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weather of New Vegas whose rows have another number of colours than four or six.

### C2

- claim: How many times a weather has follows from the length of its colours, and a plugin for New Vegas can hold weathers with four. In such a weather the day stands for high noon and the night for midnight, also for the modifiers of the image space. So it is where a weather with six times has black light around at one of these two (C37).
- tag: hypothesis
- source: none
- method: the request light-of-a-weather, its fourth step. With the rule a night in the Mojave is as light at midnight as an hour after dusk, and without it the picture is black.
- tried: rung 1: the pages of the record for the two games give six and four, and neither says what the other game does with its neighbour.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A weather with four times whose colour at noon, read with GetWeatherRGBColor, is another one than that of the day.

### C3

- claim: A weather has one class: none (0), pleasant (1), cloudy (2), rainy (4) or snow (8).
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/WTHR.html
- method: read 2026-12-26
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A weather whose class is another number.

### C4

- claim: A weather also has a speed of the wind, how fast it comes, the glare of the sun and the harm by it, when what falls fades in and out, when lightning fades in and out, and how often it comes, each as one byte, and the colour of the lightning. It has four layers of clouds, each with a picture and a speed, the near and the far distance and the power of the fog for the day and for the night, a model of what falls, a modifier of the image space for each time of the day, and sounds of four kinds: plain, for what falls, for wind and for thunder.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/WTHR.html
- method: read 2026-12-26; also read https://geckwiki.com/index.php?title=GetWeatherTraitNumeric (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWeatherPrecipitationModel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of these values that no field of the record holds.

### C5

- claim: GetWeatherTraitNumeric gives a number that the record holds as one byte as its share of 255, so from 0 to 1, and the speed of a layer of clouds as its byte divided by 2550. The class and the colour of lightning are whole numbers, and the fog is as the record has it.
- tag: hypothesis
- source: none
- method: the request wind-direction-rule reads the speed of the wind beside the direction
- tried: rung 1: the page of SetWeatherTraitNumeric sets the speed of the wind to 0.75, which is no byte, and says of no other trait in which unit it is; the page of the record divides the speed of clouds by 2550.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A trait of one byte that gives more than 1, or another share than the byte in the plugin.

**What a climate is**

### C6

- claim: A climate has a list of weathers, each with a chance and perhaps a global; a picture of the sun and one of its glare; a model of the night sky; four times, at which the sun begins and ends to rise and to set; a volatility; which moons there are, and how many days a phase of them lasts.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/CLMT.html
- method: read 2026-12-26; also read https://geckwiki.com/index.php?title=GetClimateTraitNumeric (saved 2026-11-21), https://geckwiki.com/index.php?title=GetClimateNightSkyModel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A climate without one of the four times.

### C7

- claim: A script reads and sets the four times in minutes, counted from midnight: 1050 is half past five in the afternoon.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetClimateTraitNumeric
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A climate whose sunset was set to 1050 and in which the sun begins to set at another hour.

### C8

- claim: The record keeps each of the four times as one byte in steps of ten minutes.
- tag: hypothesis
- source: none
- method: the request climate-timing-unit
- tried: rung 1: the page of the record says one byte and gives no unit; the example of the function, 1050 minutes, fits steps of ten.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A byte above 144 in one of the four times of a climate that a game shows, or a trait that is not ten times the byte.

### C9

- claim: In the byte for the moons the two highest bits say which moons there are, Masser with the lower one of the two and Secunda with the higher one, and the other six say how many days a phase lasts.
- tag: hypothesis
- source: none
- method: the request moon-phase-rule
- tried: rung 1: the page of the record gives one byte the name of both values, and the page of the function gives both as numbers of their own; neither says how the byte holds them.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A climate whose traits 5 and 6 are other numbers than these bits.

**Where a weather comes from**

### C10

- claim: A region can have an entry for weathers. It has a priority from 0 to 255, a mark for overriding and a list like that of a climate: a weather, a chance and perhaps a global.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/REGN.html
- method: read 2026-12-26; also read https://geckwiki.com/index.php?title=GetRegionWeatherOverride (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRegionWeatherPriority (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A region with weathers and without a priority.

### C11

- claim: A cell lists the regions that it is in and can name a climate of its own. A worldspace can name a climate, and a mark says that it takes the climate of its parent.
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/CELL.html
- method: read 2026-12-26; also read https://tes5edit.github.io/fopdoc/FalloutNV/Records/WRLD.html (read 2026-12-26), https://geckwiki.com/index.php?title=GetCellClimate (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A cell in a region that its record does not list.

### C12

- claim: The weather of a place comes from the first of these that gives one: the regions of the cell, the climate of the cell, the climate of the worldspace. Of several regions the one with the highest priority counts, of two with the same priority the one with the mark for overriding, and then the one with the lower id. What the mark does besides is not known.
- tag: hypothesis
- source: none
- method: the request weather-choice
- tried: rung 1: the pages of the functions name the priority and the mark and do not say what they do; the pages of Climate and Region are not in the archive.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A place in two regions where the weathers of the one with the lower priority come too, or a region whose mark is off and in which the weathers of the climate come.

### C13

- claim: A room that is marked to behave like the outside has the weather of its own climate. In any other room the weather of the last place outside goes on, and with it the climate that says when it is night. Nobody in the room sees or hears it, and a script that asks there is told of it.
- tag: hypothesis
- source: none
- method: not requested yet: the plan for places names the request room-like-outside for the light of such a room, and GetCurrentWeather in a room can be read with it
- tried: rung 1: the page of the record names the mark and says nothing more.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: GetCurrentWeather in a room gives no weather.

**Which weather is on**

### C14

- claim: The plugins of the game commonly use a global to tell the weathers of the day from those of the night, and a script of the game sets that global at fixed hours. So the global decides which of the two is on, whatever the times of the climate are.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsNight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A climate of the game whose weathers of the night come while the global says day.

### C15

- claim: The chances of a list are weights: a weather comes as often as its chance is a part of the sum. One whose global holds 0 does not count, and any other number of a global changes nothing.
- tag: hypothesis
- source: none
- method: the request weather-choice
- tried: rung 1: the pages of the functions give a chance from 0 to 100 and a global that can be left out, and not how the two work together.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Two weathers with the chances 10 and 30 that come equally often, or a weather whose global holds 50 and that comes half as often as with 100.

### C16

- claim: A new weather is drawn after a fixed number of whole hours, and the volatility of the climate says how many: 24 hours for 0, one for 255, and evenly between them. A region takes the volatility of the climate of its place.
- tag: hypothesis
- source: none
- method: the request weather-choice; the two ends are a choice of this project
- tried: rung 1: the page of the function names the volatility and says nothing of what it does; the page of Climate is not in the archive.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A climate with the volatility 0 whose weather changes twice in a day.

### C17

- claim: When the list or a global changes, the change to another weather begins at once and not at the next draw, or after the change that goes on (C21). So a weather of the day goes when the global of the night is set.
- tag: hypothesis
- source: none
- method: the request weather-choice
- tried: rung 1: the page of IsNight says that the global decides, and not when.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A weather of the day that stays for an hour after its global was set to 0.

**How one weather becomes another**

### C18

- claim: One weather goes over into the next in a time that the weather itself states, at most 30 real seconds. A script can set another time in real seconds for all weathers, and 0 takes that back.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetWeatherTransitionTimeOverride
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change without mods that takes a minute.

### C19

- claim: The byte of the weather that comes says how fast the change is: it takes 30 seconds divided by that number, and 30 for 0.
- tag: hypothesis
- source: none
- method: the request weather-choice
- tried: rung 1: the page calls the byte a delta and gives only the longest time.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A weather with the number 255 that needs half a minute to come.

### C20

- claim: An extender tells a script when a change begins and when it is complete, with the new weather and the one before. A forced weather can do both at once.
- tag: documented
- source: https://geckwiki.com/index.php?title=ITR:OnWeatherChange
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A change of the game that begins and never completes.

### C21

- claim: A change that has begun is completed before the next one begins.
- tag: hypothesis
- source: none
- method: not requested yet: draw a new weather in the middle of a change of 90 seconds and read the current and the outgoing weather
- tried: rung 1: the pages of GetCurrentWeather and GetOutgoingWeather say only which weather each gives.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: GetCurrentWeather gives a third weather while the share of a change is a half.

**What a script does**

### C22

- claim: SetWeather takes a weather. A refresh of the climate right after it shows the weather of the climate again.
- tag: documented
- source: https://geckwiki.com/index.php?title=RefreshCurrentClimate
- method: read; page saved 2026-11-21; the page uses SetWeather in an example, and the page of SetWeather itself is not in the archive
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A call of SetWeather that names a weather and changes nothing.

### C23

- claim: A weather that SetWeather sets comes with a change like any other, and stays until a script lets it go.
- tag: hypothesis
- source: none
- method: not measured yet; the pages of SetWeather and ForceWeather are asked for
- tried: rung 1: no saved page describes the function.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: After a day the climate has drawn another weather, although no script let the one that was set go.

### C24

- claim: ForceClimate keeps a climate and blocks every other one until it is called without a climate or SetCurrentClimate is called. SetCurrentClimate sets the climate that is on. RefreshCurrentClimate shows at once what the functions for a climate have changed.
- tag: documented
- source: https://geckwiki.com/index.php?title=ForceClimate
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCurrentClimate (saved 2026-11-21), https://geckwiki.com/index.php?title=RefreshCurrentClimate (saved 2026-11-21); the fault that takes a set climate back after seven seconds is claim C9 of [jip-challenge-class-climate](../script/jip-challenge-class-climate.md)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A forced climate that goes when the player walks into another worldspace.

### C25

- claim: A climate that a script forces also wins over the regions of a place.
- tag: hypothesis
- source: none
- method: not requested yet: force a climate of one weather in a region with another one and read GetCurrentWeather
- tried: rung 1: the page of ForceClimate speaks of other climates only.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: In a region with weathers of its own GetCurrentWeather gives one of them while a climate is forced.

### C26

- claim: With more than one player, each has the weather of the climate or the region that they are in, and what a script sets or forces counts for the whole worldspace in which the script asks. So whoever goes into another worldspace leaves it behind, although C24 says otherwise of a forced climate and one player. The original has one player and one weather, so nothing of it can show this.
- tag: hypothesis
- source: none
- method: a rule of this project for several players
- tried: rung 1: no page speaks of more than one player.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: none: it is a choice and not a statement about the original; a script of the original that expects the weather to be the same in two worldspaces would speak against it.

### C27

- claim: TriggerLightningFX makes one flash of lightning with its sound. It does so only while the player is outside and it rains.
- tag: documented
- source: https://geckwiki.com/index.php?title=TriggerLightningFX
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A flash after the call in a weather of the class pleasant.

**Wind**

### C28

- claim: The direction of the wind is where it blows to, in degrees: 0 is north, 90 east, -90 west, and 180 or -180 south. A script reads and sets it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWindDirection
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWindDirection (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A wind of 90 degrees that moves smoke to the west.

### C29

- claim: A new direction is drawn together with a weather, each whole degree as often as another, and stays until the next draw. One that a script sets stays until a script lets it go, like a weather.
- tag: hypothesis
- source: none
- method: the request wind-direction-rule
- tried: rung 1: the pages of the two functions say what the number means and not where it comes from.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A direction that turns while one weather is on, or one that is the same for every weather.

**Day and night**

### C30

- claim: Whether it is night follows from the four times of the climate that is on, or of a climate that the script names, and not from the global of the night.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsNight
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: In a climate with a late sunrise IsNight follows the global.

### C31

- claim: It is night from the end of the setting of the sun to the beginning of its rising. While the sun rises or sets it is not night.
- tag: hypothesis
- source: none
- method: the request moon-phase-rule reads IsNight beside the phase
- tried: rung 1: the page says that all four times play a part and not which of them ends the night.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: IsNight gives 1 in the middle between the two times of the sunrise.

**The moon**

### C32

- claim: The moon has eight phases with these numbers: 0 full, 1 waning and more than half, 2 the last half, 3 the last crescent, 4 new, 5 the first crescent, 6 the first half, 7 waxing and more than half.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMoonPhase
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetMoonTexture (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: GetMoonPhase gives 8.

### C33

- claim: The phase is the number of whole days since the start of the game divided by the days that a phase lasts, without the fraction, counted around in eight. So a game starts with a full moon, and a phase begins at midnight. A climate whose phase lasts 0 days always has the full moon.
- tag: hypothesis
- source: none
- method: the request moon-phase-rule
- tried: rung 1: the page of GetMoonPhase gives the numbers and not when they change.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A game of the original that starts with another phase than 0, or a phase that changes at noon.

**What a condition asks**

### C34

- claim: A condition can ask IsRaining (62), IsSnowing (75), GetWindSpeed (147), GetCurrentWeatherPercent (148), GetIsCurrentWeather (149, with a weather), IsPleasant (266) and IsCloudy (267).
- tag: documented
- source: https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html
- method: read 2026-12-26; the page gives the names, the numbers and the kinds of the parameters
- tried: rung 1
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A condition of the game with one of these numbers whose parameter is of another kind.

### C35

- claim: The four that ask for a class give 1 when the weather that is on has it, and 0 when not; GetIsCurrentWeather gives 1 for the weather that is on. During a change that is the weather that comes. In a room without a weather all give 0.
- tag: hypothesis
- source: none
- method: from the names alone; the pages of the functions are asked for
- tried: rung 1: the page of the condition gives no result of a function, and the pages of the functions are not in the archive.
- date: 2026-12-26
- by: JorisJonkers-dev
- confidence: low
- falsified-by: IsRaining gives 1 in a weather of the class cloudy.

**What its light does to a surface**

### C36

- claim: Outside a surface shows its own colour multiplied by the sum of two: the light around, and the sunlight as far as the sun falls on it straight. All of it is counted in the numbers that the files and the screen have, with 1 for the byte 255, and the sum may be more than 1. So the colours of a surface in full sun are drawn darker than it is seen. At night the sunlight of the weather is that of the moon.
- tag: hypothesis
- source: none
- method: the request light-of-a-weather. The files of both games fit it: at 10:00 the two colours of the main weather add up to 1.05 on level ground in New Vegas and to 1.38 in Fallout 3, and the textures of dry ground there have means of 71 to 105 of 255.
- tried: rung 1: the page of the record names the two colours and gives no meaning.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A white card in a made-up weather that shows another number than the sum, or a sum above 1 that is cut off before the colour of the surface is multiplied by it.

### C37

- claim: Every weather of Fallout 3 has four times of the day. Of the 98 weathers of New Vegas and its add-ons 90 have six and 8 have four. Of those 90, 67 have black light around at midnight and 29 at noon, and where midnight has light it is mostly that of the night. In both games as one all 109 have six, 42 of them with black light around at midnight and 6 at noon.
- tag: observed
- source: observation:weather-times-of-day
- method: counted in the plugins of both games, read as data; the numbers are in the observation
- tried: rung 1: the pages of the record for the two games give six and four, and say nothing of a time that nobody filled in.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Another count of the same plugins.

### C38

- claim: Outside, every surface fades into the colour that the weather has for the fog at this time of the day, by its distance from the camera, with the near and the far distance and the power for the day from the morning to the evening and with those for the night at night. A weather whose far distance is 0 has no fog.
- tag: hypothesis
- source: none
- method: the request fog-curve. The page names the colour and the two sets of three numbers and says nothing of when each of them counts.
- tried: rung 1: the page of the record, https://tes5edit.github.io/fopdoc/FalloutNV/Records/WTHR.html.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A white card in a made-up weather with a red fog by day and thin air at night that keeps its fog after sunset, or that has the fog of the night in the evening.

### C39

- claim: In both games played as one, 6 of the 109 weathers have no fog by day and 5 none at night: both distances are 0. In half of them the fog of the day ends within 50,000 units, and in a fourth within 16,000. The power is from 0.2 to 1, and most have 0.4 to 0.6.
- tag: observed
- source: observation:weather-times-of-day
- method: counted in the plugins of both games, read as data
- tried: rung 1: the page of the record gives no usual values.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Another count of the same plugins.

### C40

- claim: The fog outside is mixed with what is behind it in the numbers that the files and the screen have, with 1 for the byte 255, as in a room (claim C34 of [rooms-and-lamps](../light/rooms-and-lamps.md)). So half of the way into the fog shows the number in the middle between the two.
- tag: hypothesis
- source: none
- method: the request fog-curve
- tried: rung 1: the page of the record names the colour, the two distances and the power, and gives no curve.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A black card in half of a grey fog of 128 that shows another number than 64.

### C41

- claim: The four layers of clouds of a weather are on four parts of one model of the game, in the order of the four pictures in the record: a dome, two rings of cards at the horizon, and a flatter dome. How thick a layer is at a place is the alpha of the corners times that of the picture.
- tag: hypothesis
- source: none
- method: the request clouds-of-a-weather. The model has four parts, and only the pictures of the second and the third field have the two rows that the cards of the rings take (C42).
- tried: rung 1: the page of the record names no model; rung 2: the models and the pictures, read as data.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A made-up weather with one picture whose clouds are seen on another shape than the one with its number.

### C42

- claim: In both games the model of the clouds has four parts, and they are the same. Two are domes and two are rings of cards. Of 109 weathers, those whose second or third layer is not all but clear have a picture of two rows there, but for one, and none has such a picture in the first or the last layer. The corners of all four have an alpha that goes to 0 at an edge, and their block does not have the flag by which it counts elsewhere.
- tag: observed
- source: observation:shapes-of-the-sky
- method: counted in the archives and the plugins of both games, read as data
- tried: rung 1: the page of the record says nothing of a shape.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Another count of the same files.

### C43

- claim: A picture of clouds moves along its width, always to the same side, by the byte of its speed divided by 2550 as a part of its width in each second of real time.
- tag: hypothesis
- source: none
- method: the request clouds-of-a-weather. The page divides the byte by 2550 and gives neither a unit nor a side.
- tried: rung 1: the page of the record, https://tes5edit.github.io/fopdoc/FalloutNV/Records/WTHR.html.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A layer with the byte 255 that does not move a tenth of its width in a second, or that turns with the wind.

### C44

- claim: A layer of clouds shows the number of its picture multiplied by the number of its colour for the time of the day, and is in front of the sun, the moons and the stars. Where it is thin, the number on the screen is between its own and that of the sky, by how thick it is. While one weather goes over into another, a layer goes from the one picture to the other and is never thinner on the way than both.
- tag: hypothesis
- source: none
- method: the request clouds-of-a-weather
- tried: rung 1: the page of the record names a colour for each layer and time.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A white picture with a grey colour that shows white, a star before a thick cloud, a half thick part whose number is not halfway, or a blue sky for a moment between two grey ones.

### C45

- claim: The sky behind the clouds is one model of the game, a dome around the camera. Its corners are coloured, and the colour of a place is the sum of the three colours that the weather has for the sky, each multiplied with a part of that corner: red counts for the colour at the horizon, green for the low one and blue for the one above. They are added in the numbers that the files and the screen have. At the horizon the sky goes over into the fog.
- tag: hypothesis
- source: none
- method: the request sky-of-the-files. The three parts follow each other from the horizon to the top in the order of the names of the three colours (C46).
- tried: rung 1: the page of the record names the colours and no place on the sky; rung 2: the model, read as data.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A made-up weather with red, green and blue as its three colours whose sky does not have them in this order, or in other shares than the corners.

### C46

- claim: In both games every climate but three has the same moon, the one of the higher bit, and a phase of 3 days. For the moon called Masser the archives have eight pictures, one for each phase, and for the other one none with a phase. The moon itself has three tenths of the width of such a picture, and a glow around it the rest. The model of the air has red corners at the horizon, green above them and blue ones towards the top; in Fallout 3 the three parts are 1 together, and in New Vegas they go down to 0.6 at the top.
- tag: observed
- source: observation:sky-of-the-files-counted
- method: counted in the plugins and the archives of both games, read as data
- tried: rung 1: the page of the record names a byte for the moons and no picture.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Another count of the same files.

### C47

- claim: The sun goes in an even circle from the east to the west, from the beginning of its rising to the end of its setting. It begins and ends 7 degrees below the horizon and is 7 degrees to the south of straight up in the middle. Its picture is 750 units wide at a distance of 800, and that of its glare 800. Both are added to the numbers of the sky, multiplied with the colour that the weather has for the sun, and the glare also with its share of 255 in the weather.
- tag: hypothesis
- source: none
- method: the request sky-of-the-files. The numbers are settings of both games that hold 800, -100 and -100 for three axes of the sun, and 750 and 800 for two sizes. What they mean is taken from their names.
- tried: rung 1: no page that can be read says where the sun stands.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A shadow at noon that does not point north, or a sun that stands still on the horizon while it rises, or has another width.

### C48

- claim: At night one moon goes the same way as the sun by day, from the end of the setting to the beginning of the rising. It has the picture of its phase (C32), 85 units wide at a distance of 800. It is not there below 20 degrees above the horizon and whole from 35 degrees on, and its dark part hides the stars. The light that comes from one side at night comes from it.
- tag: hypothesis
- source: none
- method: the request sky-of-the-files. The settings of both games hold 85 for the size of the moon Masser and 35 and 20 degrees for where its fading begins and ends. Which moon the bit of a climate means is claim C9.
- tried: rung 1: search extracts of pages about mods say that the moon of Fallout 3 gets larger with that size and other pictures of that moon change it.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A moon that is seen just above the horizon, or by day, or whose picture does not change with the phase.

### C49

- claim: The colours of a weather follow the four times of the climate. In the middle of the rising are those of the sunrise and at its end those of the day, in the middle of the day those of noon, in the middle of the setting those of the sunset and at its end those of the night, and in the middle of the night those of midnight. The stars are there as far as it is night, and by day there are none whatever colour the weather has for them.
- tag: hypothesis
- source: none
- method: the request sky-of-the-files. 72 of 109 weathers have white stars by day.
- tried: rung 1: a search extract of https://cs.uesp.net/wiki/Climates, a page about an older game of the same maker, says that the model of the night sky comes while the sun sets and goes while it rises. The page itself refuses to be read.
- date: 2026-12-27
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Stars at noon, or a sunrise whose colours are strongest at its beginning or its end.

**What falls, and lightning**

### C50

- claim: Of the 109 weathers of both games in one none names a model of what falls. Two have the class rainy and one the class snow. 17 of the class cloudy have numbers for what falls and 20 for lightning.
- tag: observed
- source: observation:what-falls-counted
- method: counted in the plugins of both games, read as data
- tried: rung 1: the page of the record names the field of the model, and not which weathers have one.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Another count of the same files.

### C51

- claim: It rains in a weather of the class rainy and snows in one of the class snow, and in no other one. The two bytes of what falls are parts of 255 of the change from one weather to the next. When the weather comes, nothing falls up to the first of them, and then evenly more up to the end of the change. When it goes, evenly less falls up to the second. A second byte of 0 is no number, and then it goes up to the end of the change.
- tag: hypothesis
- source: none
- method: the request what-falls
- tried: rung 1: the pages of the record and of GetWeatherTraitNumeric call the two numbers where what falls begins to fade in and ends to fade out, and give no unit.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Rain in a weather of the class cloudy, or a shower that is whole before the change is over.

### C52

- claim: Lightning comes by itself in a weather of the class rainy only. The byte for how often it comes is a part of 255 of the most there can be, and its two other bytes count like those of what falls in C51. A flash lights the land and the clouds in the colour of the record.
- tag: hypothesis
- source: none
- method: the request what-falls. That a script can make lightning only while it rains is claim C27.
- tried: rung 1: the pages name the four values and say neither how many flashes a number means nor what a flash lights.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A flash in a weather of the class cloudy, or a flash that leaves the land as dark as it was.

### C53

- claim: The less is seen of the sun, the weaker is its glare. Its share (C47) is multiplied with 0.25 and three quarters of the part of the sun that nothing hides. A sun that is hidden as a whole, behind a hill or below the horizon, has no glare.
- tag: hypothesis
- source: none
- method: the request sun-glare-and-stars. Both games have the setting `fSunMinimumGlareScale` with the value 0.25, and what it scales is taken from its name.
- tried: rung 1: no page that can be read says what the setting does.
- date: 2026-12-28
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A glare around a wall that hides the whole sun, or one that gets smaller and not weaker.

## Open questions

- Which weather comes when, and how fast: C12, C15, C16, C17 and C19. Request: [weather-choice](../observations/weather-choice.md).
- What the game shows at noon and at midnight when a weather has no colours for them (C2). Request: [light-of-a-weather](../observations/light-of-a-weather.md).
- Where the sun and the moon stand, how large they are and how the three colours of the sky lie on it (C45 and C47 to C49). Request: [sky-of-the-files](../observations/sky-of-the-files.md).
- What becomes of the glare of a sun that is hidden (C53), and whether the stars turn in the course of a night. Request: [sun-glare-and-stars](../observations/sun-glare-and-stars.md).
- The unit of the times of a climate (C8). Request: [climate-timing-unit](../observations/climate-timing-unit.md).
- Where the direction of the wind comes from, and the unit of its speed (C5 and C29). Request: [wind-direction-rule](../observations/wind-direction-rule.md).
- When the phase of the moon changes, how the record holds it, and when it is night (C9, C31 and C33). Request: [moon-phase-rule](../observations/moon-phase-rule.md).
- What GetWindSpeed and GetCurrentWeatherPercent give, and in which unit. Their pages are not in the archive, so nothing answers them yet.
- What ForceWeather does, and which function of the game lets go of a weather that a script has set. No page that was read says it, so ForceWeather has no row in the table of the script functions.
- How the light around and the sunlight are added, and what the image space of a worldspace changes of them (C36). Request: [light-of-a-weather](../observations/light-of-a-weather.md).
- How thick the fog is at a distance, when that of the night counts, and in which numbers it is mixed (C38 and C40). Request: [fog-curve](../observations/fog-curve.md).
- On which shape a layer of clouds is, how fast and to which side it moves, and how it is coloured (C41, C43 and C44). Request: [clouds-of-a-weather](../observations/clouds-of-a-weather.md).
- When it rains and snows, how the two bytes count, how many flashes the number of lightning means, how long one lasts and what it lights (C51 and C52). Request: [what-falls](../observations/what-falls.md).
- What the harm by the sun of a weather does. No page that was read says it.
