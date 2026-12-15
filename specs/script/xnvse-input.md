---
topic: xnvse-input
system: script
status: draft
---

# xNVSE script functions: keys, mouse buttons and controls

## Scope

The functions of the script extender that read which keys and buttons are down, block and unblock them, fake presses, and read or change which key a game control is bound to, with the numbering of keys and controls they share. The three functions that fake keys in menus are in xnvse-ui. Event handlers for key presses are in the event-handler file.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, DisableControl | https://geckwiki.com/index.php?title=DisableControl | 2026-11-21 |
| GECK Wiki, DisableKey | https://geckwiki.com/index.php?title=DisableKey | 2026-11-21 |
| GECK Wiki, EnableControl | https://geckwiki.com/index.php?title=EnableControl | 2026-11-21 |
| GECK Wiki, EnableKey | https://geckwiki.com/index.php?title=EnableKey | 2026-11-21 |
| GECK Wiki, GetAltControl | https://geckwiki.com/index.php?title=GetAltControl | 2026-11-21 |
| GECK Wiki, GetControl | https://geckwiki.com/index.php?title=GetControl | 2026-11-21 |
| GECK Wiki, GetDisabledKeys | https://geckwiki.com/index.php?title=GetDisabledKeys | 2026-11-21 |
| GECK Wiki, GetKeyPress | https://geckwiki.com/index.php?title=GetKeyPress | 2026-11-21 |
| GECK Wiki, GetMouseButtonPress | https://geckwiki.com/index.php?title=GetMouseButtonPress | 2026-11-21 |
| GECK Wiki, GetNumKeysPressed | https://geckwiki.com/index.php?title=GetNumKeysPressed | 2026-11-21 |
| GECK Wiki, GetNumMouseButtonsPressed | https://geckwiki.com/index.php?title=GetNumMouseButtonsPressed | 2026-11-21 |
| GECK Wiki, GetPressedKeys | https://geckwiki.com/index.php?title=GetPressedKeys | 2026-11-21 |
| GECK Wiki, HoldKey | https://geckwiki.com/index.php?title=HoldKey | 2026-11-21 |
| GECK Wiki, IsControl | https://geckwiki.com/index.php?title=IsControl | 2026-11-21 |
| GECK Wiki, IsControlDisabled | https://geckwiki.com/index.php?title=IsControlDisabled | 2026-11-21 |
| GECK Wiki, IsControlPressed | https://geckwiki.com/index.php?title=IsControlPressed | 2026-11-21 |
| GECK Wiki, IsKeyDisabled | https://geckwiki.com/index.php?title=IsKeyDisabled | 2026-11-21 |
| GECK Wiki, IsKeyPressed | https://geckwiki.com/index.php?title=IsKeyPressed | 2026-11-21 |
| GECK Wiki, ReleaseKey | https://geckwiki.com/index.php?title=ReleaseKey | 2026-11-21 |
| GECK Wiki, SetAltControl | https://geckwiki.com/index.php?title=SetAltControl | 2026-11-21 |
| GECK Wiki, SetControl | https://geckwiki.com/index.php?title=SetControl | 2026-11-21 |
| GECK Wiki, SetIsControl | https://geckwiki.com/index.php?title=SetIsControl | 2026-11-21 |
| GECK Wiki, TapControl | https://geckwiki.com/index.php?title=TapControl | 2026-11-21 |
| GECK Wiki, TapKey | https://geckwiki.com/index.php?title=TapKey | 2026-11-21 |

## Claims

**Numbering**

### C1

- claim: Keys are numbered by DirectX scan code: 1 is Escape, 2 to 11 the digit row from 1 to 0, 16 to 25 the row from Q to P, 28 Enter, 29 left Control, 30 to 38 the row from A to L, 42 left Shift, 44 to 50 the row from Z to M, 54 right Shift, 56 left Alt, 57 the space bar, 58 Caps Lock, 59 to 68 F1 to F10, 87 and 88 F11 and F12.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of the named keys answers to another number in a key query.

### C2

- claim: Further codes: 12 minus, 13 equals, 14 Backspace, 15 Tab, 26 and 27 the two square brackets, 39 semicolon, 40 apostrophe, 41 the console key, 43 backslash, 51 comma, 52 full stop, 53 slash, 69 Num Lock, 70 Scroll Lock.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: One of the named keys answers to another number.

### C3

- claim: The number pad: 71 to 73 are its 7, 8 and 9, 75 to 77 its 4, 5 and 6, 79 to 81 its 1, 2 and 3, 82 its 0, 83 its decimal key, 55 its multiply key, 74 its minus, 78 its plus, 156 its Enter and 181 its divide key.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The number pad's Enter answers to 28.

