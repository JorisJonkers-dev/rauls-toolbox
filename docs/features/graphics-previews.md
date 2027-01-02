# Previews of the graphics options

Summary: see beside each option of the picture what it does, drawn by the engine itself, with the old value and the new one side by side.

On the settings page of the engine a picture stands beside each option that changes what you see. It is no photograph and
no drawing of an effect: the engine draws the world with the value that you just set. A line parts it. To its left
is the picture that you have, to its right the one that you would get.

![The settings: the options on the left, and on the right a picture of a road at a house, parted by a line. To its left the stones are dull, to its right they shine](../pictures/menu-graphics-preview.jpg)

## State

Built for every option of the picture that is there today. The page is part of the engine, and there is no program yet that plays a
game with it ([engine-settings.md](engine-settings.md)).

## How to use it

1. Open **Settings** in the main menu or in the pause menu, and go to the page **Display** or **Advanced**.
2. Go to an option, such as **God rays**. The preview comes at once.
3. Change the value. "After" follows while you move it.
4. Move the line between "Before" and "After" with the mouse.
5. **Full screen** (F, or the upper button of a controller) shows the same on the whole screen, with as many pixels as the game has.
   Left and right move the line there, and the same key leads back.
6. **Apply** (E, or Select on a controller) keeps what you changed. If you go back without it, everything is as it was.
   **Reset** (R) for one option is tried in the same way. **Reset to defaults** for a whole page asks you first, and counts at once.

## What happens

- **In a game** you see the world around you. It stands still behind the pause, so both pictures are of the same moment.
- **In the main menu** you see a small place that the engine brings along: a ferry landing at a lake of which a pond is left. Each option has
  its own view of it: the far road for anisotropic filtering, a lamp with its wires for anti-aliasing, the sun behind a roof for god
  rays, a street at night for the light distance.
- **One option turns the camera.** For **Motion blur** the camera turns slowly to and fro while the preview is shown, so that you see
  what moves smeared. Both pictures are drawn from the same direction at the same moment of the swing. While **Reduce motion** is on,
  the camera stands still and the page says so.
- **What is too fine for a small picture is enlarged.** Then "Zoom 3x" stands on it. You see a part of the picture of the game, and
  each of its pixels is three times as large. On the whole screen you see all of it, as it is.
- **You try several options, then apply all of them.** "Before" always differs from "After" only in the option that you are on.
- **The time of the graphics card** stands below the preview: with the value from before and with the new one. It is measured on your
  machine, for the preview. The game has more pixels than the preview on the page, so look at the full screen for the time of the
  game. Where a value needs more or less memory of the graphics card, **Video memory** says so: what the whole program has with the
  value from before, and with the new one.
- **Some options do nothing without another one.** Then the page says what they need, such as "Requires: Real sky: On".
- **An option that counts only after a restart** has no preview of the new value, and the page says when it counts.
- **An option that does not change the picture**, such as a volume, counts at once as before and has a photograph beside it.
- **With the files of your own game** the preview has the same place and the same size, with the letters, the colour and the lines of
  that game, also on the whole screen.
- **When you chose Original as the menu style**, or a mod brings the settings, they stand as in that file, and the preview is where the
  file has nothing: on a wide screen at the left of the options, as high as their first line, and on a 4:3 screen above them. Its buttons
  and what it costs stand below it. It is smaller there, so **Full screen** helps more.
- **The preview costs nothing when it is not seen.** The world is drawn once in each frame, as in the game, and not at all while
  you are on an option without a preview.

## Limits and known faults

- On a small screen there is no room beside the options, and so there is no preview. Then an option counts at once.
- The first time that you go to an option, the new picture can take a moment, until your graphics card has its shaders.
- A driver that measures no times shows none, and one that keeps no count of its memory shows no memory.

## Where it lives

- Crates: [`nvengine-wgpu-preview`](../../engine/crates/nvengine-wgpu-preview/README.md) draws it,
  [`nvengine-ui`](../../engine/crates/nvengine-ui/README.md) has the page, and
  [`nvengine-settings`](../../engine/crates/nvengine-settings/README.md) keeps apart what is tried and what is chosen.
- Design: [graphics.md](../design/graphics.md).
- Tests: `engine/crates/nvengine-wgpu-preview/tests/drawn.rs`.
