---
topic: jip-textures-water-weather-worldspace
system: script
status: draft
---

# JIP LN NVSE script functions: texture sets, water, weather and world spaces

## Scope

The functions of the JIP LN plugin that the register files first under the families Texture-Set, Water, Weather and World Space. 40 names. Climates are in jip-challenge-class-climate and the water of cells in jip-cell.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetTextureSetTexture | https://geckwiki.com/index.php?title=GetTextureSetTexture | 2026-11-21 |
| GECK Wiki, SetTextureSetTexture | https://geckwiki.com/index.php?title=SetTextureSetTexture | 2026-11-21 |
| GECK Wiki, GetTextureSetFlag | https://geckwiki.com/index.php?title=GetTextureSetFlag | 2026-11-21 |
| GECK Wiki, SetTextureSetFlag | https://geckwiki.com/index.php?title=SetTextureSetFlag | 2026-11-21 |
| GECK Wiki, GetTextureSetTraitNumeric | https://geckwiki.com/index.php?title=GetTextureSetTraitNumeric | 2026-11-21 |
| GECK Wiki, SetTextureSetTraitNumeric | https://geckwiki.com/index.php?title=SetTextureSetTraitNumeric | 2026-11-21 |
| GECK Wiki, GetWaterTrait | https://geckwiki.com/index.php?title=GetWaterTrait | 2026-11-21 |
| GECK Wiki, SetWaterTrait | https://geckwiki.com/index.php?title=SetWaterTrait | 2026-11-21 |
| GECK Wiki, GetWaterFormEffect | https://geckwiki.com/index.php?title=GetWaterFormEffect | 2026-11-21 |
| GECK Wiki, SetWaterFormEffect | https://geckwiki.com/index.php?title=SetWaterFormEffect | 2026-11-21 |
| GECK Wiki, GetWaterSound | https://geckwiki.com/index.php?title=GetWaterSound | 2026-11-21 |
| GECK Wiki, SetWaterSound | https://geckwiki.com/index.php?title=SetWaterSound | 2026-11-21 |
| GECK Wiki, GetWaterNoiseTexture | https://geckwiki.com/index.php?title=GetWaterNoiseTexture | 2026-11-21 |
| GECK Wiki, SetWaterNoiseTexture | https://geckwiki.com/index.php?title=SetWaterNoiseTexture | 2026-11-21 |
| GECK Wiki, GetCrosshairWater | https://geckwiki.com/index.php?title=GetCrosshairWater | 2026-11-21 |
| GECK Wiki, GetWorldspaceWaterType | https://geckwiki.com/index.php?title=GetWorldspaceWaterType | 2026-11-21 |
| GECK Wiki, SetWorldspaceWaterType | https://geckwiki.com/index.php?title=SetWorldspaceWaterType | 2026-11-21 |
| GECK Wiki, GetWeatherTraitNumeric | https://geckwiki.com/index.php?title=GetWeatherTraitNumeric | 2026-11-21 |
| GECK Wiki, SetWeatherTraitNumeric | https://geckwiki.com/index.php?title=SetWeatherTraitNumeric | 2026-11-21 |
| GECK Wiki, GetWeatherRGBColor | https://geckwiki.com/index.php?title=GetWeatherRGBColor | 2026-11-21 |
| GECK Wiki, SetWeatherRGBColor | https://geckwiki.com/index.php?title=SetWeatherRGBColor | 2026-11-21 |
| GECK Wiki, GetWeatherImageSpaceMod | https://geckwiki.com/index.php?title=GetWeatherImageSpaceMod | 2026-11-21 |
| GECK Wiki, SetWeatherImageSpaceMod | https://geckwiki.com/index.php?title=SetWeatherImageSpaceMod | 2026-11-21 |
| GECK Wiki, GetWeatherTexture | https://geckwiki.com/index.php?title=GetWeatherTexture | 2026-11-21 |
| GECK Wiki, SetWeatherTexture | https://geckwiki.com/index.php?title=SetWeatherTexture | 2026-11-21 |
| GECK Wiki, GetWeatherPrecipitationModel | https://geckwiki.com/index.php?title=GetWeatherPrecipitationModel | 2026-11-21 |
| GECK Wiki, SetWeatherPrecipitationModel | https://geckwiki.com/index.php?title=SetWeatherPrecipitationModel | 2026-11-21 |
| GECK Wiki, GetCurrentWeather | https://geckwiki.com/index.php?title=GetCurrentWeather | 2026-11-21 |
| GECK Wiki, GetWindDirection | https://geckwiki.com/index.php?title=GetWindDirection | 2026-11-21 |
| GECK Wiki, SetWindDirection | https://geckwiki.com/index.php?title=SetWindDirection | 2026-11-21 |
| GECK Wiki, TriggerLightningFX | https://geckwiki.com/index.php?title=TriggerLightningFX | 2026-11-21 |
| GECK Wiki, SetWeatherTransitionTimeOverride | https://geckwiki.com/index.php?title=SetWeatherTransitionTimeOverride | 2026-11-21 |
| GECK Wiki, GetWorldspaceClimate | https://geckwiki.com/index.php?title=GetWorldspaceClimate | 2026-11-21 |
| GECK Wiki, SetWorldspaceClimate | https://geckwiki.com/index.php?title=SetWorldspaceClimate | 2026-11-21 |
| GECK Wiki, GetWorldspaceImagespace | https://geckwiki.com/index.php?title=GetWorldspaceImagespace | 2026-11-21 |
| GECK Wiki, SetWorldspaceImagespace | https://geckwiki.com/index.php?title=SetWorldspaceImagespace | 2026-11-21 |
| GECK Wiki, GetWorldspaceNoiseTexture | https://geckwiki.com/index.php?title=GetWorldspaceNoiseTexture | 2026-11-21 |
| GECK Wiki, SetWorldspaceNoiseTexture | https://geckwiki.com/index.php?title=SetWorldspaceNoiseTexture | 2026-11-21 |
| GECK Wiki, GetWorldspaceParentWorldspace | https://geckwiki.com/index.php?title=GetWorldspaceParentWorldspace | 2026-11-21 |
| GECK Wiki, GetWorldspacePersistentCell | https://geckwiki.com/index.php?title=GetWorldspacePersistentCell | 2026-11-21 |

