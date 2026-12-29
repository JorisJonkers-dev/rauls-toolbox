# Sound, music, radio

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### PlayMusic

Plays a music type.

- **Name:** `playMusic` in Luau, `play_music` in Python, Ruby and Rust
- **Parameters:**
  - `musicName` (`music_name` in Python, Ruby and Rust): `form`, a type of music (`music_type`)
- **Returns:** `nothing`
- **Permission:** `sound.run`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=PlayMusic))

### PlaySound

Not described yet: known from the calls in the scripts of the games.

- **Name:** `playSound` in Luau, `play_sound` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number`: `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=StopSound))

### PlaySound3D

Not described yet: known from the calls in the scripts of the games.

- **Name:** `playSound3D` in Luau, `play_sound3d` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=StopSound))

### SetNPCRadio

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setNPCRadio` in Luau, `set_npc_radio` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=IsRadioRef))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`AudioMarkerGetController`](https://geckwiki.com/index.php?title=AudioMarkerGetController): JohnnyGuitar NVSE
- [`AudioMarkerGetCurrent`](https://geckwiki.com/index.php?title=AudioMarkerGetCurrent): JohnnyGuitar NVSE
- [`AudioMarkerGetProperty`](https://geckwiki.com/index.php?title=AudioMarkerGetProperty): JohnnyGuitar NVSE
- [`AudioMarkerSetController`](https://geckwiki.com/index.php?title=AudioMarkerSetController): JohnnyGuitar NVSE
- [`AudioMarkerSetProperty`](https://geckwiki.com/index.php?title=AudioMarkerSetProperty): JohnnyGuitar NVSE
- [`ChangeRadioTrack`](https://geckwiki.com/index.php?title=ChangeRadioTrack): itr-nvse
- [`ClearRadioQueue`](https://geckwiki.com/index.php?title=ClearRadioQueue): itr-nvse
- [`GetAllGameRadios`](https://geckwiki.com/index.php?title=GetAllGameRadios): JohnnyGuitar NVSE
- [`GetAvailableRadios`](https://geckwiki.com/index.php?title=GetAvailableRadios): JohnnyGuitar NVSE
- [`GetContainerSound`](https://geckwiki.com/index.php?title=GetContainerSound): JohnnyGuitar NVSE
- [`GetGameVolume`](https://geckwiki.com/index.php?title=GetGameVolume): JIP LN NVSE, ButcherPete FOSE
- [`GetIngestibleConsumeSound`](https://geckwiki.com/index.php?title=GetIngestibleConsumeSound): ShowOff xNVSE
- [`GetMediaSetTraitNumeric`](https://geckwiki.com/index.php?title=GetMediaSetTraitNumeric): JohnnyGuitar NVSE
- [`GetMediaSetTraitSound`](https://geckwiki.com/index.php?title=GetMediaSetTraitSound): JohnnyGuitar NVSE
- [`GetMediaSetTraitString`](https://geckwiki.com/index.php?title=GetMediaSetTraitString): JohnnyGuitar NVSE
- [`GetMusicTypeDB`](https://geckwiki.com/index.php?title=GetMusicTypeDB): JohnnyGuitar NVSE
- [`GetMusicTypePath`](https://geckwiki.com/index.php?title=GetMusicTypePath): JohnnyGuitar NVSE
- [`GetPickupSound`](https://geckwiki.com/index.php?title=GetPickupSound): JIP LN NVSE
- [`GetPlayingRadioText`](https://geckwiki.com/index.php?title=GetPlayingRadioText): itr-nvse
- [`GetPlayingRadioTrack`](https://geckwiki.com/index.php?title=GetPlayingRadioTrack): itr-nvse
- [`GetPlayingRadioTrackFileName`](https://geckwiki.com/index.php?title=GetPlayingRadioTrackFileName): itr-nvse
- [`GetPutdownSound`](https://geckwiki.com/index.php?title=GetPutdownSound): JIP LN NVSE
- [`GetRadioBroadcastType`](https://geckwiki.com/index.php?title=GetRadioBroadcastType): JIP LN NVSE, ButcherPete FOSE
- [`GetRadioPosRef`](https://geckwiki.com/index.php?title=GetRadioPosRef): JIP LN NVSE, ButcherPete FOSE
- [`GetRadioQueueSize`](https://geckwiki.com/index.php?title=GetRadioQueueSize): itr-nvse
- [`GetRadioRadius`](https://geckwiki.com/index.php?title=GetRadioRadius): JIP LN NVSE, ButcherPete FOSE
- [`GetRadioStatic`](https://geckwiki.com/index.php?title=GetRadioStatic): JIP LN NVSE, ButcherPete FOSE
- [`GetSoundFlag`](https://geckwiki.com/index.php?title=GetSoundFlag): JIP LN NVSE
- [`GetSoundPlayers`](https://geckwiki.com/index.php?title=GetSoundPlayers): JIP LN NVSE
- [`GetSoundSourceFile`](https://geckwiki.com/index.php?title=GetSoundSourceFile): JIP LN NVSE
- [`GetSoundTraitNumeric`](https://geckwiki.com/index.php?title=GetSoundTraitNumeric): JIP LN NVSE
- [`IsCombatMusicEnabled`](https://geckwiki.com/index.php?title=IsCombatMusicEnabled): JohnnyGuitar NVSE, ButcherPete FOSE
- [`IsMusicPlaying`](https://geckwiki.com/index.php?title=IsMusicPlaying): JIP LN NVSE
- [`IsRadioPlaying`](https://geckwiki.com/index.php?title=IsRadioPlaying): itr-nvse
- [`IsRadioRef`](https://geckwiki.com/index.php?title=IsRadioRef): JIP LN NVSE, ButcherPete FOSE
- [`IsRadioRefPlaying`](https://geckwiki.com/index.php?title=IsRadioRefPlaying): JohnnyGuitar NVSE
- [`IsSoundPlaying`](https://geckwiki.com/index.php?title=IsSoundPlaying): JIP LN NVSE, ButcherPete FOSE
- [`IsSoundPlayingFromPath`](https://geckwiki.com/index.php?title=IsSoundPlayingFromPath): JohnnyGuitar NVSE
- [`PlayRadioFile`](https://geckwiki.com/index.php?title=PlayRadioFile): itr-nvse
- [`PlaySound3DFromPath`](https://geckwiki.com/index.php?title=PlaySound3DFromPath): JohnnyGuitar NVSE
- [`PlaySound3DNode`](https://geckwiki.com/index.php?title=PlaySound3DNode): JIP LN NVSE
- [`PlaySoundFade`](https://geckwiki.com/index.php?title=PlaySoundFade): JohnnyGuitar NVSE, ButcherPete FOSE
- [`PlaySoundFile`](https://geckwiki.com/index.php?title=PlaySoundFile): JohnnyGuitar NVSE
- [`PlaySoundFromPath`](https://geckwiki.com/index.php?title=PlaySoundFromPath): JohnnyGuitar NVSE
- [`QueueRadioTrack`](https://geckwiki.com/index.php?title=QueueRadioTrack): itr-nvse
- [`SetContainerSound`](https://geckwiki.com/index.php?title=SetContainerSound): JohnnyGuitar NVSE
- [`SetExplosionSound`](https://geckwiki.com/index.php?title=SetExplosionSound): JohnnyGuitar NVSE
- [`SetGameVolume`](https://geckwiki.com/index.php?title=SetGameVolume): JIP LN NVSE, ButcherPete FOSE
- [`SetIngestibleConsumeSound`](https://geckwiki.com/index.php?title=SetIngestibleConsumeSound): ShowOff xNVSE
- [`SetMediaSetTraitNumeric`](https://geckwiki.com/index.php?title=SetMediaSetTraitNumeric): JohnnyGuitar NVSE
- [`SetMediaSetTraitSound`](https://geckwiki.com/index.php?title=SetMediaSetTraitSound): JohnnyGuitar NVSE
- [`SetMediaSetTraitString`](https://geckwiki.com/index.php?title=SetMediaSetTraitString): JohnnyGuitar NVSE
- [`SetMusicState`](https://geckwiki.com/index.php?title=SetMusicState): JIP LN NVSE
- [`SetMusicTypeDB`](https://geckwiki.com/index.php?title=SetMusicTypeDB): JohnnyGuitar NVSE
- [`SetPickupSound`](https://geckwiki.com/index.php?title=SetPickupSound): JIP LN NVSE
- [`SetProjectileSound`](https://geckwiki.com/index.php?title=SetProjectileSound): JohnnyGuitar NVSE
- [`SetPutdownSound`](https://geckwiki.com/index.php?title=SetPutdownSound): JIP LN NVSE
- [`SetRadioBroadcastType`](https://geckwiki.com/index.php?title=SetRadioBroadcastType): JIP LN NVSE, ButcherPete FOSE
- [`SetRadioPosRef`](https://geckwiki.com/index.php?title=SetRadioPosRef): JIP LN NVSE, ButcherPete FOSE
- [`SetRadioQueueLoop`](https://geckwiki.com/index.php?title=SetRadioQueueLoop): itr-nvse
- [`SetRadioRadius`](https://geckwiki.com/index.php?title=SetRadioRadius): JIP LN NVSE, ButcherPete FOSE
- [`SetRadioStatic`](https://geckwiki.com/index.php?title=SetRadioStatic): JIP LN NVSE, ButcherPete FOSE
- [`SetSoundFlag`](https://geckwiki.com/index.php?title=SetSoundFlag): JIP LN NVSE
- [`SetSoundSourceFile`](https://geckwiki.com/index.php?title=SetSoundSourceFile): JIP LN NVSE
- [`SetSoundTraitNumeric`](https://geckwiki.com/index.php?title=SetSoundTraitNumeric): JIP LN NVSE
- [`SetUIUpdateSound`](https://geckwiki.com/index.php?title=SetUIUpdateSound): JohnnyGuitar NVSE
- [`StopSound`](https://geckwiki.com/index.php?title=StopSound): JIP LN NVSE, ButcherPete FOSE
- [`StopSound3DFromPath`](https://geckwiki.com/index.php?title=StopSound3DFromPath): JohnnyGuitar NVSE
- [`StopSoundAlt`](https://geckwiki.com/index.php?title=StopSoundAlt): JohnnyGuitar NVSE, ButcherPete FOSE
- [`StopSoundFromPath`](https://geckwiki.com/index.php?title=StopSoundFromPath): JohnnyGuitar NVSE
- [`ToggleCombatMusic`](https://geckwiki.com/index.php?title=ToggleCombatMusic): JohnnyGuitar NVSE, ButcherPete FOSE
- [`TuneRadioRef`](https://geckwiki.com/index.php?title=TuneRadioRef): JohnnyGuitar NVSE
