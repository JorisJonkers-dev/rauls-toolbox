# Input: keys, controller, hotkeys

Written from the rows of [nvdata-script](../../crates/nvdata-script/README.md). Do not edit this page: change a row and run `UPDATE_GOLDEN=1 cargo nextest run -p nvdata-script the_overview_page_is_up_to_date`.

How to read an entry is on the [first page](README.md), and [every name](names.md) is on a page of its own.

## Functions

### DisableControl

Blocks the key and the mouse button bound to a control.

- **Name:** `disableControl` in Luau, `disable_control` in Python, Ruby and Rust
- **Other old names:** `dc`
- **Parameters:**
  - `controlCode` (`control_code` in Python, Ruby and Rust): `int`
- **Returns:** `nothing`
- **Permission:** `input.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=DisableControl))

### DisableKey

Stops the presses of a key from reaching the game.

- **Name:** `disableKey` in Luau, `disable_key` in Python, Ruby and Rust
- **Other old names:** `dk`
- **Parameters:**
  - `scanCode` (`scan_code` in Python, Ruby and Rust): `int`
- **Returns:** `nothing`
- **Permission:** `input.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=DisableKey))

### DisablePlayerControls

Not described yet: known from the calls in the scripts of the games.

- **Name:** `disablePlayerControls` in Luau, `disable_player_controls` in Python, Ruby and Rust
- **Parameters:**
  - `number_1` (`number1` in Luau): `int`. It may be left out
  - `number_2` (`number2` in Luau): `int`. It may be left out
  - `number_3` (`number3` in Luau): `int`. It may be left out
  - `number_4` (`number4` in Luau): `int`. It may be left out
  - `number_5` (`number5` in Luau): `int`. It may be left out
  - `number_6` (`number6` in Luau): `int`. It may be left out
  - `number_7` (`number7` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=IsPlayerLookingAround))

### EnableControl

Lets a control through again after DisableControl.

- **Name:** `enableControl` in Luau, `enable_control` in Python, Ruby and Rust
- **Other old names:** `ec`
- **Parameters:**
  - `controlCode` (`control_code` in Python, Ruby and Rust): `int`
- **Returns:** `nothing`
- **Permission:** `input.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=EnableControl))

### EnableKey

Lets a key through again after DisableKey.

- **Name:** `enableKey` in Luau, `enable_key` in Python, Ruby and Rust
- **Other old names:** `ek`
- **Parameters:**
  - `scanCode` (`scan_code` in Python, Ruby and Rust): `int`
- **Returns:** `nothing`
- **Permission:** `input.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=EnableKey))

### EnablePlayerControls

Not described yet: known from the calls in the scripts of the games.

- **Name:** `enablePlayerControls` in Luau, `enable_player_controls` in Python, Ruby and Rust
- **Parameters:**
  - `number_1` (`number1` in Luau): `int`. It may be left out
  - `number_2` (`number2` in Luau): `int`. It may be left out
  - `number_3` (`number3` in Luau): `int`. It may be left out
  - `number_4` (`number4` in Luau): `int`. It may be left out
  - `number_5` (`number5` in Luau): `int`. It may be left out
  - `number_6` (`number6` in Luau): `int`. It may be left out
  - `number_7` (`number7` in Luau): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=ToggleVanityWheel))

### GetAltControl

Returns the mouse button bound to a control.

- **Name:** `getAltControl` in Luau, `get_alt_control` in Python, Ruby and Rust
- **Parameters:**
  - `controlCode` (`control_code` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** `input.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetAltControl))

### GetButtonPressed

Not described yet: known from the calls in the scripts of the games.

- **Name:** `getButtonPressed` in Luau, `get_button_pressed` in Python, Ruby and Rust
- **Parameters:** none
- **Returns:** `any`
- **Permission:** a code mod cannot call it, because nobody has said yet whether it reads or writes
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** The game ([page](https://geckwiki.com/index.php?title=MessageBoxEx))

### GetControl

Returns the key or button code bound to a control. The optional controlType, added in version 6.4.6, chooses the device.

- **Name:** `getControl` in Luau, `get_control` in Python, Ruby and Rust
- **Parameters:**
  - `controlCode` (`control_code` in Python, Ruby and Rust): `int`
  - `controlType` (`control_type` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** `input.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetControl))

