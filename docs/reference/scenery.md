# Weather, light, water, textures, grass

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### ClearRegionWeathers

Takes every weather out of the list of a region.

- **Name:** `clearRegionWeathers` in Luau, `clear_region_weathers` in Python, Ruby and Rust
- **Parameters:**
  - `region`: `form`, a region of a worldspace (`region`)
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=ClearRegionWeathers))

### ClimateAddWeatherType

Adds a weather to a climate with a chance from 0 to 100 and perhaps a global, and returns whether it did. A weather that is in the list gets this chance and this global.

- **Name:** `climateAddWeatherType` in Luau, `climate_add_weather_type` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
  - `weather`: `form`, a weather (`weather`)
  - `chance`: `int`
  - `globalVar` (`global_var` in Python, Ruby and Rust): `form`, a global variable (`global`). It may be left out
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=ClimateAddWeatherType))

### ClimateRemoveWeatherType

Takes a weather out of the list of a climate, and returns whether it did.

- **Name:** `climateRemoveWeatherType` in Luau, `climate_remove_weather_type` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
  - `weather`: `form`, a weather (`weather`)
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=ClimateRemoveWeatherType))

### ForceClimate

Makes this climate count until the function is called without one. It shows at once only after `RefreshCurrentClimate`.

- **Name:** `forceClimate` in Luau, `force_climate` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`). It may be left out
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=ForceClimate))

### GetAnimAction

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getAnimAction` in Luau, `get_anim_action` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=IsBlockingOrAiming))

### GetClimateNightSkyModel

Returns the path of the model of the night sky of a climate.

- **Name:** `getClimateNightSkyModel` in Luau, `get_climate_night_sky_model` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
- **Returns:** `text`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetClimateNightSkyModel))

### GetClimateNthWeatherChance

Returns the chance of the weather at a place in the list of a climate.

- **Name:** `getClimateNthWeatherChance` in Luau, `get_climate_nth_weather_chance` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
  - `weatherIndex` (`weather_index` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetClimateNthWeatherChance))

### GetClimateNthWeatherGlobal

Returns the global of the weather at a place in the list of a climate, if it has one.

- **Name:** `getClimateNthWeatherGlobal` in Luau, `get_climate_nth_weather_global` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
  - `weatherIndex` (`weather_index` in Python, Ruby and Rust): `int`
- **Returns:** `form`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetClimateNthWeatherGlobal))

### GetClimateNthWeatherType

Returns the weather at a place in the list of a climate. The first place is 0.

- **Name:** `getClimateNthWeatherType` in Luau, `get_climate_nth_weather_type` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
  - `weatherIndex` (`weather_index` in Python, Ruby and Rust): `int`
- **Returns:** `form`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetClimateNthWeatherType))

### GetClimateNumWeatherTypes

Returns how many weathers a climate lists.

- **Name:** `getClimateNumWeatherTypes` in Luau, `get_climate_num_weather_types` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
- **Returns:** `int`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetClimateNumWeatherTypes))

### GetClimateSunGlareTexture

Returns the path of the picture of the glare of the sun of a climate.

- **Name:** `getClimateSunGlareTexture` in Luau, `get_climate_sun_glare_texture` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
- **Returns:** `text`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetClimateSunGlareTexture))

### GetClimateSunTexture

Returns the path of the picture of the sun of a climate.

- **Name:** `getClimateSunTexture` in Luau, `get_climate_sun_texture` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
- **Returns:** `text`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetClimateSunTexture))

### GetClimateTraitNumeric

Returns a number of a climate: 0 to 3 are the begin and the end of the sunrise and of the sunset in minutes, 4 is the volatility, 5 says which moons there are and 6 how many days a phase lasts.

- **Name:** `getClimateTraitNumeric` in Luau, `get_climate_trait_numeric` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
  - `traitID` (`trait_id` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetClimateTraitNumeric))

### GetCurrentClimate

Returns the climate that counts now.

- **Name:** `getCurrentClimate` in Luau, `get_current_climate` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetCurrentClimate))

### GetCurrentWeather

Returns the weather that is on.

- **Name:** `getCurrentWeather` in Luau, `get_current_weather` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetCurrentWeather))

### GetInteriorLightingTraitNumeric

Returns a number of the light of an inner cell: 0 to 2 the light around, 3 to 5 the directed light, 6 and 7 its direction, 8 its fade, 9 to 11 the fog, 12 and 13 where it begins and ends, 14 its power, 15 where drawing ends.

- **Name:** `getInteriorLightingTraitNumeric` in Luau, `get_interior_lighting_trait_numeric` in Python, Ruby and Rust
- **Parameters:**
  - `interiorCell` (`interior_cell` in Python, Ruby and Rust): `form`, a cell (`cell`)
  - `traitID` (`trait_id` in Python, Ruby and Rust): `int`