### C4

- claim: Codes above 128: 157 right Control, 184 right Alt, 199 Home, 200 up, 201 Page Up, 203 left, 205 right, 207 End, 208 down, 209 Page Down, 210 Insert, 211 Delete.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The up arrow answers to another number than 200.

### C5

- claim: The mouse continues the same numbering: 256 left button, 257 right button, 258 middle button, 259 to 263 five further buttons, 264 wheel up, 265 wheel down.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The left mouse button answers to a number below 256 in a key query.

### C6

- claim: Game controls are numbered 0 to 27: 0 forward, 1 backward, 2 left, 3 right, 4 attack, 5 activate, 6 block, 7 ready item, 8 crouch, 9 run, 10 always run, 11 auto-move, 12 jump, 13 toggle point of view, 14 menu mode, 15 rest, 16 V.A.T.S., 17 to 24 hotkeys 1 to 8, 25 quick save, 26 quick load, 27 grab.
- tag: documented
- source: https://geckwiki.com/index.php?title=TapControl
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Control code 13 acts on another control than the point-of-view toggle.

### C7

- claim: Hotkey 2, control code 18, is the key that switches the ammunition type.
- tag: documented
- source: https://geckwiki.com/index.php?title=TapControl
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Tapping control 18 does not switch ammunition.

**Reading what is pressed**

### C8

- claim: `IsKeyPressed` takes scanCode (integer) and an optional integer IgnoreKeyStatus, and returns 1 while that key or mouse button is down, else 0. It came from the Fallout 3 script extender.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsKeyPressed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C9

