---
topic: johnnyguitar-sound-and-weather
system: script
status: draft
---

# JohnnyGuitar NVSE script functions: container, explosion and projectile sounds, media sets, music types, sounds by path and region weather

## Scope

Functions of the JohnnyGuitar plugin that change which sounds forms use or read them back, the media set and music type traits, combat music, stopping and querying sounds by file path, the colour of the sky, and the weather data of regions. The audio marker and radio functions are in the events and records files of this extender.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetContainerSound | https://geckwiki.com/index.php?title=GetContainerSound | 2026-11-21 |
| GECK Wiki, SetContainerSound | https://geckwiki.com/index.php?title=SetContainerSound | 2026-11-21 |
| GECK Wiki, SetExplosionSound | https://geckwiki.com/index.php?title=SetExplosionSound | 2026-11-21 |
| GECK Wiki, SetProjectileSound | https://geckwiki.com/index.php?title=SetProjectileSound | 2026-11-21 |
| GECK Wiki, SetUIUpdateSound | https://geckwiki.com/index.php?title=SetUIUpdateSound | 2026-11-21 |
| GECK Wiki, GetMediaSetTraitNumeric | https://geckwiki.com/index.php?title=GetMediaSetTraitNumeric | 2026-11-21 |
| GECK Wiki, SetMediaSetTraitNumeric | https://geckwiki.com/index.php?title=SetMediaSetTraitNumeric | 2026-11-21 |
| GECK Wiki, GetMediaSetTraitSound | https://geckwiki.com/index.php?title=GetMediaSetTraitSound | 2026-11-21 |
| GECK Wiki, SetMediaSetTraitSound | https://geckwiki.com/index.php?title=SetMediaSetTraitSound | 2026-11-21 |
| GECK Wiki, GetMediaSetTraitString | https://geckwiki.com/index.php?title=GetMediaSetTraitString | 2026-11-21 |
| GECK Wiki, SetMediaSetTraitString | https://geckwiki.com/index.php?title=SetMediaSetTraitString | 2026-11-21 |
| GECK Wiki, GetMusicTypeDB | https://geckwiki.com/index.php?title=GetMusicTypeDB | 2026-11-21 |
| GECK Wiki, GetMusicTypePath | https://geckwiki.com/index.php?title=GetMusicTypePath | 2026-11-21 |
| GECK Wiki, SetMusicTypeDB | https://geckwiki.com/index.php?title=SetMusicTypeDB | 2026-11-21 |
| GECK Wiki, ToggleCombatMusic | https://geckwiki.com/index.php?title=ToggleCombatMusic | 2026-11-21 |
| GECK Wiki, IsCombatMusicEnabled | https://geckwiki.com/index.php?title=IsCombatMusicEnabled | 2026-11-21 |
| GECK Wiki, IsSoundPlayingFromPath | https://geckwiki.com/index.php?title=IsSoundPlayingFromPath | 2026-11-21 |
| GECK Wiki, StopSoundFromPath | https://geckwiki.com/index.php?title=StopSoundFromPath | 2026-11-21 |
| GECK Wiki, StopSound3DFromPath | https://geckwiki.com/index.php?title=StopSound3DFromPath | 2026-11-21 |
| GECK Wiki, GetRegionWeathers | https://geckwiki.com/index.php?title=GetRegionWeathers | 2026-11-21 |
| GECK Wiki, IsWeatherInRegion | https://geckwiki.com/index.php?title=IsWeatherInRegion | 2026-11-21 |
| GECK Wiki, RemoveRegionWeather | https://geckwiki.com/index.php?title=RemoveRegionWeather | 2026-11-21 |
| GECK Wiki, ClearRegionWeathers | https://geckwiki.com/index.php?title=ClearRegionWeathers | 2026-11-21 |
| GECK Wiki, GetRegionWeatherOverride | https://geckwiki.com/index.php?title=GetRegionWeatherOverride | 2026-11-21 |
| GECK Wiki, SetRegionWeatherOverride | https://geckwiki.com/index.php?title=SetRegionWeatherOverride | 2026-11-21 |
| GECK Wiki, GetRegionWeatherPriority | https://geckwiki.com/index.php?title=GetRegionWeatherPriority | 2026-11-21 |
| GECK Wiki, SetRegionWeatherPriority | https://geckwiki.com/index.php?title=SetRegionWeatherPriority | 2026-11-21 |
| GECK Wiki, GetCurrentSkyColor | https://geckwiki.com/index.php?title=GetCurrentSkyColor | 2026-11-21 |

## Claims

**Sounds attached to forms**

### C1

