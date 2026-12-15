---
topic: jip-input-and-math
system: script
status: draft
---

# JIP LN NVSE script functions: controller, controls, mouse and fast arithmetic

## Scope

The functions of the JIP LN plugin that read a game controller, disable or fake its buttons, triggers and sticks, hold game controls, limit mouse movement, and the fast trigonometry and distance functions. Many came from the Lutana plugin that JIP LN absorbed. The controller's event handlers are in jip-scripts-and-events.

## Sources

Pages read for this file. Each is cited by its live address; the saved copy is in the private
archive ([docs/source-archive.md](../../docs/source-archive.md)). Nothing is quoted from them.

| Page | Address | Saved |
| --- | --- | --- |
| GECK Wiki, GetController | https://geckwiki.com/index.php?title=GetController | 2026-11-21 |
| GECK Wiki, GetPressedButtons | https://geckwiki.com/index.php?title=GetPressedButtons | 2026-11-21 |
| GECK Wiki, OnButtonDown | https://geckwiki.com/index.php?title=OnButtonDown | 2026-11-21 |
| GECK Wiki, IsButtonPressed | https://geckwiki.com/index.php?title=IsButtonPressed | 2026-11-21 |
| GECK Wiki, GetLeftStickX | https://geckwiki.com/index.php?title=GetLeftStickX | 2026-11-21 |
| GECK Wiki, GetLeftStickY | https://geckwiki.com/index.php?title=GetLeftStickY | 2026-11-21 |
| GECK Wiki, GetRightStickX | https://geckwiki.com/index.php?title=GetRightStickX | 2026-11-21 |
| GECK Wiki, GetRightStickY | https://geckwiki.com/index.php?title=GetRightStickY | 2026-11-21 |
| GECK Wiki, GetLeftTrigger | https://geckwiki.com/index.php?title=GetLeftTrigger | 2026-11-21 |
| GECK Wiki, GetRightTrigger | https://geckwiki.com/index.php?title=GetRightTrigger | 2026-11-21 |
| GECK Wiki, GetDeadZoneLS | https://geckwiki.com/index.php?title=GetDeadZoneLS | 2026-11-21 |
| GECK Wiki, GetDeadZoneRS | https://geckwiki.com/index.php?title=GetDeadZoneRS | 2026-11-21 |
| GECK Wiki, SetDeadZoneLS | https://geckwiki.com/index.php?title=SetDeadZoneLS | 2026-11-21 |
| GECK Wiki, SetDeadZoneRS | https://geckwiki.com/index.php?title=SetDeadZoneRS | 2026-11-21 |
| GECK Wiki, DisableButton | https://geckwiki.com/index.php?title=DisableButton | 2026-11-21 |
| GECK Wiki, EnableButton | https://geckwiki.com/index.php?title=EnableButton | 2026-11-21 |
| GECK Wiki, IsButtonDisabled | https://geckwiki.com/index.php?title=IsButtonDisabled | 2026-11-21 |
| GECK Wiki, DisableTrigger | https://geckwiki.com/index.php?title=DisableTrigger | 2026-11-21 |
| GECK Wiki, EnableTrigger | https://geckwiki.com/index.php?title=EnableTrigger | 2026-11-21 |
| GECK Wiki, IsTriggerDisabled | https://geckwiki.com/index.php?title=IsTriggerDisabled | 2026-11-21 |
| GECK Wiki, SetStickDisabled | https://geckwiki.com/index.php?title=SetStickDisabled | 2026-11-21 |
| GECK Wiki, IsStickDisabled | https://geckwiki.com/index.php?title=IsStickDisabled | 2026-11-21 |
| GECK Wiki, HoldButton | https://geckwiki.com/index.php?title=HoldButton | 2026-11-21 |
| GECK Wiki, ReleaseButton | https://geckwiki.com/index.php?title=ReleaseButton | 2026-11-21 |
| GECK Wiki, IsButtonHeld | https://geckwiki.com/index.php?title=IsButtonHeld | 2026-11-21 |
| GECK Wiki, HoldTrigger | https://geckwiki.com/index.php?title=HoldTrigger | 2026-11-21 |
| GECK Wiki, ReleaseTrigger | https://geckwiki.com/index.php?title=ReleaseTrigger | 2026-11-21 |
| GECK Wiki, IsTriggerHeld | https://geckwiki.com/index.php?title=IsTriggerHeld | 2026-11-21 |
| GECK Wiki, TapButton | https://geckwiki.com/index.php?title=TapButton | 2026-11-21 |
| GECK Wiki, TapTrigger | https://geckwiki.com/index.php?title=TapTrigger | 2026-11-21 |
| GECK Wiki, HoldControl | https://geckwiki.com/index.php?title=HoldControl | 2026-11-21 |
| GECK Wiki, ReleaseControl | https://geckwiki.com/index.php?title=ReleaseControl | 2026-11-21 |
| GECK Wiki, ToggleMouseMovement | https://geckwiki.com/index.php?title=ToggleMouseMovement | 2026-11-21 |
| GECK Wiki, ToggleVanityWheel | https://geckwiki.com/index.php?title=ToggleVanityWheel | 2026-11-21 |
| GECK Wiki, Fsin | https://geckwiki.com/index.php?title=Fsin | 2026-11-21 |
| GECK Wiki, Fcos | https://geckwiki.com/index.php?title=Fcos | 2026-11-21 |
| GECK Wiki, Ftan | https://geckwiki.com/index.php?title=Ftan | 2026-11-21 |
| GECK Wiki, Fasin | https://geckwiki.com/index.php?title=Fasin | 2026-11-21 |
| GECK Wiki, Facos | https://geckwiki.com/index.php?title=Facos | 2026-11-21 |
| GECK Wiki, Fatan | https://geckwiki.com/index.php?title=Fatan | 2026-11-21 |
| GECK Wiki, Fatan2 | https://geckwiki.com/index.php?title=Fatan2 | 2026-11-21 |
| GECK Wiki, Fsqrt | https://geckwiki.com/index.php?title=Fsqrt | 2026-11-21 |
| GECK Wiki, GetDistance2D | https://geckwiki.com/index.php?title=GetDistance2D | 2026-11-21 |
| GECK Wiki, GetDistance3D | https://geckwiki.com/index.php?title=GetDistance3D | 2026-11-21 |