- **Returns:** `float`
- **Permission:** `light.read`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=GetInteriorLightingTraitNumeric))

### GetIsCurrentWeather

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getIsCurrentWeather` in Luau, `get_is_current_weather` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetLightFlag

Returns 1 when a lamp has a mark, and else 0. The marks have numbers from 0 to 31.

- **Name:** `getLightFlag` in Luau, `get_light_flag` in Python, Ruby and Rust
- **Parameters:**
  - `light`: `form`, a lamp (`light`)
  - `flagID` (`flag_id` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** `light.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetLightFlag))

### GetLightingTemplateCell

Returns the cell whose values a template of light copies.

- **Name:** `getLightingTemplateCell` in Luau, `get_lighting_template_cell` in Python, Ruby and Rust
- **Parameters:**
  - `lightTemplate` (`light_template` in Python, Ruby and Rust): `form`, a template from which cells take their light (`lighting_template`)
- **Returns:** `form`
- **Permission:** `light.read`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=GetLightingTemplateCell))

### GetLightingTemplateTraitNumeric

Returns a number of a template of light: 1 to 3 the light around, 4 to 6 the directed light, 7 to 9 the fog, 10 and 11 where it begins and ends, 12 and 13 the direction of the directed light, 14 its fade, 15 where drawing ends, 16 the power of the fog.

- **Name:** `getLightingTemplateTraitNumeric` in Luau, `get_lighting_template_trait_numeric` in Python, Ruby and Rust
- **Parameters:**
  - `lightTemplate` (`light_template` in Python, Ruby and Rust): `form`, a template from which cells take their light (`lighting_template`)
  - `traitID` (`trait_id` in Python, Ruby and Rust): `int`
- **Returns:** `float`
- **Permission:** `light.read`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=GetLightingTemplateTraitNumeric))

### GetLightTraitNumeric

Returns a number of a lamp: 0 the radius, 1 to 3 the colour, 4 the exponent of its falloff, 5 the angle of view, 6 the fade.

- **Name:** `getLightTraitNumeric` in Luau, `get_light_trait_numeric` in Python, Ruby and Rust
- **Parameters:**
  - `light`: `form`, a lamp (`light`)
  - `traitID` (`trait_id` in Python, Ruby and Rust): `int`
- **Returns:** `float`
- **Permission:** `light.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetLightTraitNumeric))

### GetNthRegionWeatherChance

Returns the chance of the weather at a place in the list of a region.

- **Name:** `getNthRegionWeatherChance` in Luau, `get_nth_region_weather_chance` in Python, Ruby and Rust
- **Parameters:**
  - `region`: `form`, a region of a worldspace (`region`)
  - `index`: `int`
- **Returns:** `int`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=GetNthRegionWeatherChance))

### GetNthRegionWeatherGlobal

Returns the global of the weather at a place in the list of a region.

- **Name:** `getNthRegionWeatherGlobal` in Luau, `get_nth_region_weather_global` in Python, Ruby and Rust
- **Parameters:**
  - `region`: `form`, a region of a worldspace (`region`)
  - `index`: `int`
- **Returns:** `form`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=GetNthRegionWeatherGlobal))

### GetNthRegionWeatherType

Returns the weather at a place in the list of a region. The first place is 0.

- **Name:** `getNthRegionWeatherType` in Luau, `get_nth_region_weather_type` in Python, Ruby and Rust
- **Parameters:**
  - `region`: `form`, a region of a worldspace (`region`)
  - `index`: `int`
- **Returns:** `form`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=GetNthRegionWeatherType))

### GetOutgoingWeather

Returns the weather that goes.

- **Name:** `getOutgoingWeather` in Luau, `get_outgoing_weather` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** Climate Control NVSE ([page](https://geckwiki.com/index.php?title=GetOutgoingWeather))

### GetRadius

Returns the radius of a lamp: of the given one, or of the reference the function is called on.

- **Name:** `getRadius` in Luau, `get_radius` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `light` is given
- **Parameters:**
  - `light`: `form`, a lamp (`light`). It may be left out
- **Returns:** `float`
- **Permission:** `light.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetRadius))

### GetRegionWeatherOverride

Returns whether the weathers of a region have the mark that they override.

- **Name:** `getRegionWeatherOverride` in Luau, `get_region_weather_override` in Python, Ruby and Rust
- **Parameters:**
  - `region`: `form`, a region of a worldspace (`region`)
- **Returns:** `int`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=GetRegionWeatherOverride))

### GetRegionWeatherPriority

Returns the priority of the weathers of a region.