### GetKeyPress

Returns the scan code of one of the keys held down now, chosen by its number among them.

- **Name:** `getKeyPress` in Luau, `get_key_press` in Python, Ruby and Rust
- **Other old names:** `gkp`
- **Parameters:**
  - `index`: `int`
  - `IgnoreKeyStatus` (`ignoreKeyStatus` in Luau, `ignore_key_status` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** `input.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetKeyPress))

### GetNumKeysPressed

Returns how many keys of the keyboard are held down now.

- **Name:** `getNumKeysPressed` in Luau, `get_num_keys_pressed` in Python, Ruby and Rust
- **Other old names:** `gnkp`
- **Parameters:**
  - `IgnoreKeyStatus` (`ignoreKeyStatus` in Luau, `ignore_key_status` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** `input.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetNumKeysPressed))

### GetNumMouseButtonsPressed

Returns how many mouse buttons are held down now.

- **Name:** `getNumMouseButtonsPressed` in Luau, `get_num_mouse_buttons_pressed` in Python, Ruby and Rust
- **Other old names:** `gnmbp`
- **Parameters:** none
- **Returns:** `int`
- **Permission:** `input.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=GetNumMouseButtonsPressed))

### HoldKey

Makes the game see a key as held down until ReleaseKey is called for it.

- **Name:** `holdKey` in Luau, `hold_key` in Python, Ruby and Rust
- **Other old names:** `hk`
- **Parameters:**
  - `scanCode` (`scan_code` in Python, Ruby and Rust): `int`
- **Returns:** `nothing`
- **Permission:** `input.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=HoldKey))

### IsControl

Returns 1 when a key is bound to a control of the game, and 2 when a mod marked it as a control.

- **Name:** `isControl` in Luau, `is_control` in Python, Ruby and Rust
- **Parameters:**
  - `scanCode` (`scan_code` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** `input.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsControl))

### IsControlDisabled

Returns 1 when a script blocked a control with DisableControl.

- **Name:** `isControlDisabled` in Luau, `is_control_disabled` in Python, Ruby and Rust
- **Parameters:**
  - `controlCode` (`control_code` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** `input.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsControlDisabled))

### IsControlPressed

Returns 1 while the key or mouse button bound to a control is down.

- **Name:** `isControlPressed` in Luau, `is_control_pressed` in Python, Ruby and Rust
- **Parameters:**
  - `controlCode` (`control_code` in Python, Ruby and Rust): `int`
  - `IgnoreControlStatus` (`ignoreControlStatus` in Luau, `ignore_control_status` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** `input.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsControlPressed))

### IsKeyDisabled

Returns 1 when a key is blocked, by DisableKey or through DisableControl.

- **Name:** `isKeyDisabled` in Luau, `is_key_disabled` in Python, Ruby and Rust
- **Parameters:**
  - `scanCode` (`scan_code` in Python, Ruby and Rust): `int`
- **Returns:** `int`
- **Permission:** `input.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsKeyDisabled))

### IsKeyPressed

Returns 1 while a key or mouse button is down.

- **Name:** `isKeyPressed` in Luau, `is_key_pressed` in Python, Ruby and Rust
- **Parameters:**
  - `scanCode` (`scan_code` in Python, Ruby and Rust): `int`
  - `IgnoreKeyStatus` (`ignoreKeyStatus` in Luau, `ignore_key_status` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `int`
- **Permission:** `input.read`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=IsKeyPressed))

### ReleaseKey

Ends the hold that HoldKey began for a key.

- **Name:** `releaseKey` in Luau, `release_key` in Python, Ruby and Rust
- **Other old names:** `rk`
- **Parameters:**
  - `scanCode` (`scan_code` in Python, Ruby and Rust): `int`
- **Returns:** `nothing`
- **Permission:** `input.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=ReleaseKey))

### SetAltControl

Binds a mouse button code to a control. The binding goes to the settings file of the game when the player leaves the game.

- **Name:** `setAltControl` in Luau, `set_alt_control` in Python, Ruby and Rust
- **Parameters:**
  - `controlCode` (`control_code` in Python, Ruby and Rust): `int`
  - `scanCode` (`scan_code` in Python, Ruby and Rust): `int`
- **Returns:** `nothing`
- **Permission:** `input.write` and `settings.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetAltControl))