- claim: Passing 2 as IgnoreKeyStatus makes a query also see a key that a script blocked. Without it, a blocked key reads as not pressed. The pages give only 0 and 2 as values.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsKeyPressed
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetKeyPress (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A blocked key that is physically down reads as pressed without the extra argument.

### C10

- claim: The IgnoreKeyStatus argument of `GetKeyPress` and `GetNumKeysPressed` exists since version 6.4.5.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetKeyPress
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetNumKeysPressed (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that passes the argument compiles on version 6.4.4.

### C11

- claim: `IsControlPressed` takes controlCode (integer) and an optional integer IgnoreControlStatus (2 to include a blocked control, since version 6.4.9), and returns 1 while the key or mouse button bound to that control is down.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsControlPressed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C12

- claim: With JIP LN NVSE present, `IsControlPressed` also answers for the controller button of the control, assuming the default button layout.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsControlPressed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With a controller and JIP LN NVSE, the function stays 0 while the control's default button is held.

### C13

- claim: `GetKeyPress` (short form `gkp`) takes index (integer) and an optional IgnoreKeyStatus, and returns the scan code of the key that is number index among the keys now held down.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetKeyPress
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C14

- claim: `GetNumKeysPressed` (short form `gnkp`) takes an optional IgnoreKeyStatus and returns how many keyboard keys are held down.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumKeysPressed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C15

- claim: `GetPressedKeys` takes an optional IgnoreKeyStatus and returns an array of the scan codes of all keys now held down. It exists since version 6.4.6.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPressedKeys
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C16

- claim: `GetMouseButtonPress` (short form `gmbp`) takes index (integer) and returns the code of the mouse button that is number index among the buttons now held down. The page leaves the return type open.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetMouseButtonPress
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C17

- claim: `GetNumMouseButtonsPressed` (short form `gnmbp`) takes nothing and returns how many mouse buttons are held down.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetNumMouseButtonsPressed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Blocking keys and controls**

### C18

- claim: `DisableKey` (short form `dk`) takes scanCode (integer) and stops the player's presses of that key from reaching the game.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C19

- claim: `EnableKey` (short form `ek`) takes scanCode (integer) and undoes `DisableKey` for that key.
- tag: documented
- source: https://geckwiki.com/index.php?title=EnableKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C20

- claim: `IsKeyDisabled` takes scanCode (integer) and returns 1 when the key is blocked, by `DisableKey` or through `DisableControl`.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsKeyDisabled
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After DisableControl for a control, IsKeyDisabled for the key bound to it returns 0.

### C21

- claim: `DisableControl` (short form `dc`) takes controlCode (integer, 0 to 27) and blocks the key and the mouse button bound to that control.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableControl
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C22

- claim: `EnableControl` (short form `ec`) takes controlCode (integer, 0 to 27) and undoes `DisableControl`.
- tag: documented
- source: https://geckwiki.com/index.php?title=EnableControl
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C23

- claim: `DisableControl`, `EnableControl` and `TapControl` act on keyboard and mouse only; with JIP LN NVSE present they also act on a controller.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableControl
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=EnableControl (saved 2026-11-21); also read https://geckwiki.com/index.php?title=TapControl (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Without JIP LN NVSE, DisableControl stops the controller button of the control.

### C24

- claim: `IsControlDisabled` takes controlCode (integer, 0 to 27) and returns 1 when a script blocked the control with `DisableControl`.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsControlDisabled
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C25

- claim: The page reports a fault of the original with JIP LN NVSE: with a controller connected, `IsControlDisabled` returns the opposite value.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsControlDisabled
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With a controller connected and JIP LN NVSE, the function returns 1 for a blocked control in the original.

### C26

- claim: `GetDisabledKeys` takes nothing and returns an array of the scan codes that are blocked now, by either function. It exists since version 6.4.5.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDisabledKeys
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Faking presses**

### C27

- claim: `TapKey` (short form `tk`) takes scanCode (integer) and makes the game see that key as pressed for one frame.
- tag: documented
- source: https://geckwiki.com/index.php?title=TapKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: The faked press lasts more than one frame.

### C28

- claim: `HoldKey` (short form `hk`) takes scanCode (integer) and makes the game see the key as held, without end, until `ReleaseKey` is called for it. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=HoldKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C29

- claim: `ReleaseKey` (short form `rk`) takes scanCode (integer) and ends a hold started by `HoldKey`. It returns nothing.
- tag: documented
- source: https://geckwiki.com/index.php?title=ReleaseKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C30

- claim: `TapControl` (short form `tc`) takes controlCode (integer, 0 to 27) and taps the key or mouse button bound to that control.
- tag: documented
- source: https://geckwiki.com/index.php?title=TapControl
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

**Bindings**

### C31

- claim: `GetControl` takes controlCode (integer, 0 to 27) and an optional integer controlType, and returns the code bound to that control for that device.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetControl
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C32

- claim: controlType is 0 keyboard, 1 mouse, 2 joystick (partly supported), 3 controller; it exists since version 6.4.6. For 0 and 1 the code is a DirectX scan code, for 3 a controller button code.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetControl
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetControl (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: GetControl with controlType 3 returns a keyboard scan code.

### C33

- claim: `SetControl` takes controlCode (integer, 0 to 27), scanCode (integer) and an optional controlType, and binds that code to the control.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetControl
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C34

- claim: A binding changed by `SetControl` or `SetAltControl` is written to the game's settings file when the player leaves the game.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetControl
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=SetAltControl (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A binding set by script is gone after the game is closed and started again.

### C35

- claim: The page's example gives 256 as the controller button code of the left shoulder button.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetControl
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: Binding controller code 256 binds another button.

### C36

- claim: `GetAltControl` takes controlCode (integer) and returns the mouse button bound to that control.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetAltControl
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C37

- claim: `SetAltControl` takes controlCode (integer) and scanCode (integer) and binds that mouse button code to the control.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetAltControl
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C38

- claim: `SetIsControl` takes scanCode (integer) and isControl (integer) and marks or unmarks a key or mouse button as a control claimed by a mod. Its syntax line gives an integer result, with no meaning stated.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetIsControl
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A script that calls the function as described fails to compile against the original extender, or the call returns a value or has an effect that differs from the description.

### C39

- claim: `IsControl` takes scanCode (integer) and returns 1 when the key is bound to a game control and 2 when a mod marked it with `SetIsControl`. The page does not state the result for a free key; 0 is implied.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsControl
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A key that a mod marked returns 1.

**Compatibility notes**

### C40

- claim: The interface is built on the scan codes of one keyboard programming interface of Windows. A rebuild on another platform keeps the numbers as the script-facing names of keys and maps its own key codes to them; scripts, settings files of mods and menus all store these numbers.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableKey
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A mod's stored key number selects another physical key here than in the original on the same keyboard layout.

## Open questions

- The controller button codes. The pages link a list (Template:Controller_Button_Codes) that is not in the archive; only 256 for the left shoulder button is on a saved page, and the Tweaks readme numbers controller buttons differently (5 Start to 17 left stick).
- Whether the value 1 for IgnoreKeyStatus means anything; the pages show only 0 and 2.
- Whether DisableKey and DisableControl are counted per calling mod or are one shared flag, and whether a block survives a load or a restart.
- Whether a faked press from TapKey or HoldKey is seen by IsKeyPressed and by key event handlers.
- What GetKeyPress returns for an index beyond the number of held keys.
- The opcodes of these functions. The reference pages state none.
