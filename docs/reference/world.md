# References, cells, worldspaces, movement

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### Activate

Not described yet: known from the calls in the scripts of the games.

- **Name:** `activate` in every language
- **Parameters:**
  - `form`: `form`. It may be left out
  - `number`: `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetMineArmed))

### ClearDestruction

Not described yet: known from the calls in the scripts of the games.

- **Name:** `clearDestruction` in Luau, `clear_destruction` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=RemoveDestructionStage))

### Disable

Called on a reference. It is not drawn any more, and an actor does nothing; its script runs on. With 1 it fades away. One with an enable parent cannot be disabled.

- **Name:** `disable` in every language
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:**
  - `fadeOut` (`fade_out` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** `world.write`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=DisableAlt))

### DisableNavmesh

Not described yet: known from the calls in the scripts of the games.

- **Name:** `disableNavmesh` in Luau, `disable_navmesh` in Python, Ruby and Rust
- **Parameters:**
  - `text`: `text`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=DisableNavMeshAlt))

### Enable

Called on a reference that is disabled. It is in the world again, and an actor acts again. With 0 it appears at once. One with an enable parent cannot be enabled.

- **Name:** `enable` in every language
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:**
  - `fadeIn` (`fade_in` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** `world.write`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=EnableAlt))

### EnableFastTravel

Not described yet: known from the calls in the scripts of the games.

- **Name:** `enableFastTravel` in Luau, `enable_fast_travel` in Python, Ruby and Rust
- **Parameters:**
  - `number_1` (`number1` in Luau): `int`
  - `number_2` (`number2` in Luau): `int`. It may be left out
  - `number_3` (`number3` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetPCHasScriptedFastTravelOverride))

### EnableNavmesh

Not described yet: known from the calls in the scripts of the games.

- **Name:** `enableNavmesh` in Luau, `enable_navmesh` in Python, Ruby and Rust
- **Parameters:**
  - `text`: `text`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=EnableNavMeshAlt))

### EnterTrigger

Not described yet: known from the calls in the scripts of the games.

- **Name:** `enterTrigger` in Luau, `enter_trigger` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=OnTriggerEnter))

### GetAngle

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getAngle` in Luau, `get_angle` in Python, Ruby and Rust
- **Parameters:**
  - `axis`: `text`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetAngleEx))

### GetCellClimate

Returns the climate of a cell.

- **Name:** `getCellClimate` in Luau, `get_cell_climate` in Python, Ruby and Rust
- **Parameters:**
  - `cell`: `form`, a cell (`cell`)
- **Returns:** `form`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetCellClimate))

### GetCellFlag

Returns 1 when a cell has a mark, and else 0. The marks from 0 to 7 are those of the cell itself, and those from 8 to 16 say what of its light comes from its template.

- **Name:** `getCellFlag` in Luau, `get_cell_flag` in Python, Ruby and Rust
- **Parameters:**
  - `cell`: `form`, a cell (`cell`)
  - `flagID` (`flag_id` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** `light.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetCellFlag))

### GetCellLightingTemplate

Returns the template from which a cell takes values of its light.

- **Name:** `getCellLightingTemplate` in Luau, `get_cell_lighting_template` in Python, Ruby and Rust
- **Parameters:**
  - `cell`: `form`, a cell (`cell`)
- **Returns:** `form`
- **Permission:** `light.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetCellLightingTemplate))

### GetDisabled

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getDisabled` in Luau, `get_disabled` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetVATSTargetable))

### GetDistance

Called on a reference. Returns how far it is from another one, in the units of the game.

- **Name:** `getDistance` in Luau, `get_distance` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:**
  - `reference`: `form`, a thing that is placed in the world, or that somebody holds (`reference`)
- **Returns:** `float`
- **Permission:** `world.read`
- **Works:** yes, since version 1 of the table
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetDistance3D))

### GetEditorID

Returns the editor id of a form as text. For a reference it is the editor id of that reference.

- **Name:** `getEditorID` in Luau, `get_editor_id` in Python, Ruby and Rust
- **Parameters:**
  - `formID` (`form_id` in Python, Ruby and Rust): `form`
- **Returns:** `text`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** JohnnyGuitar NVSE ([page](https://geckwiki.com/index.php?title=GetEditorID))

### GetFirstRefInCell

Starts a scan as GetFirstRef does, in the named cell and not in the cell of the player.

- **Name:** `getFirstRefInCell` in Luau, `get_first_ref_in_cell` in Python, Ruby and Rust
- **Parameters:**
  - `Cell` (`cell` in every language): `form`, a cell (`cell`)
  - `FormTypeID` (`formTypeID` in Luau, `form_type_id` in Python, Ruby and Rust): `int`. It may be left out
  - `CellDepth` (`cellDepth` in Luau, `cell_depth` in Python, Ruby and Rust): `int`. It may be left out
  - `IncludeTakenRefs` (`includeTakenRefs` in Luau, `include_taken_refs` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetFirstRefInCell))

### GetFormIDString

Returns the id of a form or reference as hexadecimal text.

- **Name:** `getFormIDString` in Luau, `get_form_id_string` in Python, Ruby and Rust
- **Parameters:**
  - `ToGet` (`toGet` in Luau, `to_get` in Python, Ruby and Rust): `form`
- **Returns:** `text`
- **Permission:** `forms.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetFormIDString))

### GetFurnitureMarkerID

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getFurnitureMarkerID` in Luau, `get_furniture_marker_id` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetHeadingAngle

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getHeadingAngle` in Luau, `get_heading_angle` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetHeadingAngleAlt))

### GetInCell

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getInCell` in Luau, `get_in_cell` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetParentCell))

### GetInCellParam

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getInCellParam` in Luau, `get_in_cell_param` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`
  - `form_2` (`form2` in Luau): `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetInSameCell

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getInSameCell` in Luau, `get_in_same_cell` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetInGrid))

### GetInWorldspace

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getInWorldspace` in Luau, `get_in_worldspace` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetInZone

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getInZone` in Luau, `get_in_zone` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetIsID

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getIsID` in Luau, `get_is_id` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetEditorID))