- **Name:** `getRegionWeatherPriority` in Luau, `get_region_weather_priority` in Python, Ruby and Rust
- **Parameters:**
  - `region`: `form`, a region of a worldspace (`region`)
- **Returns:** `int`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=GetRegionWeatherPriority))

### GetWeatherImageSpaceMod

Returns the modifier of the image space that a weather has at a time of the day.

- **Name:** `getWeatherImageSpaceMod` in Luau, `get_weather_image_space_mod` in Python, Ruby and Rust
- **Parameters:**
  - `weather`: `form`, a weather (`weather`)
  - `timeID` (`time_id` in Python, Ruby and Rust): `int`
- **Returns:** `form`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetWeatherImageSpaceMod))

### GetWeatherPrecipitationModel

Returns the path of the model of what falls in a weather.

- **Name:** `getWeatherPrecipitationModel` in Luau, `get_weather_precipitation_model` in Python, Ruby and Rust
- **Parameters:**
  - `weather`: `form`, a weather (`weather`)
- **Returns:** `text`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetWeatherPrecipitationModel))

### GetWeatherRGBColor

Returns a colour of a weather for one of ten things at one of six times of the day. The colour is one number: red times a million, green times a thousand, and blue. The layer of clouds is for the colours of clouds, and the examples leave it out.

- **Name:** `getWeatherRGBColor` in Luau, `get_weather_rgb_color` in Python, Ruby and Rust
- **Parameters:**
  - `weather`: `form`, a weather (`weather`)
  - `typeID` (`type_id` in Python, Ruby and Rust): `int`
  - `timeID` (`time_id` in Python, Ruby and Rust): `int`
  - `cloudLayer` (`cloud_layer` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetWeatherRGBColor))

### GetWeatherTexture

Returns the path of the picture of a layer of clouds of a weather.

- **Name:** `getWeatherTexture` in Luau, `get_weather_texture` in Python, Ruby and Rust
- **Parameters:**
  - `weather`: `form`, a weather (`weather`)
  - `layerIndex` (`layer_index` in Python, Ruby and Rust): `int`
- **Returns:** `text`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetWeatherTexture))

### GetWeatherTraitNumeric

Returns a number of a weather. The page lists the numbers of the traits: the speeds of the four layers of clouds, the wind, the change, the sun, what falls, the lightning, the class and the fog.

- **Name:** `getWeatherTraitNumeric` in Luau, `get_weather_trait_numeric` in Python, Ruby and Rust
- **Parameters:**
  - `weather`: `form`, a weather (`weather`)
  - `traitID` (`trait_id` in Python, Ruby and Rust): `int`
- **Returns:** `float`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetWeatherTraitNumeric))

### GetWindDirection

Returns where the wind blows to, in degrees: 0 is north, 90 east, -90 west, and both 180 and -180 are south.

- **Name:** `getWindDirection` in Luau, `get_wind_direction` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `float`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetWindDirection))

### IsIdlePlaying

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isIdlePlaying` in Luau, `is_idle_playing` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=IsIdlePlayingEx))

### IsRaining

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isRaining` in Luau, `is_raining` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=TriggerLightningFX))

### IsWeatherInRegion

Returns whether a region lists a weather.

- **Name:** `isWeatherInRegion` in Luau, `is_weather_in_region` in Python, Ruby and Rust
- **Parameters:**
  - `region`: `form`, a region of a worldspace (`region`)
  - `weather`: `form`, a weather (`weather`)
- **Returns:** `int`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=IsWeatherInRegion))

### RefreshCurrentClimate

Lets what was changed of the climate count now.

- **Name:** `refreshCurrentClimate` in Luau, `refresh_current_climate` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=RefreshCurrentClimate))

### RemoveRegionWeather

Takes a weather out of the list of a region.

- **Name:** `removeRegionWeather` in Luau, `remove_region_weather` in Python, Ruby and Rust
- **Parameters:**
  - `region`: `form`, a region of a worldspace (`region`)
  - `weather`: `form`, a weather (`weather`)
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=RemoveRegionWeather))

### SetClimateNightSkyModel

Gives a climate another model of the night sky.

- **Name:** `setClimateNightSkyModel` in Luau, `set_climate_night_sky_model` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
  - `modelPath` (`model_path` in Python, Ruby and Rust): `text`
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetClimateNightSkyModel))

### SetClimateSunGlareTexture

Gives a climate another picture of the glare of the sun.

- **Name:** `setClimateSunGlareTexture` in Luau, `set_climate_sun_glare_texture` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
  - `texturePath` (`texture_path` in Python, Ruby and Rust): `text`
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetClimateSunGlareTexture))

### SetClimateSunTexture

Gives a climate another picture of the sun.