## Claims

**Texture sets**

### C1

- claim: `GetTextureSetTexture` takes textureSet and mapID (0 to 5) and returns the texture path of that map as a string; `SetTextureSetTexture` takes the same and texturePath (string). The maps are 0 diffuse, 1 normal and gloss, 2 environment mask, 3 glow, skin or hair, 4 height, 5 environment. `GetTextureSetFlag` takes textureSet and flagID (0 to 3) and returns 1 or 0; `SetTextureSetFlag` takes the same and newValue (0 or 1): 0 no specular map, 1 parallax, 2 alpha blending, 3 alpha testing.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTextureSetTexture
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetTextureSetTexture (saved 2026-11-21), https://geckwiki.com/index.php?title=GetTextureSetFlag (saved 2026-11-21), https://geckwiki.com/index.php?title=SetTextureSetFlag (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetTextureSetTexture` with map 2 returns the diffuse path of the set.

### C2

- claim: `GetTextureSetTraitNumeric` takes textureSet and traitID (0 to 8) and returns a float; `SetTextureSetTraitNumeric` takes the same and newValue (float). The traits are 0 and 1 minimum and maximum width, 2 and 3 minimum and maximum height, 4 depth, 5 shininess, 6 parallax scale, 7 parallax passes, 8 colour as one number of red, green and blue with three decimal digits each.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetTextureSetTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetTextureSetTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting trait 3 to 32, reading trait 3 returns another number.

**Water**

### C3