### GetIsReference

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getIsReference` in Luau, `get_is_reference` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=Using_Complex_Conditions))

### GetLineOfSight

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getLineOfSight` in Luau, `get_line_of_sight` in Python, Ruby and Rust
- **Other old names:** `GetLOS`
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### GetLinkedRef

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getLinkedRef` in Luau, `get_linked_ref` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetLinkedChildren))

### GetMapMarkerVisible

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getMapMarkerVisible` in Luau, `get_map_marker_visible` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetMapMarkerHidden))

### GetNumRefs

Returns how many references such a scan would visit in the loaded cells around the player.

- **Name:** `getNumRefs` in Luau, `get_num_refs` in Python, Ruby and Rust
- **Parameters:**
  - `formType` (`form_type` in Python, Ruby and Rust): `int`. It may be left out
  - `cellDepth` (`cell_depth` in Python, Ruby and Rust): `int`. It may be left out
  - `includeTakenRefs` (`include_taken_refs` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetNumRefs))

### GetNumRefsInCell

Returns how many references a scan of the named cell would visit.

- **Name:** `getNumRefsInCell` in Luau, `get_num_refs_in_cell` in Python, Ruby and Rust
- **Parameters:**
  - `cell`: `form`, a cell (`cell`)
  - `formtype`: `int`. It may be left out
  - `cellDepth` (`cell_depth` in Python, Ruby and Rust): `int`. It may be left out
  - `includeTakenRefs` (`include_taken_refs` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetNumRefsInCell))

### GetOwnerLastTarget

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getOwnerLastTarget` in Luau, `get_owner_last_target` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=OnHit))

### GetParentCell

Called on a reference. Returns the cell it is in.

- **Name:** `getParentCell` in Luau, `get_parent_cell` in Python, Ruby and Rust
- **Other old names:** `gpc`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetParentCell))

### GetParentRef

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getParentRef` in Luau, `get_parent_ref` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetEnableParent))

### GetParentWorldspace

Called on a reference. Returns the worldspace it is in.

- **Name:** `getParentWorldspace` in Luau, `get_parent_worldspace` in Python, Ruby and Rust
- **Other old names:** `gpw`
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`)
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetParentWorldspace))

### GetPos

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getPos` in Luau, `get_pos` in Python, Ruby and Rust
- **Parameters:**
  - `axis`: `text`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetPosEx))

### GetScale

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getScale` in Luau, `get_scale` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetNPCHeight))

### GetSelfAlt

Returns the reference the script runs on, or an empty form when there is none. Added in version 6.2.8.

- **Name:** `getSelfAlt` in Luau, `get_self_alt` in Python, Ruby and Rust
- **Other old names:** `ThisAlt`
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `script.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetSelfAlt))

### GetTeleportCell

Called on a door. Returns the cell the door leads to.

- **Name:** `getTeleportCell` in Luau, `get_teleport_cell` in Python, Ruby and Rust
- **Called on:** a door (`door`)
- **Parameters:** none
- **Returns:** `form`
- **Permission:** `world.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetTeleportCell))

### GetWorldspaceClimate

Returns the climate of a worldspace.

- **Name:** `getWorldspaceClimate` in Luau, `get_worldspace_climate` in Python, Ruby and Rust
- **Parameters:**
  - `worldSpace` (`world_space` in Python, Ruby and Rust): `form`, a worldspace (`worldspace`)
- **Returns:** `form`
- **Permission:** `weather.read`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=GetWorldspaceClimate))

### HasLoaded3D

Not described yet: known from the calls in the scripts of the games.

- **Name:** `hasLoaded3D` in Luau, `has_loaded3d` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=CallPerRef))

### IsCurrentFurnitureObj

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isCurrentFurnitureObj` in Luau, `is_current_furniture_obj` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsCurrentFurnitureRef

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isCurrentFurnitureRef` in Luau, `is_current_furniture_ref` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsInInterior

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isInInterior` in Luau, `is_in_interior` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsPlayerGrabbedRef

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isPlayerGrabbedRef` in Luau, `is_player_grabbed_ref` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### IsPlayerInRegion

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isPlayerInRegion` in Luau, `is_player_in_region` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetPlayerRegions))

### IsPlayerMovingIntoNewSpace

Not described yet: known from the calls in the scripts of the games.

- **Name:** `isPlayerMovingIntoNewSpace` in Luau, `is_player_moving_into_new_space` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html))

### MarkForDelete

Not described yet: known from the calls in the scripts of the games.

- **Name:** `markForDelete` in Luau, `mark_for_delete` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=DisableAlt))

### MoveTo

Not described yet: known from the calls in the scripts of the games.

- **Name:** `moveTo` in Luau, `move_to` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number_1` (`number1` in Luau): `float`. It may be left out
  - `number_2` (`number2` in Luau): `float`. It may be left out
  - `number_3` (`number3` in Luau): `float`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=MoveToContainer))

### MoveToMarkerWithFade

Not described yet: known from the calls in the scripts of the games.

- **Name:** `moveToMarkerWithFade` in Luau, `move_to_marker_with_fade` in Python, Ruby and Rust
- **Other old names:** `MoveToFade`
- **Parameters:**
  - `form`: `form`
  - `number_1` (`number1` in Luau): `float`. It may be left out
  - `number_2` (`number2` in Luau): `float`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=MoveToCell))

### PlaceAtMe

Not described yet: known from the calls in the scripts of the games.

- **Name:** `placeAtMe` in Luau, `place_at_me` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number_1` (`number1` in Luau): `int`. It may be left out
  - `number_2` (`number2` in Luau): `int`. It may be left out
  - `number_3` (`number3` in Luau): `int`. It may be left out
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=PlaceAtCell))

### PlaceAtReticle

Not described yet: known from the calls in the scripts of the games.

- **Name:** `placeAtReticle` in Luau, `place_at_reticle` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number_1` (`number1` in Luau): `int`
  - `number_2` (`number2` in Luau): `float`
  - `number_3` (`number3` in Luau): `float`
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=PlaceAtReticleAlt))

### PushActorAway

Not described yet: known from the calls in the scripts of the games.

- **Name:** `pushActorAway` in Luau, `push_actor_away` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetIsRagdolled))

### ResetInterior

Not described yet: known from the calls in the scripts of the games.

- **Name:** `resetInterior` in Luau, `reset_interior` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=OnReset))

### SetAngle

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setAngle` in Luau, `set_angle` in Python, Ruby and Rust
- **Parameters:**
  - `axis`: `text`
  - `number`: `float`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=FaceObject))