- **Name:** `setClimateSunTexture` in Luau, `set_climate_sun_texture` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
  - `texturePath` (`texture_path` in Python, Ruby and Rust): `text`
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetClimateSunTexture))

### SetClimateTraitNumeric

Changes a number of a climate, by the traits of `GetClimateTraitNumeric`, and returns the value.

- **Name:** `setClimateTraitNumeric` in Luau, `set_climate_trait_numeric` in Python, Ruby and Rust
- **Parameters:**
  - `climate`: `form`, a climate (`climate`)
  - `traitID` (`trait_id` in Python, Ruby and Rust): `int`
  - `newValue` (`new_value` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetClimateTraitNumeric))

### SetCurrentClimate

Makes this climate the one that counts, and returns a climate. It shows at once only after `RefreshCurrentClimate`. The page lists as a fault that the climate of before is back after some seven seconds.

- **Name:** `setCurrentClimate` in Luau, `set_current_climate` in Python, Ruby and Rust
- **Parameters:**
  - `newClimate` (`new_climate` in Python, Ruby and Rust): `form`, a climate (`climate`)
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetCurrentClimate))

### SetInteriorLightingTraitNumeric

Sets a number of the light of an inner cell, with the numbers of GetInteriorLightingTraitNumeric.

- **Name:** `setInteriorLightingTraitNumeric` in Luau, `set_interior_lighting_trait_numeric` in Python, Ruby and Rust
- **Parameters:**
  - `interiorCell` (`interior_cell` in Python, Ruby and Rust): `form`, a cell (`cell`)
  - `traitID` (`trait_id` in Python, Ruby and Rust): `int`
  - `newValue` (`new_value` in Python, Ruby and Rust): `float`
- **Returns:** `nothing`
- **Permission:** `light.write`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=SetInteriorLightingTraitNumeric))

### SetLightFlag

Sets a mark of a lamp with 1 and takes it away with 0. Returns the value of the mark.

- **Name:** `setLightFlag` in Luau, `set_light_flag` in Python, Ruby and Rust
- **Parameters:**
  - `light`: `form`, a lamp (`light`)
  - `flagID` (`flag_id` in Python, Ruby and Rust): `int`
  - `newValue` (`new_value` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetLightFlag))

### SetLightingTemplateCell

Sets the cell whose values a template of light copies.

- **Name:** `setLightingTemplateCell` in Luau, `set_lighting_template_cell` in Python, Ruby and Rust
- **Parameters:**
  - `lightTemplate` (`light_template` in Python, Ruby and Rust): `form`, a template from which cells take their light (`lighting_template`)
  - `cell`: `form`, a cell (`cell`)
- **Returns:** `nothing`
- **Permission:** `light.write`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=SetLightingTemplateCell))

### SetLightingTemplateTraitNumeric

Sets a number of a template of light, with the numbers of GetLightingTemplateTraitNumeric.

- **Name:** `setLightingTemplateTraitNumeric` in Luau, `set_lighting_template_trait_numeric` in Python, Ruby and Rust
- **Parameters:**
  - `lightTemplate` (`light_template` in Python, Ruby and Rust): `form`, a template from which cells take their light (`lighting_template`)
  - `traitID` (`trait_id` in Python, Ruby and Rust): `int`
  - `newValue` (`new_value` in Python, Ruby and Rust): `float`
- **Returns:** `nothing`
- **Permission:** `light.write`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=SetLightingTemplateTraitNumeric))

### SetLightTraitNumeric

Sets a number of a lamp, with the numbers of GetLightTraitNumeric, and returns it.

- **Name:** `setLightTraitNumeric` in Luau, `set_light_trait_numeric` in Python, Ruby and Rust
- **Parameters:**
  - `light`: `form`, a lamp (`light`)
  - `traitID` (`trait_id` in Python, Ruby and Rust): `int`
  - `newValue` (`new_value` in Python, Ruby and Rust): `float`
- **Returns:** `float`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetLightTraitNumeric))

### SetRadius

Sets the radius of a lamp: of the given one, or of the reference the function is called on, which then has one of its own.

- **Name:** `setRadius` in Luau, `set_radius` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `light` is given
- **Parameters:**
  - `radius`: `float`
  - `light`: `form`, a lamp (`light`). It may be left out
