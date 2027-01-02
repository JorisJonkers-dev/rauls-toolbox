# nvengine-wgpu-screen

What is added to the picture through the camera: smoother edges, a glow, an eye that adapts, rays of light. Each package of effects is a folder of its own, and this crate finds it, switches it with the looks and measures what it costs.

Role: `adapter`. The design is in [graphics.md](../../../docs/design/graphics.md), which says which package builds which effects.

Several packages can be built side by side without a file that two of them change.

| Folder | Adds |
| --- | --- |
| `sharp` | Anisotropic filtering, anti-aliasing, sharpening and the render scale |
| `image_space` | The colours of a place as the game says them, and the setting `graphics.colour-filter`. It is no addition, so it is on in both looks. With `graphics.lights-keep-colour`, which is one, fire and lamps keep their own colour, and so does their light on what it falls on |
| `eye` | Bloom, the eye that adapts, tones that keep colour, dithering, and the player's own brightness, contrast, saturation and colour temperature |
| `air` | God rays around the sun and the moon, and light in dust and fog. The strength of the first, `graphics.god-rays`, says in the enhanced look also how much is seen of the beams at windows and lamps, which are things of the game: 60 is four tenths of what the files say |
| `lens` | Blur of motion, film grain, chromatic aberration, vignette and lens flares. Every setting starts off and is an addition, so no look puts any of them on. Flares are drawn before the tone curve, in light; grain, fringes and corners after it |

## The order of the screen

The folders join the frame in this order, from the world to the window. One place names the whole order: `src/order.rs` holds the list `ORDER` and the slots `Slot`, and `order::add` chains the slots in the schedule of the frame. A unit test in `src/order.rs` reads the order back from the built schedule and fails when a folder joins at another place.