- claim: `GetWaterTrait` takes waterType and traitID (0 to 50) and returns a float; `SetWaterTrait` takes the same and newValue (float), though the syntax line on its page is written with the getter's name. Known traits: 0 opacity, 1 a flags mask (1 causes damage, 2 reflective), 6 sun power, 7 reflectivity, 8 Fresnel amount, 10 and 11 fog distance above water at the near and far plane, 12 shallow colour, 13 deep colour, 14 reflection colour, 16 to 19 rain simulation force, velocity, falloff and dampener, 20 to 24 displacement simulation starting size, force, velocity, falloff and dampener, 25 rain simulation starting size, 26 noise scale of the normals, 27 to 29 wind direction of noise layers 1 to 3, 30 to 32 wind speed of noise layers 1 to 3, 33 and 34 depth falloff start and end of the normals, 35 fog amount above water, 36 texture coordinate scale of the normals, 37 fog amount under water, 38 and 39 fog distance under water at the near and far plane, 40 distortion amount, 41 shininess, 42 reflection HDR multiplier, 43 light radius, 44 light brightness, 45 to 47 texture coordinate scale of layers 1 to 3, 48 to 50 amplitude scale of layers 1 to 3. Traits 2 to 5, 9 and 15 are marked unknown. The colours are one number of red, green and blue with three decimal digits each.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWaterTrait
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWaterTrait (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetWaterTrait` with id 41 and value 500, `GetWaterTrait` with id 41 returns another number.

### C4

- claim: `GetWaterFormEffect` takes water and returns the actor effect attached to the water type; `SetWaterFormEffect` takes waterType and actorEffect. `GetWaterSound` takes waterType and returns its open sound; `SetWaterSound` takes waterType and sound. `GetWaterNoiseTexture` takes waterType and returns the path of its noise texture as a string; `SetWaterNoiseTexture` takes waterType and texturePath, and that path is relative to the game's main folder, not to the textures folder.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWaterFormEffect
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWaterFormEffect (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWaterSound (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWaterSound (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWaterNoiseTexture (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWaterNoiseTexture (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `SetWaterNoiseTexture` with a path that starts at the textures folder loads the texture.

### C5

- claim: `GetCrosshairWater` takes nothing and returns the water type that belongs to the reference under the crosshair, only for objects within activation range. `GetWorldspaceWaterType` takes worldSpace and returns its water type; `SetWorldspaceWaterType` takes worldSpace and waterType.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCrosshairWater
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetWorldspaceWaterType (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWorldspaceWaterType (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetCrosshairWater` returns a water type for a water source beyond activation range.

**Weather forms**

### C6

- claim: `GetWeatherTraitNumeric` takes weather and traitID (0 to 20) and returns a float; `SetWeatherTraitNumeric` takes the same and newValue (float). The traits are 0 to 3 the cloud speed of layers 0 to 3, 4 wind speed, 5 transition delta, 6 sun glare, 7 sun damage, 8 precipitation begin fade in, 9 precipitation end fade out, 10 lightning begin fade in, 11 lightning end fade out, 12 lightning frequency, 13 weather classification, 14 lightning colour as one number of red, green and blue, 15 and 16 fog distance day near and far, 17 and 18 fog distance night near and far, 19 fog power day, 20 fog power night. The classifications are 0 none, 1 pleasant, 2 cloudy, 4 rainy, 8 snow.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeatherTraitNumeric
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeatherTraitNumeric (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Trait 13 of a weather the editor classifies as rainy returns a number other than 4.

### C7

- claim: `GetWeatherRGBColor` takes weather, typeID (0 to 9), timeID (0 to 5) and cloudLayer (0 to 3) and returns the colour as an integer; `SetWeatherRGBColor` takes weather, typeID, timeID, newColor and cloudLayer. The colour is one decimal number, red times a million plus green times a thousand plus blue, so 128032224 is red 128, green 32, blue 224. The types are 0 sky upper, 1 fog, 2 clouds lower, 3 ambient, 4 sunlight, 5 sun, 6 stars, 7 sky lower, 8 horizon, 9 clouds upper. The times are 0 sunrise, 1 day, 2 sunset, 3 night, 4 high noon, 5 midnight. The examples leave cloudLayer out; the pages do not say for which types it matters.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeatherRGBColor
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeatherRGBColor (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetWeatherRGBColor` after `SetWeatherRGBColor` with 128032224 for the same type and time returns another number.

### C8

- claim: `GetWeatherImageSpaceMod` takes weather and timeID (0 to 5, the same times) and returns the image space modifier for that time; `SetWeatherImageSpaceMod` takes the same and newImageSpaceMod, and without it sets none. `GetWeatherTexture` takes weather and layerIndex (0 to 3) and returns that cloud layer's texture path; `SetWeatherTexture` takes the same and texturePath, and when the weather is the loaded one the change shows only after the weather is loaded again, by entering an interior or switching to another weather. `GetWeatherPrecipitationModel` takes weather and returns the model path of its precipitation; `SetWeatherPrecipitationModel` takes weather and modelPath.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWeatherImageSpaceMod
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWeatherImageSpaceMod (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWeatherTexture (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWeatherTexture (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWeatherPrecipitationModel (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWeatherPrecipitationModel (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A texture set on the loaded weather shows at once without a reload.

**Weather in force**

### C9

- claim: `GetCurrentWeather` takes nothing and returns the current weather. `GetWindDirection` takes nothing and returns in degrees the direction the wind blows towards: 0 north, 90 east, -90 west, 180 or -180 south; `SetWindDirection` takes windAngle (float). `TriggerLightningFX` takes nothing and makes one lightning flash with its sound, and only works while the player is outdoors and it rains. `SetWeatherTransitionTimeOverride` takes transTime (integer, optional), a number of real seconds that a full change from one weather to the next then takes, for all weathers, in place of each weather's own transition delta, which by the page allows 30 seconds at most. Calling it with 0 or without the argument removes the override.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetCurrentWeather
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetWindDirection (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWindDirection (saved 2026-11-21), https://geckwiki.com/index.php?title=TriggerLightningFX (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWeatherTransitionTimeOverride (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With an override of 90, a weather change is complete after 30 seconds.

**World spaces**

### C10

- claim: `GetWorldspaceClimate` takes worldSpace and returns its climate; `SetWorldspaceClimate` takes worldSpace and newClimate. `GetWorldspaceImagespace` takes worldSpace and returns its image space; `SetWorldspaceImagespace` takes worldSpace and imageSpace. `GetWorldspaceNoiseTexture` takes worldSpace and returns the path of its water noise texture as a string; `SetWorldspaceNoiseTexture` takes worldSpace and texturePath, relative to the game's main folder as for the water type's noise texture.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWorldspaceClimate
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetWorldspaceClimate (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWorldspaceImagespace (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWorldspaceImagespace (saved 2026-11-21), https://geckwiki.com/index.php?title=GetWorldspaceNoiseTexture (saved 2026-11-21), https://geckwiki.com/index.php?title=SetWorldspaceNoiseTexture (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `SetWorldspaceClimate`, `GetWorldspaceClimate` returns the earlier climate.

### C11

- claim: `GetWorldspaceParentWorldspace`, also `GetWorldParentWorld`, takes worldspace and returns its parent world space. `GetWorldspacePersistentCell` takes worldspace and returns the special cell that holds all persistent references of that world space.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetWorldspaceParentWorldspace
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetWorldspacePersistentCell (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `GetWorldspacePersistentCell` returns no form for a world space that has persistent references.

## Compatibility notes

This project's remarks, not claims of the pages. The noise texture paths are relative to the game folder and so start with the Data folder; a rebuild maps them into its virtual file system. The packed colour number is decimal, not hexadecimal.

## Open questions

- For which colour types does cloudLayer matter, and is it optional?
- What is the sign convention between north-east and north-west beyond the six directions the page lists?