- **Returns:** `nothing`
- **Permission:** `light.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetRadius))

### SetRegionWeatherOverride

Gives the weathers of a region the mark that they override, or takes it away with 0.

- **Name:** `setRegionWeatherOverride` in Luau, `set_region_weather_override` in Python, Ruby and Rust
- **Parameters:**
  - `region`: `form`, a region of a worldspace (`region`)
  - `flag`: `int`
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=SetRegionWeatherOverride))

### SetRegionWeatherPriority

Changes the priority of the weathers of a region.

- **Name:** `setRegionWeatherPriority` in Luau, `set_region_weather_priority` in Python, Ruby and Rust
- **Parameters:**
  - `region`: `form`, a region of a worldspace (`region`)
  - `priority`: `int`
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=SetRegionWeatherPriority))

### SetWeather

Lets this weather come where the script asks.

- **Name:** `setWeather` in Luau, `set_weather` in Python, Ruby and Rust
- **Parameters:**
  - `weather`: `form`, a weather (`weather`)
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=RefreshCurrentClimate))

### SetWeatherImageSpaceMod

Gives a weather another modifier of the image space at a time of the day, or none, and returns it.

- **Name:** `setWeatherImageSpaceMod` in Luau, `set_weather_image_space_mod` in Python, Ruby and Rust
- **Parameters:**
  - `weather`: `form`, a weather (`weather`)
  - `timeID` (`time_id` in Python, Ruby and Rust): `int`
  - `newImageSpaceMod` (`new_image_space_mod` in Python, Ruby and Rust): `form`, a modifier of the image space (`image_space_modifier`). It may be left out
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetWeatherImageSpaceMod))

### SetWeatherPrecipitationModel

Gives a weather another model of what falls.

- **Name:** `setWeatherPrecipitationModel` in Luau, `set_weather_precipitation_model` in Python, Ruby and Rust
- **Parameters:**
  - `weather`: `form`, a weather (`weather`)
  - `modelPath` (`model_path` in Python, Ruby and Rust): `text`
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetWeatherPrecipitationModel))

### SetWeatherRGBColor

Changes a colour of a weather, by the numbers of `GetWeatherRGBColor`, and returns the colour.

- **Name:** `setWeatherRGBColor` in Luau, `set_weather_rgb_color` in Python, Ruby and Rust
- **Parameters:**
  - `weather`: `form`, a weather (`weather`)
  - `typeID` (`type_id` in Python, Ruby and Rust): `int`
  - `timeID` (`time_id` in Python, Ruby and Rust): `int`
  - `newColor` (`new_color` in Python, Ruby and Rust): `int`
  - `cloudLayer` (`cloud_layer` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetWeatherRGBColor))

### SetWeatherTexture

Gives a layer of clouds of a weather another picture. While that weather is on, it shows only after the weather was loaded again.

- **Name:** `setWeatherTexture` in Luau, `set_weather_texture` in Python, Ruby and Rust
- **Parameters:**
  - `weather`: `form`, a weather (`weather`)
  - `layerIndex` (`layer_index` in Python, Ruby and Rust): `int`
  - `texturePath` (`texture_path` in Python, Ruby and Rust): `text`
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetWeatherTexture))

### SetWeatherTraitNumeric

Changes a number of a weather, by the traits of `GetWeatherTraitNumeric`, and returns the value.

- **Name:** `setWeatherTraitNumeric` in Luau, `set_weather_trait_numeric` in Python, Ruby and Rust
- **Parameters:**
  - `weather`: `form`, a weather (`weather`)
  - `traitID` (`trait_id` in Python, Ruby and Rust): `int`
  - `newValue` (`new_value` in Python, Ruby and Rust): `float`
- **Returns:** `float`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetWeatherTraitNumeric))

### SetWeatherTransitionTimeOverride

Sets how many real seconds a change from one weather to another takes, for every weather. With 0 or without a number each weather says it itself again.

- **Name:** `setWeatherTransitionTimeOverride` in Luau, `set_weather_transition_time_override` in Python, Ruby and Rust
- **Parameters:**
  - `transTime` (`trans_time` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetWeatherTransitionTimeOverride))

### SetWindDirection

Lets the wind blow to there, in the degrees of `GetWindDirection`.

- **Name:** `setWindDirection` in Luau, `set_wind_direction` in Python, Ruby and Rust
- **Parameters:**
  - `windAngle` (`wind_angle` in Python, Ruby and Rust): `float`
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetWindDirection))

### SwapTexture

Not described yet: known from the calls in the scripts of the games.

- **Name:** `swapTexture` in Luau, `swap_texture` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `text_1` (`text1` in Luau): `text`
  - `text_2` (`text2` in Luau): `text`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=DrawGraphicsToDDSTextureAndSave))

### TriggerLightningFX

Makes one flash of lightning with its thunder. It works only while the player is outside and it rains.

- **Name:** `triggerLightningFX` in Luau, `trigger_lightning_fx` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=TriggerLightningFX))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`ActivateAnim`](https://geckwiki.com/index.php?title=ActivateAnim): kNVSE
- [`AddAnimTextKey`](https://geckwiki.com/index.php?title=AddAnimTextKey): kNVSE
- [`AllowAttack`](https://geckwiki.com/index.php?title=AllowAttack): kNVSE
- [`BlendToAnim`](https://geckwiki.com/index.php?title=BlendToAnim): kNVSE
- [`BlendToAnimFromPose`](https://geckwiki.com/index.php?title=BlendToAnimFromPose): kNVSE
- `CanHaveFlames`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`con_SetCameraFOV`](https://fose.silverlock.org/fose_command_doc.html): FOSE
- [`CopyAnimationsToForm`](https://geckwiki.com/index.php?title=CopyAnimationsToForm): kNVSE
- [`CrossFadeAnims`](https://geckwiki.com/index.php?title=CrossFadeAnims): kNVSE
- [`DeactivateAnim`](https://geckwiki.com/index.php?title=DeactivateAnim): kNVSE
- [`ForceHitStaggerReaction`](https://geckwiki.com/index.php?title=ForceHitStaggerReaction): ShowOff xNVSE
- [`ForceRecoilAnim`](https://geckwiki.com/index.php?title=ForceRecoilAnim): ShowOff xNVSE
- [`GetActiveAnims`](https://geckwiki.com/index.php?title=GetActiveAnims): kNVSE
- [`GetActiveIMODs`](https://geckwiki.com/index.php?title=GetActiveIMODs): JIP LN NVSE
- [`GetAimZoomFirstPersonOnly`](https://geckwiki.com/index.php?title=GetAimZoomFirstPersonOnly): itr-nvse
- [`GetAnimationAttributes`](https://geckwiki.com/index.php?title=GetAnimationAttributes): kNVSE
- [`GetAnimationsByAnimGroup`](https://geckwiki.com/index.php?title=GetAnimationsByAnimGroup): kNVSE
- [`GetAnimCurrentTime`](https://geckwiki.com/index.php?title=GetAnimCurrentTime): kNVSE
- [`GetCalculatedAngleXForTFCCamera`](https://geckwiki.com/index.php?title=GetCalculatedAngleXForTFCCamera): SUP NVSE
- [`GetCalculatedAngleZForTFCCamera`](https://geckwiki.com/index.php?title=GetCalculatedAngleZForTFCCamera): SUP NVSE
- [`GetCrosshairWater`](https://geckwiki.com/index.php?title=GetCrosshairWater): JIP LN NVSE
- [`GetCurrentSkyColor`](https://geckwiki.com/index.php?title=GetCurrentSkyColor): JohnnyGuitar NVSE
- `GetCurrentWeatherPercent`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetGlobalAnimTime`](https://geckwiki.com/index.php?title=GetGlobalAnimTime): kNVSE
- [`GetGrassModel`](https://geckwiki.com/index.php?title=GetGrassModel): JIP LN NVSE
- [`GetGrassTraitNumeric`](https://geckwiki.com/index.php?title=GetGrassTraitNumeric): JIP LN NVSE
- `GetIdleDoneOnce`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetImageSpaceModTrait`](https://geckwiki.com/index.php?title=GetImageSpaceModTrait): JIP LN NVSE, ButcherPete FOSE
- [`GetImageSpaceTrait`](https://geckwiki.com/index.php?title=GetImageSpaceTrait): JIP LN NVSE, ButcherPete FOSE
- [`GetIMODAnimatable`](https://geckwiki.com/index.php?title=GetIMODAnimatable): JohnnyGuitar NVSE
- [`GetLandTextureNthGrass`](https://geckwiki.com/index.php?title=GetLandTextureNthGrass): JIP LN NVSE
- [`GetLandTextureNumGrasses`](https://geckwiki.com/index.php?title=GetLandTextureNumGrasses): JIP LN NVSE
- [`GetLandTextureTextureSet`](https://geckwiki.com/index.php?title=GetLandTextureTextureSet): JIP LN NVSE
- [`GetLandTextureTraitNumeric`](https://geckwiki.com/index.php?title=GetLandTextureTraitNumeric): JIP LN NVSE
- [`GetLandTextureUnderFeet`](https://geckwiki.com/index.php?title=GetLandTextureUnderFeet): JohnnyGuitar NVSE
- [`GetMoonAngle`](https://geckwiki.com/index.php?title=GetMoonAngle): Vheyes-nvse
- [`GetMoonDoomState`](https://geckwiki.com/index.php?title=GetMoonDoomState): Vheyes-nvse
- [`GetPlayingAnimBySequenceType`](https://geckwiki.com/index.php?title=GetPlayingAnimBySequenceType): kNVSE
- [`GetPlayingAnimSequencePaths`](https://geckwiki.com/index.php?title=GetPlayingAnimSequencePaths): kNVSE
- [`GetRegionWeathers`](https://geckwiki.com/index.php?title=GetRegionWeathers): JohnnyGuitar NVSE
- [`GetSequenceAnimGroup`](https://geckwiki.com/index.php?title=GetSequenceAnimGroup): JohnnyGuitar NVSE, Command Extender
- [`GetTextureFormat`](https://geckwiki.com/index.php?title=GetTextureFormat): JohnnyGuitar NVSE
- [`GetTextureHeight`](https://geckwiki.com/index.php?title=GetTextureHeight): JohnnyGuitar NVSE
- [`GetTextureMipMapCount`](https://geckwiki.com/index.php?title=GetTextureMipMapCount): JohnnyGuitar NVSE
- [`GetTextureSetFlag`](https://geckwiki.com/index.php?title=GetTextureSetFlag): JIP LN NVSE
- [`GetTextureSetTexture`](https://geckwiki.com/index.php?title=GetTextureSetTexture): JIP LN NVSE
- [`GetTextureSetTraitNumeric`](https://geckwiki.com/index.php?title=GetTextureSetTraitNumeric): JIP LN NVSE
- [`GetTextureWidth`](https://geckwiki.com/index.php?title=GetTextureWidth): JohnnyGuitar NVSE
- [`GetTFCAngle`](https://geckwiki.com/index.php?title=GetTFCAngle): SUP NVSE
- [`GetTFCAngleEx`](https://geckwiki.com/index.php?title=GetTFCAngleEx): SUP NVSE
- [`GetTFCPos`](https://geckwiki.com/index.php?title=GetTFCPos): SUP NVSE
- [`GetTFCPosEx`](https://geckwiki.com/index.php?title=GetTFCPosEx): SUP NVSE
- [`GetTFCRot`](https://geckwiki.com/index.php?title=GetTFCRot): SUP NVSE
- [`GetTFCRotEx`](https://geckwiki.com/index.php?title=GetTFCRotEx): SUP NVSE
- [`GetWaterFormEffect`](https://geckwiki.com/index.php?title=GetWaterFormEffect): JIP LN NVSE
- [`GetWaterNoiseTexture`](https://geckwiki.com/index.php?title=GetWaterNoiseTexture): JIP LN NVSE
- [`GetWaterSound`](https://geckwiki.com/index.php?title=GetWaterSound): JIP LN NVSE
- [`GetWaterTrait`](https://geckwiki.com/index.php?title=GetWaterTrait): JIP LN NVSE
- `GetWindSpeed`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetWorldspaceWaterType`](https://geckwiki.com/index.php?title=GetWorldspaceWaterType): JIP LN NVSE
- `HasFlames`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`IsAnimPlayingAlt`](https://geckwiki.com/index.php?title=IsAnimPlayingAlt): kNVSE
- [`IsAnimSequencePlaying`](https://geckwiki.com/index.php?title=IsAnimSequencePlaying): kNVSE
- `IsCloudy`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `IsLastIdlePlayed`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `IsPleasant`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `IsSnowing`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`LandTextureAddGrass`](https://geckwiki.com/index.php?title=LandTextureAddGrass): JIP LN NVSE
- [`LandTextureRemoveGrass`](https://geckwiki.com/index.php?title=LandTextureRemoveGrass): JIP LN NVSE
- [`PlayAnimationPath`](https://geckwiki.com/index.php?title=PlayAnimationPath): kNVSE
- [`PlayAnimSequence`](https://geckwiki.com/index.php?title=PlayAnimSequence): JIP LN NVSE
- [`RefreshIdle`](https://geckwiki.com/index.php?title=RefreshIdle): JohnnyGuitar NVSE, ButcherPete FOSE
- [`SetActorAnimationPath`](https://geckwiki.com/index.php?title=SetActorAnimationPath): kNVSE
- [`SetAimZoomFirstPersonOnly`](https://geckwiki.com/index.php?title=SetAimZoomFirstPersonOnly): itr-nvse
- [`SetAnimAdditive`](https://geckwiki.com/index.php?title=SetAnimAdditive): kNVSE
- [`SetAnimCurrentTime`](https://geckwiki.com/index.php?title=SetAnimCurrentTime): kNVSE
- [`SetAnimTextKeys`](https://geckwiki.com/index.php?title=SetAnimTextKeys): kNVSE
- [`SetAnimWeight`](https://geckwiki.com/index.php?title=SetAnimWeight): kNVSE
- [`SetCameraAngle`](https://geckwiki.com/index.php?title=SetCameraAngle): itr-nvse
- [`SetDialogueCameraAngle`](https://geckwiki.com/index.php?title=SetDialogueCameraAngle): itr-nvse
- [`SetDialogueCameraDolly`](https://geckwiki.com/index.php?title=SetDialogueCameraDolly): itr-nvse
- [`SetDialogueCameraEnabled`](https://geckwiki.com/index.php?title=SetDialogueCameraEnabled): itr-nvse
- [`SetDialogueCameraFixedAngle`](https://geckwiki.com/index.php?title=SetDialogueCameraFixedAngle): itr-nvse
- [`SetDialogueCameraMode`](https://geckwiki.com/index.php?title=SetDialogueCameraMode): itr-nvse
- [`SetDialogueCameraShake`](https://geckwiki.com/index.php?title=SetDialogueCameraShake): itr-nvse
- [`SetGlobalAnimTime`](https://geckwiki.com/index.php?title=SetGlobalAnimTime): kNVSE
- [`SetGrassModel`](https://geckwiki.com/index.php?title=SetGrassModel): JIP LN NVSE
- [`SetGrassTraitNumeric`](https://geckwiki.com/index.php?title=SetGrassTraitNumeric): JIP LN NVSE
- [`SetImageSpaceModTrait`](https://geckwiki.com/index.php?title=SetImageSpaceModTrait): JIP LN NVSE, ButcherPete FOSE
- [`SetImageSpaceTrait`](https://geckwiki.com/index.php?title=SetImageSpaceTrait): JIP LN NVSE, ButcherPete FOSE
- [`SetIMODAnimatable`](https://geckwiki.com/index.php?title=SetIMODAnimatable): JohnnyGuitar NVSE
- [`SetLandTextureTextureSet`](https://geckwiki.com/index.php?title=SetLandTextureTextureSet): JIP LN NVSE, ButcherPete FOSE
- [`SetLandTextureTraitNumeric`](https://geckwiki.com/index.php?title=SetLandTextureTraitNumeric): JIP LN NVSE
- [`SetMoonDoom`](https://geckwiki.com/index.php?title=SetMoonDoom): Vheyes-nvse
- [`SetMoonDoomSet`](https://geckwiki.com/index.php?title=SetMoonDoomSet): Vheyes-nvse
- [`SetMoonFade`](https://geckwiki.com/index.php?title=SetMoonFade): Vheyes-nvse
- [`SetMoonFull`](https://geckwiki.com/index.php?title=SetMoonFull): Vheyes-nvse
- [`SetMoonGrowth`](https://geckwiki.com/index.php?title=SetMoonGrowth): Vheyes-nvse
- [`SetMoonScale`](https://geckwiki.com/index.php?title=SetMoonScale): Vheyes-nvse
- [`SetMoonShadowMult`](https://geckwiki.com/index.php?title=SetMoonShadowMult): Vheyes-nvse
- [`SetTextureSetFlag`](https://geckwiki.com/index.php?title=SetTextureSetFlag): JIP LN NVSE
- [`SetTextureSetTexture`](https://geckwiki.com/index.php?title=SetTextureSetTexture): JIP LN NVSE, ButcherPete FOSE
- [`SetTextureSetTraitNumeric`](https://geckwiki.com/index.php?title=SetTextureSetTraitNumeric): JIP LN NVSE
- [`SetTFCAngle`](https://geckwiki.com/index.php?title=SetTFCAngle): SUP NVSE
- [`SetTFCAngleEx`](https://geckwiki.com/index.php?title=SetTFCAngleEx): SUP NVSE
- [`SetTFCPos`](https://geckwiki.com/index.php?title=SetTFCPos): SUP NVSE
- [`SetTFCPosEx`](https://geckwiki.com/index.php?title=SetTFCPosEx): SUP NVSE
- [`SetTFCRot`](https://geckwiki.com/index.php?title=SetTFCRot): SUP NVSE
- [`SetTFCRotEx`](https://geckwiki.com/index.php?title=SetTFCRotEx): SUP NVSE
- [`SetWaterFormEffect`](https://geckwiki.com/index.php?title=SetWaterFormEffect): JIP LN NVSE
- [`SetWaterNoiseTexture`](https://geckwiki.com/index.php?title=SetWaterNoiseTexture): JIP LN NVSE
- [`SetWaterSound`](https://geckwiki.com/index.php?title=SetWaterSound): JIP LN NVSE
- [`SetWaterTrait`](https://geckwiki.com/index.php?title=SetWaterTrait): JIP LN NVSE
- [`SetWeaponAnimationPath`](https://geckwiki.com/index.php?title=SetWeaponAnimationPath): kNVSE
- [`SetWorldspaceWaterType`](https://geckwiki.com/index.php?title=SetWorldspaceWaterType): JIP LN NVSE