### SetControl

Binds a key or button code to a control. The binding goes to the settings file of the game when the player leaves the game.

- **Name:** `setControl` in Luau, `set_control` in Python, Ruby and Rust
- **Parameters:**
  - `controlCode` (`control_code` in Python, Ruby and Rust): `int`
  - `scanCode` (`scan_code` in Python, Ruby and Rust): `int`
  - `controlType` (`control_type` in Python, Ruby and Rust): `int`. It may be left out
- **Returns:** `nothing`
- **Permission:** `input.write` and `settings.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=SetControl))

### TapControl

Taps the key or mouse button bound to a control.

- **Name:** `tapControl` in Luau, `tap_control` in Python, Ruby and Rust
- **Other old names:** `tc`
- **Parameters:**
  - `controlCode` (`control_code` in Python, Ruby and Rust): `int`
- **Returns:** `nothing`
- **Permission:** `input.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=TapControl))

### TapKey

Makes the game see a key as pressed for one frame.

- **Name:** `tapKey` in Luau, `tap_key` in Python, Ruby and Rust
- **Other old names:** `tk`
- **Parameters:**
  - `scanCode` (`scan_code` in Python, Ruby and Rust): `int`
- **Returns:** `nothing`
- **Permission:** `input.write`
- **Works:** **no**. It has no code behind it yet, and a call gives the error `NoBody`
- **From:** xNVSE ([page](https://geckwiki.com/index.php?title=TapKey))

## Not described yet

Nobody has written down here what these take and what they return. The link leads to the public page of each. None of them works yet.

- [`ClearAllHotkeys`](https://geckwiki.com/index.php?title=ClearAllHotkeys): JIP LN NVSE
- [`ClearHotkey`](https://geckwiki.com/index.php?title=ClearHotkey): xNVSE, ButcherPete FOSE
- [`DisableButton`](https://geckwiki.com/index.php?title=DisableButton): JIP LN NVSE, Command Extender
- [`DisableKeyEx`](https://geckwiki.com/index.php?title=DisableKeyEx): itr-nvse
- [`DisableTrigger`](https://geckwiki.com/index.php?title=DisableTrigger): JIP LN NVSE, Command Extender
- [`EnableButton`](https://geckwiki.com/index.php?title=EnableButton): JIP LN NVSE, Command Extender
- [`EnableKeyEx`](https://geckwiki.com/index.php?title=EnableKeyEx): itr-nvse
- [`EnableTrigger`](https://geckwiki.com/index.php?title=EnableTrigger): JIP LN NVSE, Command Extender
- [`FakeMouseMovement`](https://geckwiki.com/index.php?title=FakeMouseMovement): SUP NVSE
- [`GetControlCodeByID`](https://geckwiki.com/index.php?title=GetControlCodeByID): JIP PP LN NVSE
- [`GetController`](https://geckwiki.com/index.php?title=GetController): JIP LN NVSE, Command Extender
- [`GetDeadZoneLS`](https://geckwiki.com/index.php?title=GetDeadZoneLS): JIP LN NVSE, Command Extender
- [`GetDeadZoneRS`](https://geckwiki.com/index.php?title=GetDeadZoneRS): JIP LN NVSE, Command Extender
- [`GetDisabledKeys`](https://geckwiki.com/index.php?title=GetDisabledKeys): xNVSE
- [`GetHotkeyItem`](https://geckwiki.com/index.php?title=GetHotkeyItem): xNVSE, FOSE
- [`GetHotkeySlot`](https://geckwiki.com/index.php?title=GetHotkeySlot): JohnnyGuitar NVSE
- [`GetLeftStickX`](https://geckwiki.com/index.php?title=GetLeftStickX): JIP LN NVSE, Command Extender
- [`GetLeftStickY`](https://geckwiki.com/index.php?title=GetLeftStickY): JIP LN NVSE, Command Extender
- [`GetLeftTrigger`](https://geckwiki.com/index.php?title=GetLeftTrigger): JIP LN NVSE, Command Extender
- [`GetMouseButtonPress`](https://geckwiki.com/index.php?title=GetMouseButtonPress): xNVSE, FOSE
- [`GetPressedButtons`](https://geckwiki.com/index.php?title=GetPressedButtons): JIP LN NVSE, Command Extender
- [`GetPressedKeys`](https://geckwiki.com/index.php?title=GetPressedKeys): xNVSE
- [`GetRightStickX`](https://geckwiki.com/index.php?title=GetRightStickX): JIP LN NVSE, Command Extender
- [`GetRightStickY`](https://geckwiki.com/index.php?title=GetRightStickY): JIP LN NVSE, Command Extender
- [`GetRightTrigger`](https://geckwiki.com/index.php?title=GetRightTrigger): JIP LN NVSE, Command Extender
- [`HoldButton`](https://geckwiki.com/index.php?title=HoldButton): JIP LN NVSE, Command Extender
- [`HoldControl`](https://geckwiki.com/index.php?title=HoldControl): JIP LN NVSE
- [`HoldTrigger`](https://geckwiki.com/index.php?title=HoldTrigger): JIP LN NVSE, Command Extender
- [`IsButtonDisabled`](https://geckwiki.com/index.php?title=IsButtonDisabled): JIP LN NVSE, Command Extender
- [`IsButtonHeld`](https://geckwiki.com/index.php?title=IsButtonHeld): JIP LN NVSE, Command Extender
- [`IsButtonPressed`](https://geckwiki.com/index.php?title=IsButtonPressed): JIP LN NVSE, Command Extender
- [`IsStickDisabled`](https://geckwiki.com/index.php?title=IsStickDisabled): JIP LN NVSE
- [`IsTriggerDisabled`](https://geckwiki.com/index.php?title=IsTriggerDisabled): JIP LN NVSE, Command Extender
- [`IsTriggerHeld`](https://geckwiki.com/index.php?title=IsTriggerHeld): JIP LN NVSE, Command Extender
- [`MenuHoldKey`](https://geckwiki.com/index.php?title=MenuHoldKey): xNVSE, FOSE
- [`MenuReleaseKey`](https://geckwiki.com/index.php?title=MenuReleaseKey): xNVSE, FOSE
- [`MenuTapKey`](https://geckwiki.com/index.php?title=MenuTapKey): xNVSE, FOSE
- [`ReleaseButton`](https://geckwiki.com/index.php?title=ReleaseButton): JIP LN NVSE, Command Extender
- [`ReleaseControl`](https://geckwiki.com/index.php?title=ReleaseControl): JIP LN NVSE
- [`ReleaseTrigger`](https://geckwiki.com/index.php?title=ReleaseTrigger): JIP LN NVSE, Command Extender
- [`RestoreHotkeys`](https://geckwiki.com/index.php?title=RestoreHotkeys): JIP LN NVSE
- [`SaveHotkeys`](https://geckwiki.com/index.php?title=SaveHotkeys): JIP LN NVSE
- [`SetDeadZoneLS`](https://geckwiki.com/index.php?title=SetDeadZoneLS): JIP LN NVSE, Command Extender
- [`SetDeadZoneRS`](https://geckwiki.com/index.php?title=SetDeadZoneRS): JIP LN NVSE, Command Extender
- [`SetHotkey`](https://geckwiki.com/index.php?title=SetHotkey): JIP LN NVSE
- [`SetHotkeyItem`](https://geckwiki.com/index.php?title=SetHotkeyItem): xNVSE, ButcherPete FOSE
- [`SetIsControl`](https://geckwiki.com/index.php?title=SetIsControl): xNVSE, FOSE
- [`SetStickDisabled`](https://geckwiki.com/index.php?title=SetStickDisabled): JIP LN NVSE
- [`TapButton`](https://geckwiki.com/index.php?title=TapButton): JIP LN NVSE, Command Extender
- [`TapTrigger`](https://geckwiki.com/index.php?title=TapTrigger): JIP LN NVSE, Command Extender
- [`ToggleMouseMovement`](https://geckwiki.com/index.php?title=ToggleMouseMovement): JIP LN NVSE
- [`ToggleVanityWheel`](https://geckwiki.com/index.php?title=ToggleVanityWheel): JIP LN NVSE
