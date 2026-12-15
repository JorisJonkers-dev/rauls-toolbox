---
topic: jip-challenge-class-climate
system: script
status: draft
---

# JIP LN NVSE script functions: challenges, classes and climates

## Scope

The functions of the JIP LN plugin filed under the challenge, class and climate families, in the order of the register. 39 names.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetChallengeFlags | https://geckwiki.com/index.php?title=GetChallengeFlags | 2026-11-21 |
| GECK Wiki, SetChallengeFlags | https://geckwiki.com/index.php?title=SetChallengeFlags | 2026-11-21 |
| GECK Wiki, GetChallengeThreshold | https://geckwiki.com/index.php?title=GetChallengeThreshold | 2026-11-21 |
| GECK Wiki, SetChallengeThreshold | https://geckwiki.com/index.php?title=SetChallengeThreshold | 2026-11-21 |
| GECK Wiki, GetChallengeInterval | https://geckwiki.com/index.php?title=GetChallengeInterval | 2026-11-21 |
| GECK Wiki, SetChallengeInterval | https://geckwiki.com/index.php?title=SetChallengeInterval | 2026-11-21 |
| GECK Wiki, GetChallengeType | https://geckwiki.com/index.php?title=GetChallengeType | 2026-11-21 |
| GECK Wiki, GetChallengeValue1 | https://geckwiki.com/index.php?title=GetChallengeValue1 | 2026-11-21 |
| GECK Wiki, GetChallengeValue2 | https://geckwiki.com/index.php?title=GetChallengeValue2 | 2026-11-21 |
| GECK Wiki, GetChallengeValue3 | https://geckwiki.com/index.php?title=GetChallengeValue3 | 2026-11-21 |
| GECK Wiki, GetChallengeForm1 | https://geckwiki.com/index.php?title=GetChallengeForm1 | 2026-11-21 |
| GECK Wiki, GetChallengeForm2 | https://geckwiki.com/index.php?title=GetChallengeForm2 | 2026-11-21 |
| GECK Wiki, SetChallengeValue1 | https://geckwiki.com/index.php?title=SetChallengeValue1 | 2026-11-21 |
| GECK Wiki, SetChallengeValue2 | https://geckwiki.com/index.php?title=SetChallengeValue2 | 2026-11-21 |
| GECK Wiki, SetChallengeValue3 | https://geckwiki.com/index.php?title=SetChallengeValue3 | 2026-11-21 |
| GECK Wiki, SetChallengeForm1 | https://geckwiki.com/index.php?title=SetChallengeForm1 | 2026-11-21 |
| GECK Wiki, SetChallengeForm2 | https://geckwiki.com/index.php?title=SetChallengeForm2 | 2026-11-21 |
| GECK Wiki, GetClassFlag | https://geckwiki.com/index.php?title=GetClassFlag | 2026-11-21 |
| GECK Wiki, SetClassFlag | https://geckwiki.com/index.php?title=SetClassFlag | 2026-11-21 |
| GECK Wiki, GetClassTraitNumeric | https://geckwiki.com/index.php?title=GetClassTraitNumeric | 2026-11-21 |
| GECK Wiki, SetClassTraitNumeric | https://geckwiki.com/index.php?title=SetClassTraitNumeric | 2026-11-21 |
| GECK Wiki, GetClimateNumWeatherTypes | https://geckwiki.com/index.php?title=GetClimateNumWeatherTypes | 2026-11-21 |
| GECK Wiki, GetClimateNthWeatherType | https://geckwiki.com/index.php?title=GetClimateNthWeatherType | 2026-11-21 |
| GECK Wiki, GetClimateNthWeatherChance | https://geckwiki.com/index.php?title=GetClimateNthWeatherChance | 2026-11-21 |
| GECK Wiki, GetClimateNthWeatherGlobal | https://geckwiki.com/index.php?title=GetClimateNthWeatherGlobal | 2026-11-21 |
| GECK Wiki, ClimateAddWeatherType | https://geckwiki.com/index.php?title=ClimateAddWeatherType | 2026-11-21 |
| GECK Wiki, ClimateRemoveWeatherType | https://geckwiki.com/index.php?title=ClimateRemoveWeatherType | 2026-11-21 |
| GECK Wiki, GetClimateNightSkyModel | https://geckwiki.com/index.php?title=GetClimateNightSkyModel | 2026-11-21 |
| GECK Wiki, SetClimateNightSkyModel | https://geckwiki.com/index.php?title=SetClimateNightSkyModel | 2026-11-21 |
| GECK Wiki, GetClimateSunGlareTexture | https://geckwiki.com/index.php?title=GetClimateSunGlareTexture | 2026-11-21 |
| GECK Wiki, SetClimateSunGlareTexture | https://geckwiki.com/index.php?title=SetClimateSunGlareTexture | 2026-11-21 |
| GECK Wiki, GetClimateSunTexture | https://geckwiki.com/index.php?title=GetClimateSunTexture | 2026-11-21 |
| GECK Wiki, SetClimateSunTexture | https://geckwiki.com/index.php?title=SetClimateSunTexture | 2026-11-21 |
| GECK Wiki, GetClimateTraitNumeric | https://geckwiki.com/index.php?title=GetClimateTraitNumeric | 2026-11-21 |
| GECK Wiki, SetClimateTraitNumeric | https://geckwiki.com/index.php?title=SetClimateTraitNumeric | 2026-11-21 |
| GECK Wiki, GetCurrentClimate | https://geckwiki.com/index.php?title=GetCurrentClimate | 2026-11-21 |
| GECK Wiki, SetCurrentClimate | https://geckwiki.com/index.php?title=SetCurrentClimate | 2026-11-21 |
| GECK Wiki, ForceClimate | https://geckwiki.com/index.php?title=ForceClimate | 2026-11-21 |
| GECK Wiki, RefreshCurrentClimate | https://geckwiki.com/index.php?title=RefreshCurrentClimate | 2026-11-21 |