### SetCellClimate

Gives a cell another climate.

- **Name:** `setCellClimate` in Luau, `set_cell_climate` in Python, Ruby and Rust
- **Parameters:**
  - `cell`: `form`, a cell (`cell`)
  - `climate`: `form`, a climate (`climate`)
- **Returns:** `nothing`
- **Permission:** `weather.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetCellClimate))

### SetCellFlag

Sets a mark of a cell with 1 and takes it away with 0, with the numbers of GetCellFlag.

- **Name:** `setCellFlag` in Luau, `set_cell_flag` in Python, Ruby and Rust
- **Parameters:**
  - `cell`: `form`, a cell (`cell`)
  - `flagID` (`flag_id` in Python, Ruby and Rust): `int`
  - `doSet` (`do_set` in Python, Ruby and Rust): `int`
- **Returns:** `nothing`
- **Permission:** `light.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetCellFlag))

### SetCellFullName

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setCellFullName` in Luau, `set_cell_full_name` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`
  - `form_2` (`form2` in Luau): `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=LNSetName))

### SetCellImageSpace

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setCellImageSpace` in Luau, `set_cell_image_space` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`
  - `form_2` (`form2` in Luau): `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetCellImageSpace))

### SetCellLightingTemplate

Gives a cell the template from which it takes values of its light.

- **Name:** `setCellLightingTemplate` in Luau, `set_cell_lighting_template` in Python, Ruby and Rust
- **Parameters:**
  - `cell`: `form`, a cell (`cell`)
  - `lightingTemplate` (`lighting_template` in Python, Ruby and Rust): `form`, a template from which cells take their light (`lighting_template`)
- **Returns:** `nothing`
- **Permission:** `light.write`
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetCellLightingTemplate))

### SetCellOwnership

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setCellOwnership` in Luau, `set_cell_ownership` in Python, Ruby and Rust
- **Parameters:**
  - `form_1` (`form1` in Luau): `form`
  - `form_2` (`form2` in Luau): `form`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetOwnerOfCell))

### SetDestroyed

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setDestroyed` in Luau, `set_destroyed` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetInteractionDisabled))

### SetLastExtDoorActivated

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setLastExtDoorActivated` in Luau, `set_last_ext_door_activated` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetPCLastExteriorDoor))

### SetName

Sets the name of a base form: the given one, or that of the reference the function is called on.

- **Name:** `setName` in Luau, `set_name` in Python, Ruby and Rust
- **Called on:** a thing that is placed in the world, or that somebody holds (`reference`), or on nothing when `form` is given
- **Parameters:**
  - `name`: `text`
  - `form`: `form`. It may be left out
- **Returns:** `nothing`
- **Permission:** `forms.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetName))

### SetOpenState

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setOpenState` in Luau, `set_open_state` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetOpenKey))

### SetOwnership

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setOwnership` in Luau, `set_ownership` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetOwner))

### SetPos

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setPos` in Luau, `set_pos` in Python, Ruby and Rust
- **Parameters:**
  - `axis`: `text`
  - `number`: `float`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetPosEx))

### SetScale

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setScale` in Luau, `set_scale` in Python, Ruby and Rust
- **Parameters:**
  - `number`: `float`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=SetNPCHeight))

### SetWorldspaceClimate

Gives a worldspace another climate, and returns a climate.

- **Name:** `setWorldspaceClimate` in Luau, `set_worldspace_climate` in Python, Ruby and Rust
- **Parameters:**
  - `worldSpace` (`world_space` in Python, Ruby and Rust): `form`, a worldspace (`worldspace`)
  - `newClimate` (`new_climate` in Python, Ruby and Rust): `form`, a climate (`climate`)
- **Returns:** `form`
- **Permission:** a code mod cannot call it, because it changes something and returns a value at once
- **Works:** yes, since version 1 of the table
- **From:** JIP LN NVSE ([page](https://geckwiki.com/index.php?title=SetWorldspaceClimate))

### SetZoneRespawns

Not described yet: known from the calls in the scripts of the games.

- **Name:** `setZoneRespawns` in Luau, `set_zone_respawns` in Python, Ruby and Rust
- **Parameters:**
  - `form`: `form`
  - `number`: `int`
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=GetZoneRespawns))

### Unlock

Not described yet: known from the calls in the scripts of the games.