1. `sharp` draws the world smaller than the window (`render_scale`), before everything else that works on the picture, and scales it up to the window before the passes below.
2. `air` draws god rays and light in fog, which need the depths of the world.
3. Bevy draws the blur of motion, which Bevy puts before the glow.
4. `eye` draws the glow (Bevy's bloom).
5. `lens` draws the flares, after the glow and before the tone curve, in light.
6. `image_space` gives the picture the colours of the place, after the flares and before the tone curve.
7. Bevy draws the tone curve.
8. `eye` draws the tones of a film, after the tone curve.
9. `lens` draws grain, fringes and corners, after the film and before what smooths edges.
10. Bevy smooths edges (fxaa or smaa, never both on one camera) and sharpens (cas).
11. `eye` draws the last step against bands (dither), after what smooths edges.

| Item | Is |
| --- | --- |
| `ScreenPlugins` | The one plugin group of this crate. It comes after the plugins of the backend, which mark the camera and bring the seam. |
| `Effect` | Something that a folder adds and that the player can switch: the name of its setting, the passes that it draws, and what it needs of the camera |
| `add_folder` | Adds a folder by hand, for a test with one that it made up |

## What a folder brings

A package is a folder below `src/`, such as `src/eye/`. The build finds it, so it changes no file outside of it.

1. **`mod.rs` with the function `register`:**

   ```rust
   pub fn register(app: &mut App) -> Vec<Effect> {
       app.add_plugins(BloomPlugin);
       declare(app, [SettingDef::number(GLOW, "Glow", "How strong bright things glow.", 0..=100, 0).graphics_addition()]);
       add_line(app, Line::of(GLOW).beautiful([30, 40, 50, 50]));
       app.add_systems(Update, glow.in_set(PartSystems));
       vec![Effect {
           switch: GLOW.name(),
           passes: |settings| (settings.get(GLOW) > 0).then_some(&["bloom"]),
           needs: CameraNeeds { brighter_than_white: true, ..CameraNeeds::default() },
       }]
   }
   ```

   - **The settings.** An addition is a `graphics_addition()`, so it starts off: `false`, `off` or 0.
   - **Its line for the looks**, for low, medium, high and ultra, right after the declaration ([nvengine-looks](../nvengine-looks)). A strength that the player set by hand counts before it. The original look has no line for an addition.
   - **Its systems**, in `PartSystems`. They read the setting with `Settings::get` and put a component of Bevy on the entity with `SceneCamera`, or take it off. When the effect is off nothing of it may be left on the camera.
   - **Its effects**, one for each switch. `passes` has the names under which the passes are timed: `fxaa`, `smaa`, `contrast_adaptive_sharpening`, `bloom` and `auto_exposure` are Bevy's. A pass of your own gets a name with `time_span` of `RenderContext::diagnostic_recorder`, once in a frame. No other effect uses that name, because a time is known by the name alone. Nothing means that the effect is off, and an empty list that it has no pass of its own. `needs` is what the camera must have while it is on, such as depths or colours brighter than white.
2. **`drawn.rs` with the function `drawn`**, when it needs a test that draws. It has the name `drawn::<folder>` and runs as a program of its own. `crate::made_up::MadeUp` is the whole engine with a made-up place, `looks` adds this crate, and `alone` of [nvengine-wgpu-seam](../nvengine-wgpu-seam) is a small app without the backend. Tests without a picture stand in the folder as everywhere.
3. **Its features** in a file of its own in `catalogue/nvengine/covers.d/`.

What is shared stays out of it:

- **Add single plugins of Bevy, and not `AntiAliasPlugin` or `PostProcessPlugin`.** Those bring all of them, and Bevy stops when one is added twice. When two folders need the same one, both ask `App::is_plugin_added` first.
- **No line of a manifest.** The parts of Bevy for G2 to G4 are in [Cargo.toml](Cargo.toml), each with what it is for.
- **`Hdr`, `DepthPrepass`, `NormalPrepass` and `MotionVectorPrepass` are lent.** This crate gives them to the camera while an effect needs them and takes them back with the last one. So no folder removes one, and none sets the resource `CameraNeeds`, which holds for good. Bevy adds some by itself, such as `Hdr` with `Bloom`, so an effect that uses one has to name it in `needs`.
- **Every other component of the camera has one owner:** `Msaa` and the size of the inner picture `sharp`, `Tonemapping`, `DebandDither`, `ColorGrading` and the exposure `eye`.
- **The original look of a place without an image space is the picture without this crate to the last bit**, also after the enhanced one: with the step `high`, and as long as the player switched no effect on by hand. `tests/drawn.rs` looks at that with every folder.
- `cargo fmt` does not find these folders, because only made code names them: `rustfmt --edition 2024 <file>` does it. `embedded_asset!` finds a shader beside `mod.rs`.

## What an effect costs

The graphics card writes down the time at the beginning and at the end of a pass, and Bevy hands it over some frames later. This crate takes the average of the last 120 times for each pass that is drawn now, and `Costs` of [nvengine-looks](../nvengine-looks) has it by the folder and by the setting. The page of settings can show it with `Costs::beside`. After a change, such as another step of quality, the average has the new value after 120 frames at the latest: a time from before the change does not count, because a pass that stays the same may be drawn another way now.

### Texture reads of the lens at 1920x1080

| Pass | Reads of colour | Reads of depth | When |
| --- | --- | --- | --- |
| Flares | 1 + 4 (along the line through the middle) | none | Only with flares on |
| Grain, fringes, corners | 1 + 2 (fringes) | none | Only with one of the three on |
| Blur of motion (Bevy) | 1 + 2 * samples | 1 + 2 * samples, and as many of the movement | Only with motion blur on |

No two effects draw a pass of the same name while both are on, because a time is known by the name alone. The program refuses it and names both, which is a fault in the code of a folder.

| Shown | Means |
| --- | --- |
| `0.42 ms` | So long, measured by the card. Every pass of the effect was measured. |
| `less than 0.01 ms` | Measured, and shorter than that |
| `not measured` | The driver gives no times, the effect has no pass of its own, the first number is not in yet, or no new one came for 120 frames, because nothing draws the pass now, such as rays of the sun at night |
| nothing | The effect is off |

A time that was not measured is never shown as a zero, and the time of the processor is not taken in its place. Drivers for Vulkan and DirectX 12 give times. With Metal there are none.

## Tests

`tests/drawn.rs` draws the made-up street of [nvengine-testkit](../nvengine-testkit) with the whole engine and the backend. With the original look the picture is the same with and without this crate, by day and with a low sun, before and after the enhanced look. Up to 8 of its 57,600 pixels may differ, because some drivers draw two surfaces at one distance now one way and now the other. A made-up folder is timed under its name while it is on. Each test is a run of its own, and `drawn.rs` of a folder adds one.

A test takes `Street` and not `Village`. In the village the wall of a house meets the ground in one row of pixels where both are equally far away, and there a driver without a graphics card draws now one and now the other, also without this crate.

Where there is no graphics driver, the program has another test in its place: `all_left_out_because_there_is_no_graphics_driver`.

## See it

```sh
cd engine
mise exec -- cargo run -p nvengine-wgpu-screen --example two_looks -- <folder>
```

It writes the village in both looks as `original.png` and `enhanced.png`, and says what each folder costs. `at=17:30`, `side=250` and `up=5` choose the time and where the camera looks, and `graphics.bloom=80` or any other setting has the value that follows.

`--example sharp_steps` measures what each value of the settings of `sharp` costs, for about three minutes. With a folder behind it, it draws a road through the village instead, once for each value.