## Claims

**Challenges**

### C1

- claim: `GetChallengeFlags` takes challenge and returns its flags as an integer mask; `SetChallengeFlags` takes challenge and flags. The bits are 1 start disabled, 2 recurring and 4 show zero progress. Both came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetChallengeFlags
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetChallengeFlags (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A recurring challenge returns a mask without bit 2.

### C2

- claim: `GetChallengeThreshold` and `SetChallengeThreshold` read and set how much progress completes the challenge. `GetChallengeInterval` and `SetChallengeInterval` read and set after how many steps of progress a notification appears. `GetChallengeType` returns the type number of the challenge. The getters take challenge, a base form, and return integers; the setters take challenge and the new value. Lowering the threshold below the player's current progress does not complete the challenge by itself; it completes only when the challenge next advances. All came from the older Lutana plugin.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetChallengeThreshold
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetChallengeThreshold (saved 2026-11-21), https://geckwiki.com/index.php?title=GetChallengeInterval (saved 2026-11-21), https://geckwiki.com/index.php?title=SetChallengeInterval (saved 2026-11-21), https://geckwiki.com/index.php?title=GetChallengeType (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetChallengeThreshold` to a value below the current progress, the challenge completes at once without further progress.

### C3

- claim: `GetChallengeValue1`, `GetChallengeValue2` and `GetChallengeValue3` return, as integers, the three value fields of a challenge, and `GetChallengeForm1` and `GetChallengeForm2` its two form fields; the setters `SetChallengeValue1`, `SetChallengeValue2`, `SetChallengeValue3`, `SetChallengeForm1` and `SetChallengeForm2` take challenge and the new value. What a field means depends on the type: the page's table gives, per type, value 1, value 2, value 3, form 1 and form 2. Type 0 kill in a form list: body part (0 to 6), actor value code (0 to 76), weapon type (0 to 14), actor list, weapon list. Type 1 kill a given form: the same, with an actor base form. Type 2 kill in a category: body part, creature type (0 to 8), weapon type, none, weapon list. Type 3 hit an enemy: body part, kind of hit (0 to 3), weapon type, actor base form, weapon list. Type 4 location discovered: no values, a map marker reference, a list of locations. Type 5 use an ingestible: only an ingestible base form. Type 6 acquire an item: only an armour base form. Type 7 use a skill, unused in the game: skill check result (0 to 2), difficulty, and a third value the page leaves unclear. Type 8 do damage: body part, actor value code, weapon type, creature base form, weapon list. Type 9 use an ingestible from a list: an ingestible list. Type 10 acquire an item from a list: an item list. Type 11 miscellaneous statistic: the statistic number (0 to 42) as value 1 and a weapon type as value 3. Type 12 craft using an item: a casino chip. Type 13 scripted: nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetChallengeValue1
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetChallengeValue2 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetChallengeValue3 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetChallengeForm1 (saved 2026-11-21), https://geckwiki.com/index.php?title=GetChallengeForm2 (saved 2026-11-21), https://geckwiki.com/index.php?title=SetChallengeValue1 (saved 2026-11-21), https://geckwiki.com/index.php?title=SetChallengeValue2 (saved 2026-11-21), https://geckwiki.com/index.php?title=SetChallengeValue3 (saved 2026-11-21), https://geckwiki.com/index.php?title=SetChallengeForm1 (saved 2026-11-21), https://geckwiki.com/index.php?title=SetChallengeForm2 (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a type 3 challenge the value 2 returned is not a kind of hit between 0 and 3.

**Classes**

### C4

- claim: `GetClassFlag` takes class and flagID (0 to 19) and returns 1 or 0; `SetClassFlag` takes the same and newValue (0 or 1) and returns the flag. The ids the page lists are 0 playable, 1 guard, 2 buys and sells weapons, 3 armour, 4 alcohol, 5 books, 6 food, 7 chems, 8 stimpaks, 12 miscellaneous, 18 recharge and 19 repair. The ids 9 to 11 and 13 to 17 are not listed.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetClassFlag
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetClassFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Flag 1 of a class that is a guard class in the editor returns 0.

### C5

- claim: `GetClassTraitNumeric` takes class and traitID (0 to 10) and returns an integer; `SetClassTraitNumeric` takes the same and newValue. Traits 0 to 3 are the four tag skills and traits 4 to 10 the base values of the seven primary attributes: strength, perception, endurance, charisma, intelligence, agility, luck. The tag skill values are actor value codes.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetClassTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetClassTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 4 of a class returns a skill code instead of a strength value.

**Climate weather list**

### C6

- claim: `GetClimateNumWeatherTypes` takes climate and returns how many weather types it has. `GetClimateNthWeatherType`, `GetClimateNthWeatherChance` and `GetClimateNthWeatherGlobal` take climate and weatherIndex and return the weather, its chance as an integer and its global variable, if any. `ClimateAddWeatherType` takes climate, weather, chance (0 to 100) and globalVar (optional) and adds the weather, or when it is already listed updates its chance and global; it returns 1 on success. `ClimateRemoveWeatherType` takes climate and weather and removes it, returning 1 on success.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetClimateNumWeatherTypes
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetClimateNthWeatherType (saved 2026-11-21), https://geckwiki.com/index.php?title=GetClimateNthWeatherChance (saved 2026-11-21), https://geckwiki.com/index.php?title=GetClimateNthWeatherGlobal (saved 2026-11-21), https://geckwiki.com/index.php?title=ClimateAddWeatherType (saved 2026-11-21), https://geckwiki.com/index.php?title=ClimateRemoveWeatherType (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `ClimateAddWeatherType` returns 1, `GetClimateNumWeatherTypes` is the same as before for a weather that was not listed.

**Climate appearance**

### C7

- claim: `GetClimateNightSkyModel`, `GetClimateSunGlareTexture` and `GetClimateSunTexture` take climate and return a path as a string: the night sky model, the sun glare texture and the sun texture. Each has a setter, `SetClimateNightSkyModel`, `SetClimateSunGlareTexture`, `SetClimateSunTexture`, taking climate and the new path.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetClimateNightSkyModel
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetClimateNightSkyModel (saved 2026-11-21), https://geckwiki.com/index.php?title=GetClimateSunGlareTexture (saved 2026-11-21), https://geckwiki.com/index.php?title=SetClimateSunGlareTexture (saved 2026-11-21), https://geckwiki.com/index.php?title=GetClimateSunTexture (saved 2026-11-21), https://geckwiki.com/index.php?title=SetClimateSunTexture (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A path set with `SetClimateSunTexture` is not what `GetClimateSunTexture` returns.

### C8

- claim: `GetClimateTraitNumeric` takes climate and traitID (0 to 6) and returns an integer; `SetClimateTraitNumeric` takes the same and newValue and returns the value. The traits are 0 sunrise begin, 1 sunrise end, 2 sunset begin and 3 sunset end, all in minutes, 4 volatility, 5 moons (0 none, 1 Masser, 2 Secunda, 3 both) and 6 phase length in days.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetClimateTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetClimateTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 5 of a climate with both moons returns a number other than 3.

**Current climate**

### C9

- claim: `GetCurrentClimate` takes nothing and returns the climate in force. `SetCurrentClimate` takes newClimate and makes it the current one; the change shows at once only after `RefreshCurrentClimate`, and the page lists a fault: after about seven seconds the active climate returns to the earlier default, and `ForceClimate` is the way to block that. `ForceClimate` takes climate, optional, and makes the game keep that climate and block transitions to others; calling it without the argument, or calling `SetCurrentClimate`, lifts the block. Here too `RefreshCurrentClimate` makes the change show. `RefreshCurrentClimate` takes nothing and reloads the current climate so that edits made by the climate setters show; the page says that it sometimes works only when `SetWeather` is called just before it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentClimate
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetCurrentClimate (saved 2026-11-21), https://geckwiki.com/index.php?title=ForceClimate (saved 2026-11-21), https://geckwiki.com/index.php?title=RefreshCurrentClimate (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Seven seconds after `SetCurrentClimate`, the climate is still the one that was set.

## Compatibility notes

Forms are passed as references; ADR 0049 widens them and nothing on these pages depends on the width. Actor value codes, weapon types and flag ids are small numbers.

## Open questions

- What is the unit and zero point of the sunrise and sunset traits: minutes from midnight is the likely reading, but the page only says minutes.
- Which type-7 challenge field is the third value? The page marks it with question marks.