- **Name:** `unlock` in every language
- **Parameters:**
  - `number`: `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=Useful_Scripts))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`AddNavmeshObstacle`](https://geckwiki.com/index.php?title=AddNavmeshObstacle): JohnnyGuitar NVSE
- [`AddPrimitive`](https://geckwiki.com/index.php?title=AddPrimitive): JIP LN NVSE
- [`AddRefMapMarker`](https://geckwiki.com/index.php?title=AddRefMapMarker): JIP LN NVSE
- [`AttachExtraCamera`](https://geckwiki.com/index.php?title=AttachExtraCamera): JIP LN NVSE
- [`AttachFormModel`](https://geckwiki.com/index.php?title=AttachFormModel): JIP PP LN NVSE
- [`AttachLine`](https://geckwiki.com/index.php?title=AttachLine): JIP LN NVSE
- [`AttachModel`](https://geckwiki.com/index.php?title=AttachModel): JIP LN NVSE, JIP PP LN NVSE
- [`AttachUIComponent`](https://geckwiki.com/index.php?title=AttachUIComponent): JIP LN NVSE
- [`AttachUIXML`](https://geckwiki.com/index.php?title=AttachUIXML): JIP LN NVSE
- [`ClampToGround`](https://geckwiki.com/index.php?title=ClampToGround): JIP PP LN NVSE
- [`ClearRefStamps`](https://geckwiki.com/index.php?title=ClearRefStamps): Vheyes-nvse
- [`ClearRuntimeNodes`](https://geckwiki.com/index.php?title=ClearRuntimeNodes): JIP PP LN NVSE
- [`CompareNames`](https://geckwiki.com/index.php?title=CompareNames): xNVSE, FOSE
- [`Con_SetVel`](https://geckwiki.com/index.php?title=Con_SetVel): xNVSE, FOSE
- [`CopyRuntimeNodes`](https://geckwiki.com/index.php?title=CopyRuntimeNodes): JIP PP LN NVSE
- [`DeferRefUpdate3D`](https://geckwiki.com/index.php?title=DeferRefUpdate3D): Vheyes-nvse
- [`DetachRef3D`](https://geckwiki.com/index.php?title=DetachRef3D): Vheyes-nvse
- [`Duplicate`](https://geckwiki.com/index.php?title=Duplicate_(command)): itr-nvse
- [`EditorIDToFormID`](https://geckwiki.com/index.php?title=EditorIDToFormID): JohnnyGuitar NVSE, Command Extender
- `Exists`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`Get3DDistanceBetweenNiNodes`](https://geckwiki.com/index.php?title=Get3DDistanceBetweenNiNodes): JohnnyGuitar NVSE
- [`Get3DDistanceFromHitToNiNode`](https://geckwiki.com/index.php?title=Get3DDistanceFromHitToNiNode): JohnnyGuitar NVSE
- [`Get3DDistanceToNiNode`](https://geckwiki.com/index.php?title=Get3DDistanceToNiNode): JohnnyGuitar NVSE
- [`GetAcousticSpace`](https://geckwiki.com/index.php?title=GetAcousticSpace): JohnnyGuitar NVSE
- [`GetAngleEx`](https://geckwiki.com/index.php?title=GetAngleEx): JIP LN NVSE
- [`GetAngularVelocity`](https://geckwiki.com/index.php?title=GetAngularVelocity): JIP LN NVSE
- [`GetAngularVelocityAlt`](https://geckwiki.com/index.php?title=GetAngularVelocityAlt): JIP LN NVSE
- [`GetAnimSequenceFrequency`](https://geckwiki.com/index.php?title=GetAnimSequenceFrequency): JIP LN NVSE
- [`GetBaseScale`](https://geckwiki.com/index.php?title=GetBaseScale): JohnnyGuitar NVSE
- [`GetBestCoverFromThreat`](https://geckwiki.com/index.php?title=GetBestCoverFromThreat): itr-nvse
- [`GetBlockTextureSet`](https://geckwiki.com/index.php?title=GetBlockTextureSet): JIP LN NVSE
- [`GetBufferedCells`](https://geckwiki.com/index.php?title=GetBufferedCells): JIP LN NVSE
- [`GetCellBuffered`](https://geckwiki.com/index.php?title=GetCellBuffered): JIP LN NVSE
- [`GetCellCoords`](https://geckwiki.com/index.php?title=GetCellCoords): JIP LN NVSE
- [`GetCellEncounterZone`](https://geckwiki.com/index.php?title=GetCellEncounterZone): ShowOff xNVSE
- [`GetCellImageSpace`](https://geckwiki.com/index.php?title=GetCellImageSpace): JIP LN NVSE, ButcherPete FOSE
- [`GetCellNoiseTexture`](https://geckwiki.com/index.php?title=GetCellNoiseTexture): JIP LN NVSE
- [`GetCellNorthRotation`](https://geckwiki.com/index.php?title=GetCellNorthRotation): JIP LN NVSE
- [`GetCellRegions`](https://geckwiki.com/index.php?title=GetCellRegions): hNVSE
- [`GetCellWaterForm`](https://geckwiki.com/index.php?title=GetCellWaterForm): JIP LN NVSE
- [`GetCellWaterHeight`](https://geckwiki.com/index.php?title=GetCellWaterHeight): JIP LN NVSE
- [`GetChildBlocks`](https://geckwiki.com/index.php?title=GetChildBlocks): JIP LN NVSE
- [`GetCollisionObjLayerType`](https://geckwiki.com/index.php?title=GetCollisionObjLayerType): JIP LN NVSE
- [`GetCollisionObjProperty`](https://geckwiki.com/index.php?title=GetCollisionObjProperty): JIP LN NVSE, ButcherPete FOSE
- [`GetContactRefs`](https://geckwiki.com/index.php?title=GetContactRefs): JIP LN NVSE
- [`GetCoverPointsInRadius`](https://geckwiki.com/index.php?title=GetCoverPointsInRadius): itr-nvse
- [`GetCrosshairRefEx`](https://geckwiki.com/index.php?title=GetCrosshairRefEx): JIP LN NVSE, ButcherPete FOSE
- [`GetDistanceToGround`](https://geckwiki.com/index.php?title=GetDistanceToGround): itr-nvse
- [`GetDistanceToTerrain`](https://geckwiki.com/index.php?title=GetDistanceToTerrain): itr-nvse
- [`GetEditorPosition`](https://geckwiki.com/index.php?title=GetEditorPosition): JIP LN NVSE
- [`GetEnableChildren`](https://geckwiki.com/index.php?title=GetEnableChildren): JIP LN NVSE
- [`GetEnemyHealthTarget`](https://geckwiki.com/index.php?title=GetEnemyHealthTarget): JIP LN NVSE
- [`GetExteriorCell`](https://geckwiki.com/index.php?title=GetExteriorCell): JIP LN NVSE
- [`GetFormFlag`](https://geckwiki.com/index.php?title=GetFormFlag): JIP LN NVSE, ButcherPete FOSE
- [`GetFormRefs`](https://geckwiki.com/index.php?title=GetFormRefs): JIP LN NVSE
- [`GetHasContact`](https://geckwiki.com/index.php?title=GetHasContact): JIP LN NVSE
- [`GetHasContactBase`](https://geckwiki.com/index.php?title=GetHasContactBase): JIP LN NVSE
- [`GetHasContactType`](https://geckwiki.com/index.php?title=GetHasContactType): JIP LN NVSE
- [`GetHasPhantom`](https://geckwiki.com/index.php?title=GetHasPhantom): JIP LN NVSE
- [`GetHeadingAngleX`](https://geckwiki.com/index.php?title=GetHeadingAngleX): xNVSE
- [`GetInGridInCell`](https://geckwiki.com/index.php?title=GetInGridInCell): xNVSE
- [`GetInteractionDisabled`](https://geckwiki.com/index.php?title=GetInteractionDisabled): JIP LN NVSE
- [`GetInteractionDisabledType`](https://geckwiki.com/index.php?title=GetInteractionDisabledType): JIP LN NVSE
- [`GetIsImmobile`](https://geckwiki.com/index.php?title=GetIsImmobile): JIP LN NVSE
- [`GetIsItem`](https://geckwiki.com/index.php?title=GetIsItem): JIP LN NVSE
- [`GetLinearVelocity`](https://geckwiki.com/index.php?title=GetLinearVelocity): JohnnyGuitar NVSE
- [`GetLinearVelocityAlt`](https://geckwiki.com/index.php?title=GetLinearVelocityAlt): JIP LN NVSE
- [`GetLinkedChildren`](https://geckwiki.com/index.php?title=GetLinkedChildren): JIP LN NVSE
- [`GetLocationName`](https://geckwiki.com/index.php?title=GetLocationName): JohnnyGuitar NVSE
- [`GetMapMarkerHidden`](https://geckwiki.com/index.php?title=GetMapMarkerHidden): JIP LN NVSE
- [`GetMapMarkerName`](https://geckwiki.com/index.php?title=GetMapMarkerName): JIP LN NVSE
- [`GetMapMarkerRep`](https://geckwiki.com/index.php?title=GetMapMarkerRep): JIP LN NVSE
- [`GetMapMarkerTravel`](https://geckwiki.com/index.php?title=GetMapMarkerTravel): JIP LN NVSE
- [`GetMapMarkerType`](https://geckwiki.com/index.php?title=GetMapMarkerType): JIP LN NVSE
- [`GetMaterialPropertyValue`](https://geckwiki.com/index.php?title=GetMaterialPropertyValue): JIP LN NVSE, JIP PP LN NVSE
- [`GetNameOfClass`](https://geckwiki.com/index.php?title=GetNameOfClass): xNVSE
- [`GetNearestNavMeshTriangle`](https://geckwiki.com/index.php?title=GetNearestNavMeshTriangle): JohnnyGuitar NVSE
- [`GetNiBound`](https://geckwiki.com/index.php?title=GetNiBound): JohnnyGuitar NVSE
- [`GetNifBlockFlag`](https://geckwiki.com/index.php?title=GetNifBlockFlag): JIP LN NVSE, ButcherPete FOSE, JIP PP LN NVSE
- [`GetNifBlockNumVerticles`](https://geckwiki.com/index.php?title=GetNifBlockNumVerticles): SUP NVSE
- [`GetNifBlockParentNodes`](https://geckwiki.com/index.php?title=GetNifBlockParentNodes): JIP LN NVSE
- [`GetNifBlockRotation`](https://geckwiki.com/index.php?title=GetNifBlockRotation): JIP LN NVSE, JIP PP LN NVSE
- [`GetNifBlockRotationAlt`](https://geckwiki.com/index.php?title=GetNifBlockRotationAlt): JIP LN NVSE, JIP PP LN NVSE
- [`GetNifBlockScale`](https://geckwiki.com/index.php?title=GetNifBlockScale): JIP LN NVSE, ButcherPete FOSE, JIP PP LN NVSE
- [`GetNifBlockTranslation`](https://geckwiki.com/index.php?title=GetNifBlockTranslation): JIP LN NVSE, JIP PP LN NVSE
- [`GetNifBlockTranslationAlt`](https://geckwiki.com/index.php?title=GetNifBlockTranslationAlt): JIP LN NVSE, JIP PP LN NVSE
- [`GetNiLODLevel`](https://geckwiki.com/index.php?title=GetNiLODLevel): JohnnyGuitar NVSE
- [`GetNiPSysModifierValue`](https://geckwiki.com/index.php?title=GetNiPSysModifierValue): JohnnyGuitar NVSE
- [`GetObjectDimensions`](https://geckwiki.com/index.php?title=GetObjectDimensions): JIP LN NVSE
- [`GetObjectVelocity`](https://geckwiki.com/index.php?title=GetObjectVelocity): JIP LN NVSE
- [`GetOnContactWatch`](https://geckwiki.com/index.php?title=GetOnContactWatch): itr-nvse
- [`GetOwnerOfCell`](https://geckwiki.com/index.php?title=GetOwnerOfCell): JIP LN NVSE
- [`GetP2PRayCastRange`](https://geckwiki.com/index.php?title=GetP2PRayCastRange): JIP LN NVSE
- [`GetParentCellOwner`](https://geckwiki.com/index.php?title=GetParentCellOwner): xNVSE, FOSE
- [`GetParticleEmitterSpawnRate`](https://geckwiki.com/index.php?title=GetParticleEmitterSpawnRate): JohnnyGuitar NVSE
- [`GetPathLength`](https://geckwiki.com/index.php?title=GetPathLength): itr-nvse
- [`GetPCMovedCell`](https://geckwiki.com/index.php?title=GetPCMovedCell): JIP LN NVSE
- [`GetPlayerPerks`](https://geckwiki.com/index.php?title=GetPlayerPerks): JIP LN NVSE
- [`GetPlayerRegions`](https://geckwiki.com/index.php?title=GetPlayerRegions): JIP LN NVSE
- [`GetPointInNavMesh`](https://geckwiki.com/index.php?title=GetPointInNavMesh): JohnnyGuitar NVSE
- [`GetPointRayCastPos`](https://geckwiki.com/index.php?title=GetPointRayCastPos): JIP LN NVSE
- [`GetPosEx`](https://geckwiki.com/index.php?title=GetPosEx): JIP LN NVSE
- [`GetPrimitiveBound`](https://geckwiki.com/index.php?title=GetPrimitiveBound): JIP LN NVSE
- [`GetRaceFlag`](https://geckwiki.com/index.php?title=GetRaceFlag): JohnnyGuitar NVSE
- [`GetRadiationExtraData`](https://geckwiki.com/index.php?title=GetRadiationExtraData): ShowOff xNVSE
- [`GetRawFormIDString`](https://geckwiki.com/index.php?title=GetRawFormIDString): xNVSE
- [`GetRayCastMaterial`](https://geckwiki.com/index.php?title=GetRayCastMaterial): JIP LN NVSE
- [`GetRayCastPos`](https://geckwiki.com/index.php?title=GetRayCastPos): JIP LN NVSE
- [`GetRayCastRef`](https://geckwiki.com/index.php?title=GetRayCastRef): JIP LN NVSE
- [`GetRefActivationPromptOverride`](https://geckwiki.com/index.php?title=GetRefActivationPromptOverride): JohnnyGuitar NVSE
- [`GetRefCloneQueueCount`](https://geckwiki.com/index.php?title=GetRefCloneQueueCount): Vheyes-nvse
- [`GetRefEncounterZone`](https://geckwiki.com/index.php?title=GetRefEncounterZone): JohnnyGuitar NVSE
- [`GetReferenceFlag`](https://geckwiki.com/index.php?title=GetReferenceFlag): JIP LN NVSE
- [`GetRefExteriorDoor`](https://geckwiki.com/index.php?title=GetRefExteriorDoor): itr-nvse
- [`GetRefExtraData`](https://geckwiki.com/index.php?title=GetRefExtraData): JIP LN NVSE
- [`GetRefsSortedByDistance`](https://geckwiki.com/index.php?title=GetRefsSortedByDistance): itr-nvse
- [`GetRefType`](https://geckwiki.com/index.php?title=GetRefType): JIP LN NVSE
- [`GetRegionMapName`](https://geckwiki.com/index.php?title=GetRegionMapName): JohnnyGuitar NVSE
- [`GetRigidBodyMass`](https://geckwiki.com/index.php?title=GetRigidBodyMass): JIP LN NVSE
- `GetStartingAngle`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `GetStartingPos`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`GetSwitchNodeIndex`](https://geckwiki.com/index.php?title=GetSwitchNodeIndex): JohnnyGuitar NVSE
- [`GetTeleportDoor`](https://geckwiki.com/index.php?title=GetTeleportDoor): JIP LN NVSE
- [`GetTerminalMenuItemFlags`](https://geckwiki.com/index.php?title=GetTerminalMenuItemFlags): JohnnyGuitar NVSE
- [`GetWorldspaceEncounterZone`](https://geckwiki.com/index.php?title=GetWorldspaceEncounterZone): JohnnyGuitar NVSE
- [`GetWorldspaceImagespace`](https://geckwiki.com/index.php?title=GetWorldspaceImagespace): JIP LN NVSE
- [`GetWorldspaceNoiseTexture`](https://geckwiki.com/index.php?title=GetWorldspaceNoiseTexture): JIP LN NVSE
- [`GetWorldspaceOffsetScale`](https://geckwiki.com/index.php?title=GetWorldspaceOffsetScale): itr-nvse
- [`GetWorldspaceOffsetX`](https://geckwiki.com/index.php?title=GetWorldspaceOffsetX): itr-nvse
- [`GetWorldspaceOffsetY`](https://geckwiki.com/index.php?title=GetWorldspaceOffsetY): itr-nvse
- [`GetWorldspaceParentWorldspace`](https://geckwiki.com/index.php?title=GetWorldspaceParentWorldspace): JIP LN NVSE
- [`GetWorldspacePersistentCell`](https://geckwiki.com/index.php?title=GetWorldspacePersistentCell): JIP LN NVSE
- [`GetZone`](https://geckwiki.com/index.php?title=GetZone): JIP LN NVSE
- [`GetZoneFlag`](https://geckwiki.com/index.php?title=GetZoneFlag): JIP LN NVSE
- [`GetZoneLevel`](https://geckwiki.com/index.php?title=GetZoneLevel): AnhNVSE
- [`GetZoneMatchLevel`](https://geckwiki.com/index.php?title=GetZoneMatchLevel): AnhNVSE
- [`GetZoneMinLevel`](https://geckwiki.com/index.php?title=GetZoneMinLevel): AnhNVSE
- [`GetZoneOwner`](https://geckwiki.com/index.php?title=GetZoneOwner): AnhNVSE
- [`GetZoneRespawns`](https://geckwiki.com/index.php?title=GetZoneRespawns): ShowOff xNVSE
- [`HasPrimitive`](https://geckwiki.com/index.php?title=HasPrimitive): JIP LN NVSE
- [`HasRuntimeNode`](https://geckwiki.com/index.php?title=HasRuntimeNode): JIP PP LN NVSE
- [`InsertNode`](https://geckwiki.com/index.php?title=InsertNode): JIP LN NVSE, JIP PP LN NVSE
- [`IsAnimPlayingEx`](https://geckwiki.com/index.php?title=IsAnimPlayingEx): JIP LN NVSE
- [`IsCellExpired`](https://geckwiki.com/index.php?title=IsCellExpired): JohnnyGuitar NVSE, Command Extender
- [`IsCellVisited`](https://geckwiki.com/index.php?title=IsCellVisited): JohnnyGuitar NVSE, Command Extender
- [`IsGrabbable`](https://geckwiki.com/index.php?title=IsGrabbable): JIP LN NVSE
- `IsInMyOwnedCell`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`IsMapMarker`](https://geckwiki.com/index.php?title=IsMapMarker): JIP LN NVSE
- [`IsMobile`](https://geckwiki.com/index.php?title=IsMobile): JIP LN NVSE
- `IsMoving`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`IsNifBlockInterpolated`](https://geckwiki.com/index.php?title=IsNifBlockInterpolated): SUP NVSE
- [`IsParentActivateOnly`](https://geckwiki.com/index.php?title=IsParentActivateOnly): JIP LN NVSE
- [`IsPointOnNavmesh`](https://geckwiki.com/index.php?title=IsPointOnNavmesh): itr-nvse
- [`IsRefMidClone`](https://geckwiki.com/index.php?title=IsRefMidClone): Vheyes-nvse
- `IsTurning`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- `IsWaterObject`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`LNGetName`](https://geckwiki.com/index.php?title=LNGetName): JIP LN NVSE
- [`LNSetName`](https://geckwiki.com/index.php?title=LNSetName): JIP LN NVSE
- [`ModelHasBlock`](https://geckwiki.com/index.php?title=ModelHasBlock): JIP LN NVSE, JIP PP LN NVSE
- [`MoveToCell`](https://geckwiki.com/index.php?title=MoveToCell): JIP LN NVSE, ButcherPete FOSE
- [`MoveToContainer`](https://geckwiki.com/index.php?title=MoveToContainer): JIP LN NVSE
- [`MoveToEditorPosition`](https://geckwiki.com/index.php?title=MoveToEditorPosition): JIP LN NVSE
- [`MoveToFadeDelay`](https://geckwiki.com/index.php?title=MoveToFadeDelay): JIP LN NVSE
- [`MoveToGround`](https://geckwiki.com/index.php?title=MoveToGround): itr-nvse
- [`MoveToNode`](https://geckwiki.com/index.php?title=MoveToNode): JIP LN NVSE
- [`MoveToReticle`](https://geckwiki.com/index.php?title=MoveToReticle): JIP LN NVSE
- [`MoveToTerrain`](https://geckwiki.com/index.php?title=MoveToTerrain): itr-nvse
- [`NifBlockGetVerticles`](https://geckwiki.com/index.php?title=NifBlockGetVerticles): SUP NVSE
- [`NifBlockInterpolateRotation`](https://geckwiki.com/index.php?title=NifBlockInterpolateRotation): SUP NVSE
- [`NifBlockInterpolateScale`](https://geckwiki.com/index.php?title=NifBlockInterpolateScale): SUP NVSE
- [`NifBlockInterpolateSetTrait`](https://geckwiki.com/index.php?title=NifBlockInterpolateSetTrait): SUP NVSE
- [`NifBlockInterpolateStop`](https://geckwiki.com/index.php?title=NifBlockInterpolateStop): SUP NVSE
- [`NifBlockInterpolateTranslation`](https://geckwiki.com/index.php?title=NifBlockInterpolateTranslation): SUP NVSE
- [`OnCellEnter`](https://geckwiki.com/index.php?title=OnCellEnter): JIP LN NVSE
- [`OnCellExit`](https://geckwiki.com/index.php?title=OnCellExit): JIP LN NVSE
- [`PlaceAtCell`](https://geckwiki.com/index.php?title=PlaceAtCell): JIP LN NVSE
- `PlayerInRegion`: The game. Its own page is not known here, [this one](https://tes5edit.github.io/fopdoc/FalloutNV/Records/Subrecords/CTDA.html) names it
- [`ProjectExtraCamera`](https://geckwiki.com/index.php?title=ProjectExtraCamera): JIP LN NVSE
- [`PushObject`](https://geckwiki.com/index.php?title=PushObject): JIP LN NVSE
- [`QueueRef3D`](https://geckwiki.com/index.php?title=QueueRef3D): Vheyes-nvse
- [`QueueRefClone`](https://geckwiki.com/index.php?title=QueueRefClone): Vheyes-nvse
- [`QueueRefCloneHard`](https://geckwiki.com/index.php?title=QueueRefCloneHard): Vheyes-nvse
- [`RefHasExtraData`](https://geckwiki.com/index.php?title=RefHasExtraData): JIP LN NVSE
- [`RefHasMapMarker`](https://geckwiki.com/index.php?title=RefHasMapMarker): JIP LN NVSE
- [`RemoveNavmeshobstacle`](https://geckwiki.com/index.php?title=RemoveNavmeshobstacle): JohnnyGuitar NVSE
- [`RemoveNifBlock`](https://geckwiki.com/index.php?title=RemoveNifBlock): JIP LN NVSE, JIP PP LN NVSE
- [`RemoveRefMapMarker`](https://geckwiki.com/index.php?title=RemoveRefMapMarker): JIP LN NVSE
- [`RemoveSUPOnInterpolateFinishEvent`](https://geckwiki.com/index.php?title=RemoveSUPOnInterpolateFinishEvent): SUP NVSE
- [`RenameNifBlock`](https://geckwiki.com/index.php?title=RenameNifBlock): JIP LN NVSE
- [`RotateAroundPoint`](https://geckwiki.com/index.php?title=RotateAroundPoint): JIP LN NVSE
- [`SetAcousticSpace`](https://geckwiki.com/index.php?title=SetAcousticSpace): JohnnyGuitar NVSE
- [`SetAngleEx`](https://geckwiki.com/index.php?title=SetAngleEx): JIP LN NVSE
- [`SetAngularVelocity`](https://geckwiki.com/index.php?title=SetAngularVelocity): JIP LN NVSE
- [`SetAngularVelocityEx`](https://geckwiki.com/index.php?title=SetAngularVelocityEx): JIP LN NVSE
- [`SetAnimSequenceFrequency`](https://geckwiki.com/index.php?title=SetAnimSequenceFrequency): JIP LN NVSE
- [`SetBaseForm`](https://geckwiki.com/index.php?title=SetBaseForm): JIP LN NVSE
- [`SetCellEncounterZone`](https://geckwiki.com/index.php?title=SetCellEncounterZone): JohnnyGuitar NVSE
- [`SetCellNoiseTexture`](https://geckwiki.com/index.php?title=SetCellNoiseTexture): JIP LN NVSE
- [`SetCellWaterForm`](https://geckwiki.com/index.php?title=SetCellWaterForm): JIP LN NVSE
- [`SetCellWaterHeight`](https://geckwiki.com/index.php?title=SetCellWaterHeight): JIP LN NVSE
- [`SetCollisionObjLayerType`](https://geckwiki.com/index.php?title=SetCollisionObjLayerType): JIP LN NVSE
- [`SetCollisionObjProperty`](https://geckwiki.com/index.php?title=SetCollisionObjProperty): JIP LN NVSE
- [`SetEditorID`](https://geckwiki.com/index.php?title=SetEditorID): xNVSE
- [`SetEyeMesh`](https://geckwiki.com/index.php?title=SetEyeMesh): itr-nvse
- [`SetFacegenModelFlag`](https://geckwiki.com/index.php?title=SetFacegenModelFlag): JohnnyGuitar NVSE
- [`SetFormFlag`](https://geckwiki.com/index.php?title=SetFormFlag): JIP LN NVSE, ButcherPete FOSE
- [`SetInteractionDisabled`](https://geckwiki.com/index.php?title=SetInteractionDisabled): JIP LN NVSE
- [`SetInteractionDisabledType`](https://geckwiki.com/index.php?title=SetInteractionDisabledType): JIP LN NVSE
- [`SetLinearVelocity`](https://geckwiki.com/index.php?title=SetLinearVelocity): JIP LN NVSE
- [`SetLinkedReference`](https://geckwiki.com/index.php?title=SetLinkedReference): JIP LN NVSE
- [`SetMapMarkerHidden`](https://geckwiki.com/index.php?title=SetMapMarkerHidden): JIP LN NVSE
- [`SetMapMarkerName`](https://geckwiki.com/index.php?title=SetMapMarkerName): JIP LN NVSE
- [`SetMapMarkerRep`](https://geckwiki.com/index.php?title=SetMapMarkerRep): JIP LN NVSE
- [`SetMapMarkerTravel`](https://geckwiki.com/index.php?title=SetMapMarkerTravel): JIP LN NVSE
- [`SetMapMarkerType`](https://geckwiki.com/index.php?title=SetMapMarkerType): JIP LN NVSE
- [`SetMapMarkerVisible`](https://geckwiki.com/index.php?title=SetMapMarkerVisible): JIP LN NVSE
- [`SetMaterialPropertyValue`](https://geckwiki.com/index.php?title=SetMaterialPropertyValue): JIP LN NVSE
- [`SetNifBlockFlag`](https://geckwiki.com/index.php?title=SetNifBlockFlag): JIP LN NVSE, ButcherPete FOSE
- [`SetNifBlockRotation`](https://geckwiki.com/index.php?title=SetNifBlockRotation): JIP LN NVSE, ButcherPete FOSE, JIP PP LN NVSE
- [`SetNifBlockScale`](https://geckwiki.com/index.php?title=SetNifBlockScale): JIP LN NVSE, ButcherPete FOSE, JIP PP LN NVSE
- [`SetNifBlockTranslation`](https://geckwiki.com/index.php?title=SetNifBlockTranslation): JIP LN NVSE, ButcherPete FOSE, JIP PP LN NVSE
- [`SetNiLODLevel`](https://geckwiki.com/index.php?title=SetNiLODLevel): JohnnyGuitar NVSE
- [`SetNiPSysModifierValue`](https://geckwiki.com/index.php?title=SetNiPSysModifierValue): JohnnyGuitar NVSE
- [`SetOnContactWatch`](https://geckwiki.com/index.php?title=SetOnContactWatch): itr-nvse
- [`SetOnCriticalHitEventHandler`](https://geckwiki.com/index.php?title=SetOnCriticalHitEventHandler): JIP LN NVSE
- [`SetOnHitEventHandler`](https://geckwiki.com/index.php?title=SetOnHitEventHandler): JIP LN NVSE
- [`SetParticleEmitterSpawnRate`](https://geckwiki.com/index.php?title=SetParticleEmitterSpawnRate): JohnnyGuitar NVSE
- [`SetPersistent`](https://geckwiki.com/index.php?title=SetPersistent): JIP LN NVSE
- [`SetPosEx`](https://geckwiki.com/index.php?title=SetPosEx): JIP LN NVSE
- [`SetPrimitiveBound`](https://geckwiki.com/index.php?title=SetPrimitiveBound): JIP LN NVSE
- [`SetRaceFlag`](https://geckwiki.com/index.php?title=SetRaceFlag): JohnnyGuitar NVSE
- [`SetRadiationExtraData`](https://geckwiki.com/index.php?title=SetRadiationExtraData): ShowOff xNVSE
- [`SetRefEncounterZone`](https://geckwiki.com/index.php?title=SetRefEncounterZone): JohnnyGuitar NVSE
- [`SetReferenceFlag`](https://geckwiki.com/index.php?title=SetReferenceFlag): JIP LN NVSE
- [`SetRefExtraData`](https://geckwiki.com/index.php?title=SetRefExtraData): JIP LN NVSE
- [`SetRefName`](https://geckwiki.com/index.php?title=SetRefName): JIP LN NVSE
- [`SetRefrModelPath`](https://geckwiki.com/index.php?title=SetRefrModelPath): JIP LN NVSE
- [`SetRegionMapName`](https://geckwiki.com/index.php?title=SetRegionMapName): JohnnyGuitar NVSE
- [`SetSUPOnInterpolateFinishEvent`](https://geckwiki.com/index.php?title=SetSUPOnInterpolateFinishEvent): SUP NVSE
- [`SetSwitchNodeIndex`](https://geckwiki.com/index.php?title=SetSwitchNodeIndex): JohnnyGuitar NVSE
- [`SetTerminalMenuItemFlags`](https://geckwiki.com/index.php?title=SetTerminalMenuItemFlags): JohnnyGuitar NVSE
- [`SetVelEx`](https://geckwiki.com/index.php?title=SetVelEx): JohnnyGuitar NVSE, Command Extender
- [`SetWorldspaceEncounterZone`](https://geckwiki.com/index.php?title=SetWorldspaceEncounterZone): JohnnyGuitar NVSE
- [`SetWorldspaceImagespace`](https://geckwiki.com/index.php?title=SetWorldspaceImagespace): JIP LN NVSE
- [`SetWorldspaceMapBounds`](https://geckwiki.com/index.php?title=SetWorldspaceMapBounds): hNVSE
- [`SetWorldspaceNoiseTexture`](https://geckwiki.com/index.php?title=SetWorldspaceNoiseTexture): JIP LN NVSE
- [`SetZoneFlag`](https://geckwiki.com/index.php?title=SetZoneFlag): JIP LN NVSE
- [`SetZoneMinLevel`](https://geckwiki.com/index.php?title=SetZoneMinLevel): AnhNVSE
- [`SetZoneOwner`](https://geckwiki.com/index.php?title=SetZoneOwner): AnhNVSE
- [`StampRef`](https://geckwiki.com/index.php?title=StampRef): Vheyes-nvse
- [`SynchronizePosition`](https://geckwiki.com/index.php?title=SynchronizePosition): JIP LN NVSE
- [`ToggleObjectCollision`](https://geckwiki.com/index.php?title=ToggleObjectCollision): JIP LN NVSE
- [`TogglePurgeOnUnload`](https://geckwiki.com/index.php?title=TogglePurgeOnUnload): JIP LN NVSE