- claim: `GetContainerSound` takes container (a base form) and whichSound (0 open, 1 close, 2 random or looping) and returns the sound form. `SetContainerSound` takes the same two and newSound and sets it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetContainerSound
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetContainerSound (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Index 2 returns the open sound.

### C2

- claim: `SetExplosionSound` takes explosion, soundID (1 or 2) and sound, and sets one of the two sounds of an explosion. `SetProjectileSound` takes projectile, soundID (1 projectile sound, 2 countdown sound, 3 disable sound) and sound.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetExplosionSound
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetProjectileSound (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Sound 3 of an explosion is accepted.

### C3

- claim: `SetUIUpdateSound` takes sound and type (1 to 4) and replaces one of four fixed interface sounds with a sound form: 1 quest failed, 2 quest added, 3 quest completed, 4 location discovered.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetUIUpdateSound
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Type 5 is accepted.

**Media sets and music types**

### C4

- claim: `GetMediaSetTraitNumeric` takes MediaSet and traitID (0 to 17) and returns a float; `SetMediaSetTraitNumeric` takes the same and newValue. Trait 0 is the type (0 battle, 1 location, 2 dungeon, 3 incidental). One trait can carry up to three meanings, and the type of the set decides which; the page gives the alternatives per trait and does not say which type uses which. Traits 1 to 3 are decibel levels: 1 loop, battle or day outer; 2 explore or day middle; 3 suspense or day inner. Traits 4 to 6 are the night decibel levels outer, middle, inner; 7 to 9 the day boundary percentages outer, middle, inner; 10 to 12 the night boundary percentages in the same order; 13 the flags. Traits 14 to 16 are timing values: 14 wait time, minimum time on, or daytime minimum; 15 loop fade out, crossfade overlap of looping and random sounds, or nighttime minimum; 16 recovery time, layer crossfade time, or daytime maximum. Trait 17 is the nighttime maximum.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMediaSetTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetMediaSetTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: Trait 0 of a location set is not 1.

### C5

- claim: `GetMediaSetTraitSound` and `SetMediaSetTraitSound` take MediaSet and traitID (0 or 1) and read or set a sound form: 0 the intro or the daytime sound, 1 the outro or the nighttime sound. The setter takes newForm. `GetMediaSetTraitString` and `SetMediaSetTraitString` take traitID (0 to 5) and read or set a sound path as a string: 0 loop, battle or day outer; 1 explore or day middle; 2 suspense or day inner; 3 night outer; 4 night middle; 5 night inner. The setter takes newValue.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMediaSetTraitSound
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetMediaSetTraitSound (saved 2026-11-21), https://geckwiki.com/index.php?title=GetMediaSetTraitString (saved 2026-11-21), https://geckwiki.com/index.php?title=SetMediaSetTraitString (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: String trait 6 is accepted.

### C6

- claim: `GetMusicTypeDB` takes musicType and returns its decibel trait as a float; `GetMusicTypePath` returns its file path as a string. `SetMusicTypeDB` sets the decibel trait; its syntax line on the page names only the music type, so the page does not say how the value is given.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMusicTypeDB
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetMusicTypePath (saved 2026-11-21), https://geckwiki.com/index.php?title=SetMusicTypeDB (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: The path function returns a number.

### C7

- claim: `ToggleCombatMusic` takes toggle (0 or 1) and turns combat music off or on until the game is restarted. `IsCombatMusicEnabled` returns 1 when it is on and 0 when it was turned off by that function.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleCombatMusic
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsCombatMusicEnabled (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Combat music stays off after a restart where it was turned off.

**Sounds by file path**

### C8

- claim: `IsSoundPlayingFromPath` (version 5.17) takes path (string) and objectRef (optional) and returns 1 when that sound file is playing from that object, or from any object when none is given.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsSoundPlayingFromPath
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Without objectRef it checks only the player.

### C9

- claim: `StopSoundFromPath` (version 5.17) takes path, relative to the game's folder, and fadeTime (float) and stops every instance of that sound, returning 1 on success. The page calls it preferable to `StopSoundFile`, which has several limits. `StopSound3DFromPath` (version 5.17) is called on a reference and takes the same two and stops the instances playing from that source.
- tag: documented
- source: https://geckwiki.com/index.php?title=StopSoundFromPath
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=StopSound3DFromPath (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Both stop the sound at once whatever the fade time.

**Region weather and the sky**

### C10

- claim: `GetRegionWeathers` takes region and returns an array of the weather forms in its weather data. `IsWeatherInRegion` takes region and weather and returns 1 when it is there. `RemoveRegionWeather` removes one and `ClearRegionWeathers` removes all of them.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRegionWeathers
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsWeatherInRegion (saved 2026-11-21), https://geckwiki.com/index.php?title=RemoveRegionWeather (saved 2026-11-21), https://geckwiki.com/index.php?title=ClearRegionWeathers (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The array after `ClearRegionWeathers` is not empty.

### C11

- claim: `GetRegionWeatherOverride` returns 1 when the weather data of the region has its override flag; `SetRegionWeatherOverride` takes region and flag. `GetRegionWeatherPriority` returns the priority as an integer; `SetRegionWeatherPriority` takes region and priority.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetRegionWeatherOverride
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetRegionWeatherOverride (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRegionWeatherPriority (saved 2026-11-21), https://geckwiki.com/index.php?title=SetRegionWeatherPriority (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting priority 5 the getter returns another number.

### C12

- claim: `GetCurrentSkyColor` takes colorType and three script variables, writes the red, green and blue of that part of the sky into them and returns whether it succeeded. The types: 0 upper sky, 1 fog, 2 lower clouds, 3 ambient, 4 sunlight, 5 sun, 6 stars, 7 lower sky, 8 horizon, 9 upper clouds.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentSkyColor
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Type 10 returns success.

**Compatibility notes**

### C13

- claim: The page labels each media set trait with the name of a field of the media set record in plugin files, so the trait numbers follow that record. Design note of this project, not a statement of the page: a rebuild reads those records as data and keeps the trait numbers of this page.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMediaSetTraitNumeric
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: low
- falsified-by: A page gives a trait number above 17 for the numeric functions.

## Open questions

- What the trait numbers of a media set mean for each of its four types: the page says one number holds up to three different values depending on the type and points to the editor's record view.
- Whether `SetMusicTypeDB` takes a second argument for the value; its page lists only the music type in its syntax.
- Whether a sound set with `SetContainerSound`, `SetExplosionSound` or `SetProjectileSound` is stored in the save.
- What `GetCurrentSkyColor` returns before any weather has been set, and the colour numbers' scale.
- The opcodes of these functions. The reference pages state none.
