# Weapons, armour, ammunition, projectiles

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### FireWeapon

Not described yet: known from the calls in the scripts of the games.

- **Name:** `fireWeapon` in Luau, `fire_weapon` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ForceFireWeapon))

### GetArmorDT

Returns the damage threshold of an armour: of the given base form, or of the reference the function is called on.

- **Name:** `getArmorDT` in Luau, `get_armor_dt` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `Armor` is given
- **Parameters:**
  - `Armor` (`armor` in every language): `form`, a piece of armour (`armour`). It may be left out
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetArmorDT))

### GetArmorRating

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getArmorRating` in Luau, `get_armor_rating` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetAttackDamage

Returns the attack damage of a weapon, a creature or a water type: of the given base form, or of the reference the function is called on.

- **Name:** `getAttackDamage` in Luau, `get_attack_damage` in Python, Ruby and Rust
- **Other old names:** `GetDamage`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `BaseForm` is given
- **Parameters:**
  - `BaseForm` (`baseForm` in Luau, `base_form` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetAttackDamage))

### GetDestroyed

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getDestroyed` in Luau, `get_destroyed` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetDestructionStage

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getDestructionStage` in Luau, `get_destruction_stage` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetDestructionDataNumStages))

### GetWeaponAnimType

Called on an actor. Returns the number of the animation type of the weapon the actor holds.

- **Name:** `getWeaponAnimType` in Luau, `get_weapon_anim_type` in Python, Ruby and Rust
- **Called on:** somebody in the world (`actor`)
- **Parameters:** none
- **Returns:** `int`
- **Permission:** `actors.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetWeaponAnimType))

### GetWeaponClipRounds

Returns the clip size of a weapon: of the given base form, or of the reference the function is called on.

- **Name:** `getWeaponClipRounds` in Luau, `get_weapon_clip_rounds` in Python, Ruby and Rust
- **Other old names:** `GetClipSize`
- **Called on:** a weapon (`weapon`), or on nothing when `weapon` is given
- **Parameters:**
  - `weapon`: `form`, a weapon (`weapon`). It may be left out
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetWeaponClipRounds))

### GetWeaponHealthPerc

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getWeaponHealthPerc` in Luau, `get_weapon_health_perc` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetWeaponSkill

Returns the skill a weapon uses, as the code of an actor value: for the given base form, or for the reference the function is called on.

- **Name:** `getWeaponSkill` in Luau, `get_weapon_skill` in Python, Ruby and Rust
- **Called on:** a weapon (`weapon`), or on nothing when `weapon` is given
- **Parameters:**
  - `weapon`: `form`, a weapon (`weapon`). It may be left out
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetWeaponSkill))

### GetWeaponType

Returns the type of a weapon as a number: of the given base form, or of the reference the function is called on.

- **Name:** `getWeaponType` in Luau, `get_weapon_type` in Python, Ruby and Rust
- **Other old names:** `GetWeapType`
- **Called on:** a weapon (`weapon`), or on nothing when `weapon` is given
- **Parameters:**
  - `weapon`: `form`, a weapon (`weapon`). It may be left out
- **Returns:** `int`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetWeaponType))

### IsWeaponInList

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isWeaponInList` in Luau, `is_weapon_in_list` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=RemoveFormFromFormList))

### SetAttackDamage

Sets the attack damage of a weapon, a creature or a water type: of the given base form, or of the reference the function is called on.

- **Name:** `setAttackDamage` in Luau, `set_attack_damage` in Python, Ruby and Rust
- **Other old names:** `SetDamage`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `BaseForm` is given
- **Parameters:**
  - `damage`: `int`
  - `BaseForm` (`baseForm` in Luau, `base_form` in Python, Ruby and Rust): `form`. It may be left out
- **Returns:** `nothing`
- **Permission:** `forms.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetAttackDamage))

### SetWeaponClipRounds

Sets the clip size of a weapon: of the given base form, or of the reference the function is called on.

- **Name:** `setWeaponClipRounds` in Luau, `set_weapon_clip_rounds` in Python, Ruby and Rust
- **Other old names:** `SetClipSize`
- **Called on:** a weapon (`weapon`), or on nothing when `weapon` is given
- **Parameters:**
  - `clipRounds` (`clip_rounds` in Python, Ruby and Rust): `int`
  - `weapon`: `form`, a weapon (`weapon`). It may be left out
- **Returns:** `nothing`
- **Permission:** `forms.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetWeaponClipRounds))

### TriggerHitShader

Not described yet: known from the calls in the scripts of the games.

- **Name:** `triggerHitShader` in Luau, `trigger_hit_shader` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `float`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetCameraShake))

### UseWeapon

Not described yet: known from the calls in the scripts of the games.