## Claims

**Reading the controller**

### C1

- claim: `GetController` takes nothing and returns 1 when a controller is connected and enabled, 0 when not.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetController
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With a controller connected and enabled the call returns 0.

### C2

- claim: `GetPressedButtons` takes nothing and returns one integer with a bit set for each controller button that is down, using the button codes listed for the button events in jip-scripts-and-events. Comparing the result with a sum of codes tests for exactly those buttons; masking it tests for some of them.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetPressedButtons
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=OnButtonDown (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With only button A down the call returns a number other than 4096.

### C3

- claim: `IsButtonPressed` takes an integer of button codes and returns 1 when that button is down. It also serves as a condition. The page does not say whether a sum of codes needs all or any of the buttons.
- tag: documented
- source: https://geckwiki.com/index.php?title=IsButtonPressed
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With button A down the call with 4096 returns 0.

### C4

- claim: `GetLeftStickX` (short form `GetLSX`), `GetLeftStickY` (`GetLSY`), `GetRightStickX` (`GetRSX`) and `GetRightStickY` (`GetRSY`) take nothing and return the position of that stick on that axis as a float from -1 to 1. They also serve as conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLeftStickX
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetLeftStickY (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRightStickX (saved 2026-11-21), https://geckwiki.com/index.php?title=GetRightStickY (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A stick pushed fully to one side returns a number beyond that range.

### C5

- claim: `GetLeftTrigger` (short form `GetLTr`) and `GetRightTrigger` (`GetRTr`) take nothing and return how far that trigger is pulled as a float from 0 to 1. They also serve as conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetLeftTrigger
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetRightTrigger (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A trigger at rest returns a number other than 0.

### C6

- claim: `GetDeadZoneLS` and `GetDeadZoneRS` take nothing and return the dead zone of the left and the right stick, a float between 0 and 1. `SetDeadZoneLS` and `SetDeadZoneRS` take deadZone (float, 0.1 to 0.9) and set it.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDeadZoneLS
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetDeadZoneRS (saved 2026-11-21), https://geckwiki.com/index.php?title=SetDeadZoneLS (saved 2026-11-21), https://geckwiki.com/index.php?title=SetDeadZoneRS (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After setting 0.5 the getter returns another number.

**Disabling and faking controller input**

### C7

- claim: `DisableButton` takes an integer of button codes and stops the game from seeing those buttons; script functions still see them. `EnableButton` takes the same and lifts it. Several buttons can be named in one call by adding their codes. `IsButtonDisabled` takes a button code and returns 1 when the button is disabled; it also serves as a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableButton
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=EnableButton (saved 2026-11-21), https://geckwiki.com/index.php?title=IsButtonDisabled (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: While a button is disabled, `GetPressedButtons` no longer reports it.

### C8

- claim: `DisableTrigger` takes a trigger code and stops the game from seeing that trigger, while script functions still see it. `EnableTrigger` lifts it. `IsTriggerDisabled` takes a trigger code and returns 1 when it is disabled, also as a condition. Trigger codes: 0 the left trigger, 1 the right.
- tag: documented
- source: https://geckwiki.com/index.php?title=DisableTrigger
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=EnableTrigger (saved 2026-11-21), https://geckwiki.com/index.php?title=IsTriggerDisabled (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: While a trigger is disabled, `GetLeftTrigger` returns 0 for a pulled trigger.

### C9

- claim: `SetStickDisabled` takes rightStick (0 the left stick, 1 the right) and setDisabled (flag) and disables or enables that stick. `IsStickDisabled` takes rightStick and returns 1 when that stick is disabled.
- tag: documented
- source: https://geckwiki.com/index.php?title=SetStickDisabled
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=IsStickDisabled (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After disabling the right stick the query for the left stick returns 1.

### C10

- claim: `HoldButton` takes a button code and makes the game see that button as pressed until `ReleaseButton` is called with the same code. `IsButtonHeld` takes a button code and returns 1 when the button is held by `HoldButton`; a button the player holds does not count. It also serves as a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=HoldButton
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ReleaseButton (saved 2026-11-21), https://geckwiki.com/index.php?title=IsButtonHeld (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `IsButtonHeld` returns 1 for a button that only the player holds down.

### C11

- claim: `HoldTrigger` takes a trigger code and makes the game see that trigger as pulled until `ReleaseTrigger` is called with it. `IsTriggerHeld` takes a trigger code and returns 1 when the trigger is held by `HoldTrigger`, also as a condition.
- tag: documented
- source: https://geckwiki.com/index.php?title=HoldTrigger
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ReleaseTrigger (saved 2026-11-21), https://geckwiki.com/index.php?title=IsTriggerHeld (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `ReleaseTrigger` the query still returns 1.

### C12

- claim: `TapButton` takes an integer of button codes and makes the game see those buttons as pressed for one frame; codes can be added for several buttons. `TapTrigger` takes leftOrRight (0 left, 1 right) and does the same for a trigger.
- tag: documented
- source: https://geckwiki.com/index.php?title=TapButton
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=TapTrigger (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: A tapped button still counts as pressed ten frames later.

**Controls and mouse**

### C13

- claim: `HoldControl` takes ctrlID (integer, a control code of the game: the numbering of the game's rebindable controls) and makes the game see that control as pressed without end. `ReleaseControl` takes the same code and ends it.
- tag: documented
- source: https://geckwiki.com/index.php?title=HoldControl
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=ReleaseControl (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: After `HoldControl` for the forward control the player stands still.

### C14

- claim: `ToggleMouseMovement` takes an optional integer movementFlag: 0 no mouse movement, 1 horizontal only, 2 vertical only, 3 both. It sets which directions of mouse movement the game accepts and returns the state. Without the argument it changes nothing and returns the current state.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleMouseMovement
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With 1 set, moving the mouse up still tilts the view.

### C15

- claim: `ToggleVanityWheel` takes an optional flag and sets whether the mouse wheel moves the third-person camera nearer and farther. It returns the state; without the argument it only reports it.
- tag: documented
- source: https://geckwiki.com/index.php?title=ToggleVanityWheel
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: With 0 set, the wheel still moves the camera.

**Fast arithmetic**

### C16

- claim: `fsin`, `fcos` and `ftan` take an angle in degrees (float) and return its sine, cosine or tangent as an approximation that is right to six decimal places or better. They are meant as faster replacements for the game's and the extender's functions of the same purpose.
- tag: documented
- source: https://geckwiki.com/index.php?title=Fsin
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Fcos (saved 2026-11-21), https://geckwiki.com/index.php?title=Ftan (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `fsin 30` differs from 0.5 at the fourth decimal.

### C17

- claim: `fasin`, `facos` and `fatan` take a float and return the angle, in degrees, whose sine, cosine or tangent it is: the principal value, as an approximation right to six decimal places or better. `fatan` cannot tell opposite quadrants apart, since it sees only the ratio.
- tag: documented
- source: https://geckwiki.com/index.php?title=Fasin
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=Facos (saved 2026-11-21), https://geckwiki.com/index.php?title=Fatan (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `facos 0.5` differs from 60 at the fourth decimal.

### C18

- claim: `fatan2` takes y and x (floats) and returns the angle in degrees whose tangent is y divided by x, using the signs of both to choose the quadrant, to the same accuracy.
- tag: documented
- source: https://geckwiki.com/index.php?title=Fatan2
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `fatan2 -1 -1` returns 45.

### C19

- claim: `fsqrt` takes a float and returns its square root, computed fast. The page gives no accuracy.
- tag: documented
- source: https://geckwiki.com/index.php?title=Fsqrt
- method: read; page saved 2026-11-21
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: `fsqrt 16` returns a number far from 4.

### C20

- claim: `GetDistance3D` is called on a reference, takes another reference and returns the distance between them in game units. `GetDistance2D` is the same without the height difference. Both also serve as conditions.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDistance2D
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetDistance3D (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For two references one above the other, `GetDistance2D` returns their height difference.

### C21

- claim: When a reference is not valid, or the two are not in the same loaded cell or worldspace, both distance functions return the largest single-precision float, about 3.4e38. The page says the game's own distance function crashes in that case and these do not.
- tag: documented
- source: https://geckwiki.com/index.php?title=GetDistance2D
- method: read; page saved 2026-11-21; also read https://geckwiki.com/index.php?title=GetDistance3D (saved 2026-11-21)
- tried: rung 1
- date: 2026-12-14
- by: JorisJonkers-dev
- confidence: medium
- falsified-by: For a reference in an unloaded cell the call returns 0.

## Open questions

- Whether `IsButtonPressed` with a sum of codes needs all buttons or any.
- Whether faked and held input is seen by the script functions that read input.
- Whether disabled buttons, held controls and mouse limits are reset on a load.
- The opcodes of these functions. The reference pages state none.
