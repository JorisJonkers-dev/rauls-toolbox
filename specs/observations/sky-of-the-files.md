---
id: sky-of-the-files
spec: weather/weather-climate-and-day
rung: 3
status: open
requested-by: JorisJonkers-dev
date: 2026-12-27
game: none
oracle-class: none
provisional: no
extender: none
language: none
mods: none
scenario: none
capture: none
runs: 0
reproduced-by: none
---

# Observation: where the sun, the moon and the colours of the sky are

## Question

Which of the three colours of the sky of a weather is where on the dome, and how do they mix? Where do the sun and the moon stand at each hour of a climate, how wide are they, and how do they mix with the sky? When are the stars seen? When are the colours of the sunrise and of the sunset whole?

## Hypothesis

The corners of the model of the air have the shares of the three colours: at the horizon that of the horizon, above it the low one, and at the top the one above, added up in the numbers of the screen. The sun goes in an even circle from 7 degrees below the horizon in the east over a point 7 degrees south of straight up to the west, from the beginning of its rising to the end of its setting. The moon goes the same way at night and fades out between 35 and 20 degrees above the horizon. The pictures of the sun, of its glare and of the moon are 750, 800 and 85 units wide at a distance of 800. The stars are there as far as it is night.

## Tried above

- rung 1: the pages of the records name the colours, the pictures and the times, and no place on the sky. The page about the climates of an older game of the same maker refuses to be read; a search extract of it says when the night sky comes and goes.
- rung 2: the models, the pictures and the settings of both games say how the corners are coloured and which numbers there are ([sky-of-the-files-counted](sky-of-the-files-counted.md)), and not what the numbers mean.

## Inputs

The original game, New Vegas and then Fallout 3, each with its script extender. A plugin of this project's own, made by code, with a flat empty worldspace, a climate whose sun rises from 6:00 to 8:00 and sets from 18:00 to 20:00, and weathers without clouds and fog whose image space changes nothing. The pictures of the sun, its glare and the moon are made by code: a white cross on nothing, whose arms reach the edges.

1. A weather with red above, green low and blue at the horizon, without a sun. Look to the south at noon, level, 30, 60 and 90 degrees up.
2. A weather with a black sky, a white sun and no glare, and the same with a glare of 255 and of 51. Every half hour from 5:30 to 20:30 look to the east, straight up and to the west.
3. The same with a sky of 128 on all three, at noon.
4. A white column on the ground every hour, seen from above, for the way of its shadow.
5. Every half hour of a night the sky in the same three ways, with a climate with each of the two moons alone, at the phases 0, 2 and 4.
6. A weather with another grey for each time of the day in the colour above, and white stars at each time, every ten minutes from 5:30 to 8:30 and from 17:30 to 20:30.

All pictures stay private.

## Recorded values

| Name | Type | Unit | Meaning |
| --- | --- | --- | --- |
| hour | float | h | GameHour |
| up | float | degrees | How high the place is over the horizon |
| shown | int | of 255 | The red, the green and the blue number there, one after the other |
| heading | float | degrees | Where the middle of the cross is, from the north over the east |
| width | float | degrees | How wide the arms of the cross are together |
| shadow | float | degrees | To which side the shadow of the column points |
| moon_byte | int | none | The byte of the climate |
| stars | bool | none | Whether a star is seen |

## Expected

1: at each height the shares of the corners of the model. 2: the middle is on the horizon at about 6:30 and 19:30, and 7 degrees south of straight up at 13:00; it is 50 degrees wide and the glare 53. 3: the number is 128 and that of the picture added up, 255 at the most. 4: the shadow points north at 13:00. 5: a moon 6 degrees wide with its glow, which is seen from about 21:30 to 4:30. 6: the sunrise is whole at 7:00 and the sunset at 19:00, and stars are seen before 7:00 and after 19:00.

## Proved wrong by

Another order of the three colours, a sun that is not in the south at noon, a picture that covers the sky and does not add to it, or a moon that stays where it is.

## Result

Not run yet.