- **Name:** `useWeapon` in Luau, `use_weapon` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`
  - `form_2` (`form2` in Luau): `form`
  - `form_3` (`form3` in Luau): `form`
  - `number_1` (`number1` in Luau): `int`
  - `number_2` (`number2` in Luau): `int`. It may be left out
  - `number_3` (`number3` in Luau): `int`. It may be left out
  - `number_4` (`number4` in Luau): `int`. It may be left out
  - `number_5` (`number5` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=FireWeaponEx))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`AddAmmoEffect`](https://geckwiki.com/index.php?title=AddAmmoEffect): JIP LN NVSE
- [`AddDestructionStage`](https://geckwiki.com/index.php?title=AddDestructionStage): JIP LN NVSE
- [`ApplyAmmoEffects`](https://geckwiki.com/index.php?title=ApplyAmmoEffects): 1111 NVSE
- [`ApplyWeaponPoison`](https://geckwiki.com/index.php?title=ApplyWeaponPoison): JohnnyGuitar NVSE
- [`AttachMod`](https://geckwiki.com/index.php?title=AttachMod): ppNVSE
- [`ClearArmorAltTexture`](https://geckwiki.com/index.php?title=ClearArmorAltTexture): JohnnyGuitar NVSE
- [`ClearWeaponAltTexture`](https://geckwiki.com/index.php?title=ClearWeaponAltTexture): JohnnyGuitar NVSE
- [`ClearWeaponEmissiveColor`](https://geckwiki.com/index.php?title=ClearWeaponEmissiveColor): itr-nvse
- [`ClearWeaponScopeUIModel`](https://geckwiki.com/index.php?title=ClearWeaponScopeUIModel): JohnnyGuitar NVSE
- [`DeleteWeapAdditionalVectorValue`](https://geckwiki.com/index.php?title=DeleteWeapAdditionalVectorValue): 1111 NVSE
- [`EjectCasing`](https://geckwiki.com/index.php?title=EjectCasing): JohnnyGuitar NVSE
- [`FindWeaponAmmo`](https://geckwiki.com/index.php?title=FindWeaponAmmo): ppNVSE
- [`GetActorTotalArmorDR`](https://geckwiki.com/index.php?title=GetActorTotalArmorDR): 1111 NVSE
- [`GetActorTotalArmorDT`](https://geckwiki.com/index.php?title=GetActorTotalArmorDT): 1111 NVSE
- [`GetAkimboWeaponsAlt`](https://geckwiki.com/index.php?title=GetAkimboWeaponsAlt): ppNVSE
- [`GetAllAttachedMods`](https://geckwiki.com/index.php?title=GetAllAttachedMods): ppNVSE
- [`GetAllSlotMods`](https://geckwiki.com/index.php?title=GetAllSlotMods): ppNVSE
- [`GetAltTexturesEx`](https://geckwiki.com/index.php?title=GetAltTexturesEx): JohnnyGuitar NVSE
- [`GetAmmoCasing`](https://geckwiki.com/index.php?title=GetAmmoCasing): xNVSE
- [`GetAmmoConsumedPercent`](https://geckwiki.com/index.php?title=GetAmmoConsumedPercent): xNVSE
- [`GetAmmoEffectTraitNumeric`](https://geckwiki.com/index.php?title=GetAmmoEffectTraitNumeric): JIP LN NVSE
- [`GetAmmoProjectile`](https://geckwiki.com/index.php?title=GetAmmoProjectile): JIP LN NVSE
- [`GetAmmoTraitNumeric`](https://geckwiki.com/index.php?title=GetAmmoTraitNumeric): JIP LN NVSE
- [`GetArmorAltTextures`](https://geckwiki.com/index.php?title=GetArmorAltTextures): JohnnyGuitar NVSE
- [`GetArmorAR`](https://fose.silverlock.org/fose_command_doc.html): FOSE
- [`GetArmorArmorRatingAlt`](https://geckwiki.com/index.php?title=GetArmorArmorRatingAlt): AnhNVSE
- [`GetArmorAudioTemplate`](https://geckwiki.com/index.php?title=GetArmorAudioTemplate): JIP LN NVSE
- [`GetArmorClass`](https://geckwiki.com/index.php?title=GetArmorClass): JIP LN NVSE
- `GetArmorRatingUpperBody`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetArmorRCT`](https://geckwiki.com/index.php?title=GetArmorRCT): JIP LN NVSE
- [`GetAttachedMod`](https://geckwiki.com/index.php?title=GetAttachedMod): ppNVSE
- [`GetBipedModelList`](https://geckwiki.com/index.php?title=GetBipedModelList): JIP LN NVSE, Command Extender
- [`GetBipedModelPath`](https://geckwiki.com/index.php?title=GetBipedModelPath): xNVSE
- [`GetCalculatedSpread`](https://geckwiki.com/index.php?title=GetCalculatedSpread): JohnnyGuitar NVSE
- [`GetCalculatedSpreadAlt`](https://geckwiki.com/index.php?title=GetCalculatedSpreadAlt): 1111 NVSE
- [`GetCalculatedWeaponDamage`](https://geckwiki.com/index.php?title=GetCalculatedWeaponDamage): JIP LN NVSE
- [`GetCalculatedWeaponDegradation`](https://geckwiki.com/index.php?title=GetCalculatedWeaponDegradation): JIP PP LN NVSE
- [`GetCalculatedWeaponDPS`](https://geckwiki.com/index.php?title=GetCalculatedWeaponDPS): JohnnyGuitar NVSE
- `GetClothingValue`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetCurrentSightingNode`](https://geckwiki.com/index.php?title=GetCurrentSightingNode): ppNVSE
- [`GetDestructionDataHealth`](https://geckwiki.com/index.php?title=GetDestructionDataHealth): JIP LN NVSE, ButcherPete FOSE
- [`GetDestructionDataNumStages`](https://geckwiki.com/index.php?title=GetDestructionDataNumStages): JIP LN NVSE, ButcherPete FOSE
- [`GetDestructionDataTargetable`](https://geckwiki.com/index.php?title=GetDestructionDataTargetable): JIP LN NVSE, ButcherPete FOSE
- [`GetDetonationTimer`](https://geckwiki.com/index.php?title=GetDetonationTimer): JIP LN NVSE
- [`GetEquippedWeaponModFlags`](https://geckwiki.com/index.php?title=GetEquippedWeaponModFlags): xNVSE
- [`GetEquippedWeaponType`](https://geckwiki.com/index.php?title=GetEquippedWeaponType): ShowOff xNVSE
- [`GetExplosionFlag`](https://geckwiki.com/index.php?title=GetExplosionFlag): JIP LN NVSE
- [`GetExplosionHitDamage`](https://geckwiki.com/index.php?title=GetExplosionHitDamage): ShowOff xNVSE
- [`GetExplosionRefRadius`](https://geckwiki.com/index.php?title=GetExplosionRefRadius): ShowOff xNVSE
- [`GetExplosionRefSource`](https://geckwiki.com/index.php?title=GetExplosionRefSource): ShowOff xNVSE
- [`GetExplosionTraitForm`](https://geckwiki.com/index.php?title=GetExplosionTraitForm): JIP LN NVSE
- [`GetExplosionTraitNumeric`](https://geckwiki.com/index.php?title=GetExplosionTraitNumeric): JIP LN NVSE
- [`GetImpactDataModel`](https://geckwiki.com/index.php?title=GetImpactDataModel): JIP LN NVSE
- [`GetImpactDataSet`](https://geckwiki.com/index.php?title=GetImpactDataSet): JIP LN NVSE
- [`GetImpactDataSetForm`](https://geckwiki.com/index.php?title=GetImpactDataSetForm): JIP LN NVSE
- [`GetImpactDataTrait`](https://geckwiki.com/index.php?title=GetImpactDataTrait): JIP LN NVSE
- [`GetMineArmed`](https://geckwiki.com/index.php?title=GetMineArmed): JIP LN NVSE
- [`GetMineArmedEx`](https://geckwiki.com/index.php?title=GetMineArmedEx): JohnnyGuitar NVSE
- [`GetNthAmmoEffect`](https://geckwiki.com/index.php?title=GetNthAmmoEffect): JIP LN NVSE
- [`GetNthDestructionStageDebris`](https://geckwiki.com/index.php?title=GetNthDestructionStageDebris): JIP LN NVSE, ButcherPete FOSE
- [`GetNthDestructionStageExplosion`](https://geckwiki.com/index.php?title=GetNthDestructionStageExplosion): JIP LN NVSE, ButcherPete FOSE
- [`GetNthDestructionStageReplacement`](https://geckwiki.com/index.php?title=GetNthDestructionStageReplacement): JIP LN NVSE
- [`GetNthDestructionStageTrait`](https://geckwiki.com/index.php?title=GetNthDestructionStageTrait): JIP LN NVSE, ButcherPete FOSE
- [`GetNumAmmoEffects`](https://geckwiki.com/index.php?title=GetNumAmmoEffects): JIP LN NVSE
- `GetPlantedExplosive`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetProjectileExplosion`](https://geckwiki.com/index.php?title=GetProjectileExplosion): JIP LN NVSE
- [`GetProjectileFlag`](https://geckwiki.com/index.php?title=GetProjectileFlag): JIP LN NVSE
- [`GetProjectileLight`](https://geckwiki.com/index.php?title=GetProjectileLight): JIP LN NVSE
- [`GetProjectileMuzzleFlash`](https://geckwiki.com/index.php?title=GetProjectileMuzzleFlash): JIP LN NVSE
- [`GetProjectileRefAmmo`](https://geckwiki.com/index.php?title=GetProjectileRefAmmo): 1111 NVSE
- [`GetProjectileRefDamage`](https://geckwiki.com/index.php?title=GetProjectileRefDamage): JIP LN NVSE
- [`GetProjectileRefDistanceTraveled`](https://geckwiki.com/index.php?title=GetProjectileRefDistanceTraveled): JIP LN NVSE
- [`GetProjectileRefImpactMaterial`](https://geckwiki.com/index.php?title=GetProjectileRefImpactMaterial): JIP LN NVSE
- [`GetProjectileRefImpactRef`](https://geckwiki.com/index.php?title=GetProjectileRefImpactRef): JIP LN NVSE
- [`GetProjectileRefIsStuck`](https://geckwiki.com/index.php?title=GetProjectileRefIsStuck): ShowOff xNVSE
- [`GetProjectileRefLifeTime`](https://geckwiki.com/index.php?title=GetProjectileRefLifeTime): JIP LN NVSE
- [`GetProjectileRefSource`](https://geckwiki.com/index.php?title=GetProjectileRefSource): JIP LN NVSE
- [`GetProjectileRefSpeedMult`](https://geckwiki.com/index.php?title=GetProjectileRefSpeedMult): JIP LN NVSE
- [`GetProjectileRefWeapon`](https://geckwiki.com/index.php?title=GetProjectileRefWeapon): JIP LN NVSE
- [`GetProjectileTraitNumeric`](https://geckwiki.com/index.php?title=GetProjectileTraitNumeric): JIP LN NVSE
- [`GetScopeModelPath`](https://geckwiki.com/index.php?title=GetScopeModelPath): xNVSE
- [`GetStaticForm`](https://geckwiki.com/index.php?title=GetStaticForm): ppNVSE
- [`GetStoredAmmoRounds`](https://geckwiki.com/index.php?title=GetStoredAmmoRounds): Vheyes-nvse
- [`GetStoredAmmoType`](https://geckwiki.com/index.php?title=GetStoredAmmoType): Vheyes-nvse
- [`GetWeapAdditionalFlag`](https://geckwiki.com/index.php?title=GetWeapAdditionalFlag): 1111 NVSE
- [`GetWeapAdditionalVectorArray`](https://geckwiki.com/index.php?title=GetWeapAdditionalVectorArray): 1111 NVSE
- [`GetWeapAdditionalVectorValue`](https://geckwiki.com/index.php?title=GetWeapAdditionalVectorValue): 1111 NVSE
- [`GetWeapAdditionalVectorValueScale`](https://geckwiki.com/index.php?title=GetWeapAdditionalVectorValueScale): 1111 NVSE
- [`GetWeapon1stPersonModel`](https://geckwiki.com/index.php?title=GetWeapon1stPersonModel): JohnnyGuitar NVSE
- [`GetWeaponActionPoints`](https://geckwiki.com/index.php?title=GetWeaponActionPoints): xNVSE, FOSE
- [`GetWeaponAimArc`](https://geckwiki.com/index.php?title=GetWeaponAimArc): xNVSE, FOSE
- [`GetWeaponAltTextures`](https://geckwiki.com/index.php?title=GetWeaponAltTextures): JohnnyGuitar NVSE
- [`GetWeaponAmmoUse`](https://geckwiki.com/index.php?title=GetWeaponAmmoUse): xNVSE, FOSE
- [`GetWeaponAnimAttackMult`](https://geckwiki.com/index.php?title=GetWeaponAnimAttackMult): xNVSE, FOSE
- [`GetWeaponAnimJamTime`](https://geckwiki.com/index.php?title=GetWeaponAnimJamTime): xNVSE, FOSE
- [`GetWeaponAnimMult`](https://geckwiki.com/index.php?title=GetWeaponAnimMult): xNVSE, FOSE
- [`GetWeaponAnimReloadTime`](https://geckwiki.com/index.php?title=GetWeaponAnimReloadTime): xNVSE, FOSE
- [`GetWeaponAnimShotsPerSec`](https://geckwiki.com/index.php?title=GetWeaponAnimShotsPerSec): xNVSE, FOSE
- [`GetWeaponAttackAnimation`](https://geckwiki.com/index.php?title=GetWeaponAttackAnimation): xNVSE, FOSE
- [`GetWeaponBase`](https://geckwiki.com/index.php?title=GetWeaponBase): ppNVSE
- [`GetWeaponBaseVATSChance`](https://geckwiki.com/index.php?title=GetWeaponBaseVATSChance): xNVSE, FOSE
- [`GetWeaponCritChance`](https://geckwiki.com/index.php?title=GetWeaponCritChance): xNVSE, FOSE
- [`GetWeaponCritDamage`](https://geckwiki.com/index.php?title=GetWeaponCritDamage): xNVSE, FOSE
- [`GetWeaponCritEffect`](https://geckwiki.com/index.php?title=GetWeaponCritEffect): xNVSE, FOSE
- [`GetWeaponCritFlags`](https://geckwiki.com/index.php?title=GetWeaponCritFlags): JIP LN NVSE
- [`GetWeaponDegradationMult`](https://geckwiki.com/index.php?title=GetWeaponDegradationMult): ppNVSE
- [`GetWeaponDetectionSoundLevel`](https://geckwiki.com/index.php?title=GetWeaponDetectionSoundLevel): JIP LN NVSE
- [`GetWeaponFireDelayMax`](https://geckwiki.com/index.php?title=GetWeaponFireDelayMax): xNVSE, FOSE
- [`GetWeaponFireDelayMin`](https://geckwiki.com/index.php?title=GetWeaponFireDelayMin): xNVSE, FOSE
- [`GetWeaponFireRate`](https://geckwiki.com/index.php?title=GetWeaponFireRate): xNVSE, FOSE
- [`GetWeaponFlags1`](https://geckwiki.com/index.php?title=GetWeaponFlags1): xNVSE, Command Extender
- [`GetWeaponFlags2`](https://geckwiki.com/index.php?title=GetWeaponFlags2): xNVSE, Command Extender
- [`GetWeaponHandGrip`](https://geckwiki.com/index.php?title=GetWeaponHandGrip): xNVSE, FOSE
- [`GetWeaponHasScope`](https://geckwiki.com/index.php?title=GetWeaponHasScope): xNVSE, FOSE
- [`GetWeaponImpulseDistance`](https://geckwiki.com/index.php?title=GetWeaponImpulseDistance): JIP LN NVSE
- [`GetWeaponIsAutomatic`](https://geckwiki.com/index.php?title=GetWeaponIsAutomatic): xNVSE, FOSE
- [`GetWeaponItemMod`](https://geckwiki.com/index.php?title=GetWeaponItemMod): xNVSE
- [`GetWeaponItemModEffect`](https://geckwiki.com/index.php?title=GetWeaponItemModEffect): xNVSE
- [`GetWeaponItemModValue1`](https://geckwiki.com/index.php?title=GetWeaponItemModValue1): xNVSE
- [`GetWeaponItemModValue2`](https://geckwiki.com/index.php?title=GetWeaponItemModValue2): xNVSE
- [`GetWeaponKillImpulse`](https://geckwiki.com/index.php?title=GetWeaponKillImpulse): JIP LN NVSE
- [`GetWeaponLimbDamageMult`](https://geckwiki.com/index.php?title=GetWeaponLimbDamageMult): xNVSE, FOSE
- [`GetWeaponLongBursts`](https://geckwiki.com/index.php?title=GetWeaponLongBursts): xNVSE
- [`GetWeaponMaxRange`](https://geckwiki.com/index.php?title=GetWeaponMaxRange): xNVSE, FOSE
- [`GetWeaponMinRange`](https://geckwiki.com/index.php?title=GetWeaponMinRange): xNVSE, FOSE
- [`GetWeaponMinSpread`](https://geckwiki.com/index.php?title=GetWeaponMinSpread): xNVSE, FOSE
- [`GetWeaponModel`](https://geckwiki.com/index.php?title=GetWeaponModel): JIP LN NVSE
- [`GetWeaponModReloadAnim`](https://geckwiki.com/index.php?title=GetWeaponModReloadAnim): JIP LN NVSE
- [`GetWeaponNumProjectiles`](https://geckwiki.com/index.php?title=GetWeaponNumProjectiles): xNVSE, FOSE
- [`GetWeaponOnHitSetting`](https://geckwiki.com/index.php?title=GetWeaponOnHitSetting): JIP LN NVSE
- [`GetWeaponProjectile`](https://geckwiki.com/index.php?title=GetWeaponProjectile): xNVSE, FOSE
- [`GetWeaponReach`](https://geckwiki.com/index.php?title=GetWeaponReach): xNVSE, FOSE
- [`GetWeaponReloadAnim`](https://geckwiki.com/index.php?title=GetWeaponReloadAnim): xNVSE, FOSE
- [`GetWeaponRequiredSkill`](https://geckwiki.com/index.php?title=GetWeaponRequiredSkill): xNVSE
- [`GetWeaponRequiredStrength`](https://geckwiki.com/index.php?title=GetWeaponRequiredStrength): xNVSE
- [`GetWeaponResistType`](https://geckwiki.com/index.php?title=GetWeaponResistType): xNVSE, FOSE
- [`GetWeaponRumbleDuration`](https://geckwiki.com/index.php?title=GetWeaponRumbleDuration): xNVSE, FOSE
- [`GetWeaponRumbleLeftMotor`](https://geckwiki.com/index.php?title=GetWeaponRumbleLeftMotor): xNVSE, FOSE
- [`GetWeaponRumbleRightMotor`](https://geckwiki.com/index.php?title=GetWeaponRumbleRightMotor): xNVSE, FOSE
- [`GetWeaponRumbleWaveLength`](https://geckwiki.com/index.php?title=GetWeaponRumbleWaveLength): xNVSE, FOSE
- [`GetWeaponScopeEffectShader`](https://geckwiki.com/index.php?title=GetWeaponScopeEffectShader): 1111 NVSE
- [`GetWeaponSemiAutoFireDelay`](https://geckwiki.com/index.php?title=GetWeaponSemiAutoFireDelay): JIP LN NVSE
- [`GetWeaponShellCasingModel`](https://geckwiki.com/index.php?title=GetWeaponShellCasingModel): JIP LN NVSE
- [`GetWeaponSightFOV`](https://geckwiki.com/index.php?title=GetWeaponSightFOV): xNVSE, FOSE
- [`GetWeaponSightUsage`](https://geckwiki.com/index.php?title=GetWeaponSightUsage): xNVSE, FOSE
- [`GetWeaponSound`](https://geckwiki.com/index.php?title=GetWeaponSound): JIP LN NVSE
- [`GetWeaponSpread`](https://geckwiki.com/index.php?title=GetWeaponSpread): xNVSE, FOSE
- [`GetWeaponVATSEffect`](https://geckwiki.com/index.php?title=GetWeaponVATSEffect): JIP LN NVSE
- [`GetWeaponWorldModelPath`](https://geckwiki.com/index.php?title=GetWeaponWorldModelPath): JohnnyGuitar NVSE
- [`HasAkimboSet`](https://geckwiki.com/index.php?title=HasAkimboSet): ppNVSE
- [`HasExtendedMods`](https://geckwiki.com/index.php?title=HasExtendedMods): ppNVSE
- [`IsAkimboForm`](https://geckwiki.com/index.php?title=IsAkimboForm): ppNVSE
- [`IsArmorAddon`](https://geckwiki.com/index.php?title=IsArmorAddon): JIP LN NVSE
- [`IsEquippedWeaponMelee`](https://geckwiki.com/index.php?title=IsEquippedWeaponMelee): ShowOff xNVSE
- [`IsEquippedWeaponRanged`](https://geckwiki.com/index.php?title=IsEquippedWeaponRanged): ShowOff xNVSE
- [`IsFormInstance`](https://geckwiki.com/index.php?title=IsFormInstance): ppNVSE
- [`IsPowerArmor`](https://geckwiki.com/index.php?title=IsPowerArmor): xNVSE, FOSE
- [`IsWeaponInstance`](https://geckwiki.com/index.php?title=IsWeaponInstance): ppNVSE
- [`IsWeaponMelee`](https://geckwiki.com/index.php?title=IsWeaponMelee): ShowOff xNVSE
- [`IsWeaponRanged`](https://geckwiki.com/index.php?title=IsWeaponRanged): ShowOff xNVSE
- `IsWeaponSkillType`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`NewWeaponInstance`](https://geckwiki.com/index.php?title=NewWeaponInstance): ppNVSE
- [`OnAttachItemMod`](https://geckwiki.com/index.php?title=OnAttachItemMod): ppNVSE
- [`OnDetachItemMod`](https://geckwiki.com/index.php?title=OnDetachItemMod): ppNVSE
- [`RemoveAmmoEffect`](https://geckwiki.com/index.php?title=RemoveAmmoEffect): JIP LN NVSE
- [`RemoveDestructionStage`](https://geckwiki.com/index.php?title=RemoveDestructionStage): JIP LN NVSE
- [`SetAmmoCasing`](https://geckwiki.com/index.php?title=SetAmmoCasing): JIP LN NVSE
- [`SetAmmoConsumedPercent`](https://geckwiki.com/index.php?title=SetAmmoConsumedPercent): xNVSE
- [`SetAmmoEffectTraitNumeric`](https://geckwiki.com/index.php?title=SetAmmoEffectTraitNumeric): JIP LN NVSE
- [`SetAmmoEffectTraitNumericAlt`](https://geckwiki.com/index.php?title=SetAmmoEffectTraitNumericAlt): 1111 NVSE
- [`SetAmmoProjectile`](https://geckwiki.com/index.php?title=SetAmmoProjectile): JIP LN NVSE
- [`SetAmmoTraitNumeric`](https://geckwiki.com/index.php?title=SetAmmoTraitNumeric): JIP LN NVSE
- [`SetArmorAltTexture`](https://geckwiki.com/index.php?title=SetArmorAltTexture): JohnnyGuitar NVSE
- [`SetArmorArmorRating`](https://geckwiki.com/index.php?title=SetArmorArmorRating): xNVSE, Command Extender
- [`SetArmorArmorRatingAlt`](https://geckwiki.com/index.php?title=SetArmorArmorRatingAlt): AnhNVSE
- [`SetArmorAudioTemplate`](https://geckwiki.com/index.php?title=SetArmorAudioTemplate): JIP LN NVSE
- [`SetArmorClass`](https://geckwiki.com/index.php?title=SetArmorClass): JIP LN NVSE
- [`SetArmorDT`](https://geckwiki.com/index.php?title=SetArmorDT): xNVSE
- [`SetArmorRCT`](https://geckwiki.com/index.php?title=SetArmorRCT): JIP LN NVSE
- [`SetBipedModelList`](https://geckwiki.com/index.php?title=SetBipedModelList): JIP LN NVSE, Command Extender
- [`SetBipedModelPathAlt`](https://geckwiki.com/index.php?title=SetBipedModelPathAlt): JIP LN NVSE, Command Extender
- [`SetDestructionDataHealth`](https://geckwiki.com/index.php?title=SetDestructionDataHealth): JIP LN NVSE, ButcherPete FOSE
- [`SetDestructionDataTargetable`](https://geckwiki.com/index.php?title=SetDestructionDataTargetable): JIP LN NVSE, ButcherPete FOSE
- [`SetDetonationTimer`](https://geckwiki.com/index.php?title=SetDetonationTimer): JIP LN NVSE
- [`SetEmbeddedWeaponAV`](https://geckwiki.com/index.php?title=SetEmbeddedWeaponAV): JIP LN NVSE
- [`SetEmbeddedWeaponNode`](https://geckwiki.com/index.php?title=SetEmbeddedWeaponNode): JIP LN NVSE
- [`SetEquippedWeaponModFlags`](https://geckwiki.com/index.php?title=SetEquippedWeaponModFlags): xNVSE
- [`SetExplosionFlag`](https://geckwiki.com/index.php?title=SetExplosionFlag): JIP LN NVSE
- [`SetExplosionHitDamage`](https://geckwiki.com/index.php?title=SetExplosionHitDamage): ShowOff xNVSE
- [`SetExplosionRefRadius`](https://geckwiki.com/index.php?title=SetExplosionRefRadius): ShowOff xNVSE
- [`SetExplosionRefSource`](https://geckwiki.com/index.php?title=SetExplosionRefSource): ShowOff xNVSE
- [`SetExplosionTraitForm`](https://geckwiki.com/index.php?title=SetExplosionTraitForm): JIP LN NVSE
- [`SetExplosionTraitNumeric`](https://geckwiki.com/index.php?title=SetExplosionTraitNumeric): JIP LN NVSE
- [`SetForceDrawHitscanProjectiles`](https://geckwiki.com/index.php?title=SetForceDrawHitscanProjectiles): ShowOff xNVSE
- [`SetImpactDataModel`](https://geckwiki.com/index.php?title=SetImpactDataModel): JIP LN NVSE
- [`SetImpactDataSet`](https://geckwiki.com/index.php?title=SetImpactDataSet): JIP LN NVSE
- [`SetImpactDataSetForm`](https://geckwiki.com/index.php?title=SetImpactDataSetForm): JIP LN NVSE
- [`SetImpactDataTraitForm`](https://geckwiki.com/index.php?title=SetImpactDataTraitForm): JIP LN NVSE
- [`SetImpactDataTraitNumeric`](https://geckwiki.com/index.php?title=SetImpactDataTraitNumeric): JIP LN NVSE
- [`SetIsPowerArmor`](https://geckwiki.com/index.php?title=SetIsPowerArmor): xNVSE, FOSE
- [`SetNthDestructionStageDebris`](https://geckwiki.com/index.php?title=SetNthDestructionStageDebris): JIP LN NVSE, ButcherPete FOSE
- [`SetNthDestructionStageExplosion`](https://geckwiki.com/index.php?title=SetNthDestructionStageExplosion): JIP LN NVSE, ButcherPete FOSE
- [`SetNthDestructionStageReplacement`](https://geckwiki.com/index.php?title=SetNthDestructionStageReplacement): JIP LN NVSE
- [`SetNthDestructionStageTrait`](https://geckwiki.com/index.php?title=SetNthDestructionStageTrait): JIP LN NVSE, ButcherPete FOSE
- [`SetOnInstanceDeconstruct`](https://geckwiki.com/index.php?title=SetOnInstanceDeconstruct): ppNVSE
- [`SetOnInstanceReconstruct`](https://geckwiki.com/index.php?title=SetOnInstanceReconstruct): ppNVSE
- [`SetOnProjectileImpactEventHandler`](https://geckwiki.com/index.php?title=SetOnProjectileImpactEventHandler): JIP LN NVSE
- [`SetProjectileExplosion`](https://geckwiki.com/index.php?title=SetProjectileExplosion): JIP LN NVSE
- [`SetProjectileFlag`](https://geckwiki.com/index.php?title=SetProjectileFlag): JIP LN NVSE
- [`SetProjectileLight`](https://geckwiki.com/index.php?title=SetProjectileLight): JIP LN NVSE
- [`SetProjectileMuzzleFlash`](https://geckwiki.com/index.php?title=SetProjectileMuzzleFlash): JIP LN NVSE
- [`SetProjectileRefDamage`](https://geckwiki.com/index.php?title=SetProjectileRefDamage): JIP LN NVSE
- [`SetProjectileRefSource`](https://geckwiki.com/index.php?title=SetProjectileRefSource): JIP LN NVSE
- [`SetProjectileRefSpeedMult`](https://geckwiki.com/index.php?title=SetProjectileRefSpeedMult): JIP LN NVSE
- [`SetProjectileRefWeapon`](https://geckwiki.com/index.php?title=SetProjectileRefWeapon): JIP LN NVSE
- [`SetProjectileTracerChanceOverride`](https://geckwiki.com/index.php?title=SetProjectileTracerChanceOverride): ShowOff xNVSE
- [`SetProjectileTraitNumeric`](https://geckwiki.com/index.php?title=SetProjectileTraitNumeric): JIP LN NVSE
- [`SetScopeModelPath`](https://geckwiki.com/index.php?title=SetScopeModelPath): xNVSE, ButcherPete FOSE
- [`SetSightingNode`](https://geckwiki.com/index.php?title=SetSightingNode): ppNVSE
- [`SetWeapAdditionalVectorValue`](https://geckwiki.com/index.php?title=SetWeapAdditionalVectorValue): 1111 NVSE
- [`SetWeapon1stPersonModel`](https://geckwiki.com/index.php?title=SetWeapon1stPersonModel): JohnnyGuitar NVSE
- [`SetWeaponActionPoints`](https://geckwiki.com/index.php?title=SetWeaponActionPoints): xNVSE, FOSE
- [`SetWeaponAimArc`](https://geckwiki.com/index.php?title=SetWeaponAimArc): xNVSE, FOSE
- [`SetWeaponAltTexture`](https://geckwiki.com/index.php?title=SetWeaponAltTexture): JohnnyGuitar NVSE
- [`SetWeaponAmmo`](https://geckwiki.com/index.php?title=SetWeaponAmmo): xNVSE, FOSE
- [`SetWeaponAmmoUse`](https://geckwiki.com/index.php?title=SetWeaponAmmoUse): xNVSE, FOSE
- [`SetWeaponAnimAttackMult`](https://geckwiki.com/index.php?title=SetWeaponAnimAttackMult): xNVSE, FOSE
- [`SetWeaponAnimJamTime`](https://geckwiki.com/index.php?title=SetWeaponAnimJamTime): AnhNVSE
- [`SetWeaponAnimMult`](https://geckwiki.com/index.php?title=SetWeaponAnimMult): xNVSE, FOSE
- [`SetWeaponAnimReloadTime`](https://geckwiki.com/index.php?title=SetWeaponAnimReloadTime): AnhNVSE
- [`SetWeaponAnimShotsPerSec`](https://geckwiki.com/index.php?title=SetWeaponAnimShotsPerSec): AnhNVSE
- [`SetWeaponAttackAnimation`](https://geckwiki.com/index.php?title=SetWeaponAttackAnimation): xNVSE, FOSE
- [`SetWeaponBaseVATSChance`](https://geckwiki.com/index.php?title=SetWeaponBaseVATSChance): xNVSE, FOSE
- [`SetWeaponCritChance`](https://geckwiki.com/index.php?title=SetWeaponCritChance): xNVSE, FOSE
- [`SetWeaponCritDamage`](https://geckwiki.com/index.php?title=SetWeaponCritDamage): xNVSE, FOSE
- [`SetWeaponCritEffect`](https://geckwiki.com/index.php?title=SetWeaponCritEffect): xNVSE, FOSE
- [`SetWeaponCritFlags`](https://geckwiki.com/index.php?title=SetWeaponCritFlags): JIP LN NVSE
- [`SetWeaponDegradationMult`](https://geckwiki.com/index.php?title=SetWeaponDegradationMult): ppNVSE
- [`SetWeaponDetectionSoundLevel`](https://geckwiki.com/index.php?title=SetWeaponDetectionSoundLevel): JIP LN NVSE
- [`SetWeaponEmissiveColor`](https://geckwiki.com/index.php?title=SetWeaponEmissiveColor): itr-nvse
- [`SetWeaponFireDelayMax`](https://geckwiki.com/index.php?title=SetWeaponFireDelayMax): AnhNVSE
- [`SetWeaponFireDelayMin`](https://geckwiki.com/index.php?title=SetWeaponFireDelayMin): AnhNVSE
- [`SetWeaponFireRate`](https://geckwiki.com/index.php?title=SetWeaponFireRate): xNVSE
- [`SetWeaponFlag`](https://geckwiki.com/index.php?title=SetWeaponFlag): ShowOff xNVSE
- [`SetWeaponFlags1`](https://geckwiki.com/index.php?title=SetWeaponFlags1): xNVSE, Command Extender
- [`SetWeaponFlags2`](https://geckwiki.com/index.php?title=SetWeaponFlags2): xNVSE, Command Extender
- [`SetWeaponHandGrip`](https://geckwiki.com/index.php?title=SetWeaponHandGrip): xNVSE, FOSE
- [`SetWeaponImpulseDistance`](https://geckwiki.com/index.php?title=SetWeaponImpulseDistance): JIP LN NVSE
- [`SetWeaponIsAutomatic`](https://geckwiki.com/index.php?title=SetWeaponIsAutomatic): xNVSE, FOSE
- [`SetWeaponItemMod`](https://geckwiki.com/index.php?title=SetWeaponItemMod): JIP LN NVSE
- [`SetWeaponItemModEffect`](https://geckwiki.com/index.php?title=SetWeaponItemModEffect): JIP LN NVSE
- [`SetWeaponItemModEffectAlt`](https://geckwiki.com/index.php?title=SetWeaponItemModEffectAlt): 1111 NVSE
- [`SetWeaponItemModValue`](https://geckwiki.com/index.php?title=SetWeaponItemModValue): JIP LN NVSE
- [`SetWeaponItemModValue2`](https://geckwiki.com/index.php?title=SetWeaponItemModValue2): 1111 NVSE
- [`SetWeaponKillImpulse`](https://geckwiki.com/index.php?title=SetWeaponKillImpulse): JIP LN NVSE
- [`SetWeaponLimbDamageMult`](https://geckwiki.com/index.php?title=SetWeaponLimbDamageMult): xNVSE, FOSE
- [`SetWeaponLongBursts`](https://geckwiki.com/index.php?title=SetWeaponLongBursts): xNVSE
- [`SetWeaponMaxRange`](https://geckwiki.com/index.php?title=SetWeaponMaxRange): xNVSE, FOSE
- [`SetWeaponMinRange`](https://geckwiki.com/index.php?title=SetWeaponMinRange): xNVSE, FOSE
- [`SetWeaponMinSpread`](https://geckwiki.com/index.php?title=SetWeaponMinSpread): xNVSE, FOSE
- [`SetWeaponModel`](https://geckwiki.com/index.php?title=SetWeaponModel): JIP LN NVSE
- [`SetWeaponModReloadAnim`](https://geckwiki.com/index.php?title=SetWeaponModReloadAnim): JIP LN NVSE
- [`SetWeaponNumProjectiles`](https://geckwiki.com/index.php?title=SetWeaponNumProjectiles): xNVSE, FOSE
- [`SetWeaponOnHitSetting`](https://geckwiki.com/index.php?title=SetWeaponOnHitSetting): JIP LN NVSE
- [`SetWeaponProjectile`](https://geckwiki.com/index.php?title=SetWeaponProjectile): xNVSE, FOSE
- [`SetWeaponReach`](https://geckwiki.com/index.php?title=SetWeaponReach): xNVSE, FOSE
- [`SetWeaponRegenRate`](https://geckwiki.com/index.php?title=SetWeaponRegenRate): xNVSE
- [`SetWeaponReloadAnim`](https://geckwiki.com/index.php?title=SetWeaponReloadAnim): xNVSE, FOSE
- [`SetWeaponRequiredSkill`](https://geckwiki.com/index.php?title=SetWeaponRequiredSkill): xNVSE
- [`SetWeaponRequiredStrength`](https://geckwiki.com/index.php?title=SetWeaponRequiredStrength): xNVSE
- [`SetWeaponResistType`](https://geckwiki.com/index.php?title=SetWeaponResistType): xNVSE
- [`SetWeaponRumbleDuration`](https://geckwiki.com/index.php?title=SetWeaponRumbleDuration): AnhNVSE
- [`SetWeaponRumbleLeftMotor`](https://geckwiki.com/index.php?title=SetWeaponRumbleLeftMotor): AnhNVSE
- [`SetWeaponRumbleRightMotor`](https://geckwiki.com/index.php?title=SetWeaponRumbleRightMotor): AnhNVSE
- [`SetWeaponRumbleWavelength`](https://geckwiki.com/index.php?title=SetWeaponRumbleWavelength): AnhNVSE
- [`SetWeaponScopeEffectShader`](https://geckwiki.com/index.php?title=SetWeaponScopeEffectShader): 1111 NVSE
- [`SetWeaponScopeUIModel`](https://geckwiki.com/index.php?title=SetWeaponScopeUIModel): JohnnyGuitar NVSE
- [`SetWeaponSemiAutoFireDelay`](https://geckwiki.com/index.php?title=SetWeaponSemiAutoFireDelay): JIP LN NVSE
- [`SetWeaponShellCasingModel`](https://geckwiki.com/index.php?title=SetWeaponShellCasingModel): JIP LN NVSE
- [`SetWeaponSightFOV`](https://geckwiki.com/index.php?title=SetWeaponSightFOV): xNVSE, FOSE
- [`SetWeaponSightUsage`](https://geckwiki.com/index.php?title=SetWeaponSightUsage): xNVSE, FOSE
- [`SetWeaponSkill`](https://geckwiki.com/index.php?title=SetWeaponSkill): xNVSE
- [`SetWeaponSound`](https://geckwiki.com/index.php?title=SetWeaponSound): JIP LN NVSE
- [`SetWeaponSpread`](https://geckwiki.com/index.php?title=SetWeaponSpread): xNVSE, FOSE
- [`SetWeaponType`](https://geckwiki.com/index.php?title=SetWeaponType): xNVSE, FOSE
- [`SetWeaponVATSEffect`](https://geckwiki.com/index.php?title=SetWeaponVATSEffect): JIP LN NVSE
- [`SetWeaponWorldModelPath`](https://geckwiki.com/index.php?title=SetWeaponWorldModelPath): JohnnyGuitar NVSE
- [`SpawnTracingProjectile`](https://geckwiki.com/index.php?title=SpawnTracingProjectile): ShowOff xNVSE
- [`ToggleBipedSlotVisibility`](https://geckwiki.com/index.php?title=ToggleBipedSlotVisibility): JIP LN NVSE, Command Extender
- [`ToggleWeaponScopeUIModel`](https://geckwiki.com/index.php?title=ToggleWeaponScopeUIModel): JohnnyGuitar NVSE
- [`WeaponHasFlag`](https://geckwiki.com/index.php?title=WeaponHasFlag): ShowOff xNVSE
- [`WeaponHasModType`](https://geckwiki.com/index.php?title=WeaponHasModType): JIP LN NVSE
