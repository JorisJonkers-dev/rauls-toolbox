// SPDX-License-Identifier: GPL-3.0-only

//! From where each option is seen, at which hour and in which air.
//!
//! Whoever adds an option of the picture adds its line to [`VIEWS`]. The test `every_option_of_the_picture_has_a_view` fails
//! until that is done, and says what to write.

use bevy::math::Vec3;
use nvengine_settings::{SettingValue, Settings};

/// What the camera looks at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum At {
    /// This place, in metres to the east, up and to the south.
    Place(Vec3),
    /// The sun of the hour, so many degrees beside it and above it.
    Sun([f32; 2]),
    /// The moon, in the same way.
    Moon([f32; 2]),
    /// The middle of the Milky Way, in the same way.
    MilkyWay([f32; 2]),
}

/// What is in the air.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Air {
    /// Nothing.
    Clear,
    /// Dust in the barn, in which light is seen.
    Dust,
    /// Dust that the wind lifts over the road.
    DustOutside,
    /// Mist on the ground, around the crates by the house.
    Mist,
}

/// The colours of the place, as a game gives them. The made-up place has none of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tint {
    /// Those of a hot land: everything is a little orange.
    HotLand,
    /// Those of a cold night: little colour is left, and that is green.
    ColdNight,
}

/// Another option without which one does nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Needs {
    /// The name of the other option.
    pub option: &'static str,
    /// The word that it has to have. Nothing: it is a switch, and has to be on.
    pub word: Option<&'static str>,
}

impl Needs {
    fn value(self) -> SettingValue {
        self.word.map_or(SettingValue::Bool(true), |word| {
            SettingValue::Text(word.to_owned())
        })
    }
}

/// Where an option shows what it does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// The name of the option.
    pub option: &'static str,
    /// Where one stands: to the east and to the south, in metres. The eyes are as high as the player chose.
    pub stands: [f32; 2],
    /// What one looks at.
    pub at: At,
    /// The date and the time in the place of the sky: month, day, hour and minute.
    pub when: [u8; 4],
    /// What is in the air.
    pub air: Air,
    /// How large the angle of the picture is, in degrees. Nothing: as the player chose.
    pub angle: Option<f32>,
    /// Another option without which this one does nothing. While that has another value, the page says so.
    pub needs: Option<Needs>,
    /// How many times as large each pixel is shown beside the options. With more than 1 one sees a part of the picture of the
    /// game, pixel by pixel, for what is too fine to be seen in a small picture. On the whole screen all of it is seen.
    pub enlarged: u32,
    /// Two values that show what the option does, for one whose lowest and highest value mean the same here.
    pub compares: Option<[i64; 2]>,
    /// What it changes is one step of a screen. One sees it in a whole sky and not in a pixel.
    pub is_faint: bool,
    /// The light is like that of a weather of a game, and the lamps in the barn burn as those of a room of one. The made-up place
    /// has no weather, and an option can count in such a light only.
    pub weather: Option<Weather>,
    /// The colours of the place, for an option that changes something of them.
    pub tint: Option<Tint>,
    /// While this view is shown, the camera turns slowly to and fro, so that what moves is seen smeared.
    pub turns: bool,
}

/// A weather like those of a game.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weather {
    /// A day without clouds.
    Clear,
    /// Thick clouds over the whole sky.
    Grey,
    /// The same with a heavy shower.
    Rain,
}

impl View {
    const fn of(option: &'static str, stands: [f32; 2], at: At, when: [u8; 4]) -> Self {
        Self {
            option,
            stands,
            at,
            when,
            air: Air::Clear,
            angle: None,
            needs: None,
            enlarged: 1,
            compares: None,
            is_faint: false,
            weather: None,
            tint: None,
            turns: false,
        }
    }

    const fn air(mut self, air: Air) -> Self {
        self.air = air;
        self
    }

    const fn angle(mut self, degrees: f32) -> Self {
        self.angle = Some(degrees);
        self
    }

    /// Enough to count the pixels in a picture as large as that on the page.
    const fn enlarged(mut self) -> Self {
        self.enlarged = 3;
        self
    }

    const fn compares(mut self, values: [i64; 2]) -> Self {
        self.compares = Some(values);
        self
    }

    /// It does nothing while this switch is off.
    const fn needs(mut self, option: &'static str) -> Self {
        self.needs = Some(Needs { option, word: None });
        self
    }

    /// It does nothing while this choice has another word.
    const fn needs_word(mut self, option: &'static str, word: &'static str) -> Self {
        self.needs = Some(Needs {
            option,
            word: Some(word),
        });
        self
    }

    const fn faint(mut self) -> Self {
        self.is_faint = true;
        self
    }

    const fn in_a(mut self, weather: Weather) -> Self {
        self.weather = Some(weather);
        self
    }

    const fn tinted(mut self, tint: Tint) -> Self {
        self.tint = Some(tint);
        self
    }

    /// The camera turns slowly to and fro while this view is shown.
    const fn turns(mut self) -> Self {
        self.turns = true;
        self
    }

    /// The other option that keeps this one from doing anything now, with the value that it has to have.
    #[must_use]
    pub fn lacks(&self, settings: &Settings) -> Option<(String, SettingValue)> {
        // A view that turns stands still while the page asks for less motion, and says what has to be off.
        if self.turns && settings.value(LESS_MOTION) == Some(&SettingValue::Bool(true)) {
            return Some((LESS_MOTION.to_owned(), SettingValue::Bool(false)));
        }
        let needs = self.needs?;
        let now = settings.value(needs.option)?;
        (*now != needs.value()).then(|| (needs.option.to_owned(), needs.value()))
    }
}

const fn place(x: f32, y: f32, z: f32) -> At {
    At::Place(Vec3::new(x, y, z))
}

const REAL_SKY: &str = "sky.real";
/// The switch of the page that asks for less motion, `LESS_MOTION` of `nvengine-ui-bevy`. A view that turns stands still
/// while it is on, and says so.
pub(crate) const LESS_MOTION: &str = "ui.less-motion";
/// Along the road, with the houses on both sides.
const ROAD: ([f32; 2], At) = ([1.6, 3.0], place(-1.6, 1.9, -22.0));
/// From the rise at the south end over the whole road, with the hills far away.
const RISE: [f32; 2] = [2.4, 61.0];
/// Across the road into the low sun, with the barn on the left and the house on the right.
const INTO_THE_SUN: ([f32; 2], At) = ([6.4, -3.4], At::Sun([-3.0, -5.0]));
/// Late in the afternoon, when the shadows are long and the walls are warm.
const AFTERNOON: [u8; 4] = [8, 12, 17, 20];
/// The sun comes from the east, on the front of the house and on the road.
const MORNING: [u8; 4] = [8, 12, 8, 30];
/// Shortly before the sun goes down.
const EVENING: [u8; 4] = [8, 12, 18, 0];
/// Two hours after the sun went down, when the lamps are the brightest that one sees.
const NIGHT: [u8; 4] = [8, 12, 22, 0];
/// The front of the house, with something of each colour: red tiles, green shutters, pale walls and sand.
const HOUSE: ([f32; 2], At) = ([2.6, -10.0], place(-11.5, 2.4, -17.0));
/// The lamp of a post close by, and the row of the others behind it.
const LAMP: ([f32; 2], At) = ([2.2, 14.0], place(3.4, 3.3, 6.0));
/// A lamp with its wires against the sky.
const WIRES: ([f32; 2], At) = ([-0.4, -7.0], place(4.35, 5.55, -18.0));
/// From the edge of a flat hill over the plain to the mountains behind it.
const HILL: ([f32; 2], At) = ([82.0, -296.0], place(230.0, 55.0, -760.0));

/// Every option of the picture with its view, in the order of their names.
pub const VIEWS: &[View] = &[
    View::of("far.land", HILL.0, HILL.1, AFTERNOON),
    View::of("far.things", HILL.0, HILL.1, AFTERNOON),
    View::of("far.trees", HILL.0, HILL.1, AFTERNOON),
    // In front of the south window of the house, in its shadow in the afternoon, where all the light is the light around: one sees
    // the window with its frame and its shutters and the wall beside it down to the stone base, and with the shade on the wall
    // darkens where the frame and the shutters stand before it and where it meets the base.
    View::of(
        "graphics.ambient-occlusion",
        [-7.0, -13.9],
        place(-8.5, 1.6, -14.3),
        AFTERNOON,
    )
    .angle(45.0),
    // Far down the road, where one step on the screen is some metres of it.
    View::of(
        "graphics.anisotropic-filtering",
        [0.6, 6.0],
        place(0.6, 0.0, -31.0),
        MORNING,
    )
    .enlarged(),
    View::of("graphics.anti-aliasing", WIRES.0, WIRES.1, AFTERNOON).enlarged(),
    View::of("graphics.auto-exposure", ROAD.0, ROAD.1, NIGHT),
    View::of("graphics.bloom", LAMP.0, LAMP.1, NIGHT),
    View::of("graphics.bloom-strength", LAMP.0, LAMP.1, NIGHT)
        .needs_word("graphics.bloom", "enhanced"),
    View::of("graphics.brightness", HOUSE.0, HOUSE.1, MORNING),
    // The barn and the house stand dark against the bright sky at the edges of the picture, where the colours split.
    View::of(
        "graphics.chromatic-aberration",
        INTO_THE_SUN.0,
        INTO_THE_SUN.1,
        EVENING,
    ),
    View::of("graphics.colour-filter", HOUSE.0, HOUSE.1, MORNING).tinted(Tint::HotLand),
    View::of("graphics.colour-temperature", HOUSE.0, HOUSE.1, MORNING),
    View::of("graphics.contrast", HOUSE.0, HOUSE.1, MORNING),
    // The sky after the sun went down goes from bright to dark over all of the picture.
    View::of(
        "graphics.dithering",
        [2.0, -4.0],
        place(-60.0, 26.0, -14.0),
        [8, 12, 19, 10],
    )
    .faint(),
    // The pale wall of the house under a sky of thick clouds, enlarged, so that the grain is seen pixel by pixel on a flat
    // colour, where it shows most.
    View::of(
        "graphics.film-grain",
        [-6.0, -13.8],
        place(-8.5, 0.85, -13.8),
        MORNING,
    )
    .enlarged()
    .in_a(Weather::Grey)
    .needs(REAL_SKY),
    // Low over the grass into the sun, which shines through the blades and the leaves.
    View::of(
        "graphics.foliage-quality",
        [-4.4, 1.2],
        At::Sun([10.0, -12.0]),
        AFTERNOON,
    ),
    View::of(
        "graphics.god-rays",
        [7.7, -15.4],
        At::Sun([-6.0, -1.0]),
        [8, 12, 17, 38],
    )
    .angle(42.0)
    .needs(REAL_SKY),
    // Over the meadow, with the sun behind.
    View::of(
        "graphics.grass-density",
        [-3.4, 0.6],
        place(-16.0, 0.0, -2.4),
        MORNING,
    ),
    // From the rise along the grass on both sides of the road.
    View::of(
        "graphics.grass-distance",
        [1.0, 42.0],
        place(-3.4, 0.0, -30.0),
        AFTERNOON,
    )
    .compares([20, 200]),
    // The gate of the barn and its south side, at night with its lamps on. Without shadows they light the sand behind the walls.
    View::of(
        "graphics.lamp-shadows",
        [-4.2, 25.6],
        place(-10.4, 0.6, 19.4),
        NIGHT,
    )
    .in_a(Weather::Clear),
    // Into the low sun, which is brighter than white and throws its flares across the picture.
    View::of(
        "graphics.lens-flares",
        INTO_THE_SUN.0,
        INTO_THE_SUN.1,
        EVENING,
    )
    .needs(REAL_SKY),
    // With 0 all lamps give light, and with the highest value all of this place do. The row of lamps is on the line between the two
    // pictures and below its handle, so half of each pool of light is in each.
    View::of(
        "graphics.light-distance",
        [3.6, 61.0],
        place(3.6, 12.0, -120.0),
        [8, 12, 23, 30],
    )
    .angle(24.0)
    .compares([110, 0]),
    // The flames close by, at night in a place without colour.
    View::of(
        "graphics.lights-keep-colour",
        [7.4, -16.4],
        place(9.1, 0.75, -18.5),
        NIGHT,
    )
    .tinted(Tint::ColdNight),
    // Along the road, with the posts and their wires against the sky. The camera turns to and fro, and what moves is smeared.
    View::of("graphics.motion-blur", ROAD.0, ROAD.1, AFTERNOON).turns(),
    // Outside and in a room: the side of the barn, which the sun only grazes about noon, and through its open gate the lamps on the
    // floor and on the walls. The line between the two pictures goes through the gate.
    View::of(
        "graphics.natural-shading",
        [-4.6, 17.6],
        place(-11.0, 1.5, 16.0),
        [8, 12, 12, 40],
    )
    .in_a(Weather::Clear)
    .needs(REAL_SKY),
    // The flames close by, and their smoke before the sky.
    View::of(
        "graphics.particle-density",
        [6.4, -15.6],
        place(9.3, 1.6, -18.9),
        EVENING,
    ),
    View::of("graphics.preset", INTO_THE_SUN.0, INTO_THE_SUN.1, EVENING).air(Air::DustOutside),
    // The dark gate of the barn is behind the drops.
    View::of(
        "graphics.rain-and-snow",
        [-4.6, 17.6],
        place(-11.0, 1.5, 16.0),
        AFTERNOON,
    )
    .angle(26.0)
    .in_a(Weather::Rain)
    .needs(REAL_SKY),
    View::of("graphics.render-scale", WIRES.0, WIRES.1, AFTERNOON).enlarged(),
    View::of("graphics.saturation", HOUSE.0, HOUSE.1, MORNING),
    View::of(
        "graphics.sharpening",
        [5.4, -9.2],
        place(-9.6, 3.55, -18.6),
        MORNING,
    )
    .enlarged(),
    // The front of the house with its door and its shutters, and what stands before it in the sun.
    View::of(
        "graphics.soft-light-under-clouds",
        HOUSE.0,
        HOUSE.1,
        MORNING,
    )
    .in_a(Weather::Grey)
    .needs(REAL_SKY),
    // Where the mist lies on the ground and around the crates.
    View::of(
        "graphics.soft-particles",
        [-3.9, -8.4],
        place(-6.7, 0.3, -11.2),
        MORNING,
    )
    .air(Air::Mist),
    // Over the road up to the glazed tiles, with the sun behind the roof.
    View::of(
        "graphics.specular",
        [-1.6, -19.5],
        place(-10.0, 3.7, -17.0),
        [6, 21, 15, 45],
    ),
    View::of("graphics.style", INTO_THE_SUN.0, INTO_THE_SUN.1, EVENING).air(Air::DustOutside),
    View::of(
        "graphics.terrain-specular",
        [6.6, 1.8],
        At::Sun([0.0, -21.0]),
        [8, 12, 17, 28],
    ),
    // The lamp in the porch, so close to the wall that the light on it is brighter than white.
    View::of(
        "graphics.tone-mapping",
        [-3.4, -14.0],
        place(-9.0, 2.2, -17.0),
        NIGHT,
    ),
    // Over the plain to the mountains, with the bright sky and the bright sand in the corners of the picture.
    View::of("graphics.vignette", HILL.0, HILL.1, AFTERNOON),
    View::of(
        "graphics.volumetric-lighting",
        [-10.8, 16.4],
        place(-18.0, 2.1, 15.4),
        [8, 12, 17, 50],
    )
    .air(Air::Dust)
    .needs(REAL_SKY),
    // Close by, so that one sees what stands in the water and lies on its ground.
    View::of(
        "graphics.water-quality",
        [50.4, -2.2],
        place(53.2, -1.75, -5.6),
        MORNING,
    ),
    // Low over the water, with a tree in it and the hills behind.
    View::of(
        "graphics.water-reflections",
        [58.0, 7.0],
        place(66.0, 1.6, -40.0),
        AFTERNOON,
    ),
    // Over the road that is dry in the view of the gloss.
    View::of(
        "graphics.wet-surfaces",
        [-1.6, -19.5],
        place(-10.0, 3.7, -17.0),
        AFTERNOON,
    )
    .in_a(Weather::Rain)
    .needs(REAL_SKY),
    View::of(
        "sky.milky-way",
        [1.0, 0.0],
        At::MilkyWay([0.0, -6.0]),
        [8, 12, 21, 30],
    )
    .needs(REAL_SKY),
    View::of(
        "sky.moon-size",
        [2.0, -4.0],
        // On the line between the two pictures, above its handle, so one sees half of each.
        At::Moon([0.0, -6.0]),
        [8, 26, 20, 0],
    )
    .angle(30.0)
    .needs(REAL_SKY),
    View::of(
        "sky.place",
        [2.0, -4.0],
        At::Moon([5.0, -3.0]),
        [8, 26, 20, 0],
    )
    .needs(REAL_SKY),
    View::of(REAL_SKY, INTO_THE_SUN.0, INTO_THE_SUN.1, EVENING),
    View::of(
        "sky.stars",
        [1.0, 0.0],
        place(-6.0, 9.0, -14.0),
        [1, 14, 21, 0],
    )
    .needs(REAL_SKY),
    View::of(
        "sky.sun-size",
        INTO_THE_SUN.0,
        // Like the moon.
        At::Sun([0.0, -6.0]),
        EVENING,
    )
    .angle(40.0)
    .needs(REAL_SKY),
    View::of("view.field-of-view", ROAD.0, ROAD.1, AFTERNOON),
    View::of("view.height-of-eyes", ROAD.0, ROAD.1, AFTERNOON),
    View::of(
        "world.cells-around",
        RISE,
        place(10.0, 11.0, -240.0),
        AFTERNOON,
    ),
];

/// The view of an option.
#[must_use]
pub fn view(option: &str) -> Option<&'static View> {
    VIEWS.iter().find(|view| view.option == option)
}

/// What is wrong with the views for these options, each in a sentence that says what to do.
#[must_use]
pub fn missing<'a>(options: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let without = options.into_iter().filter(|option| view(option).is_none());
    without
        .map(|option| {
            format!(
                "the option `{option}` has no view: add `View::of(\"{option}\", [east, south], place(x, y, z), [month, day, hour, minute])` to `VIEWS` in nvengine-wgpu-preview/src/views.rs, from where one sees what it does"
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::Path;

    use nvengine_settings::{SettingDef, SettingKey};
    use nvengine_ui::screens::settings::is_seen;

    use super::*;

    /// Every option of the picture that the code below a folder gives a name, in every crate, also one that no program has yet.
    /// What only a test names is left out.
    fn options_in_the_code(folder: &Path, found: &mut BTreeSet<String>) {
        for entry in fs::read_dir(folder).unwrap() {
            let entry = entry.unwrap();
            let (path, name) = (entry.path(), entry.file_name());
            if entry.file_type().unwrap().is_dir() {
                if name != "tests" && name != "examples" {
                    options_in_the_code(&path, found);
                }
            } else if path.extension().is_some_and(|end| end == "rs")
                && name != "tests.rs"
                && name != "testing.rs"
            {
                let text = fs::read_to_string(&path).unwrap();
                let code = text.split("#[cfg(test)]\nmod ").next().unwrap_or_default();
                let names = code.split("SettingKey::new(").skip(1);
                let names = names.filter_map(|rest| rest.trim_start().strip_prefix('"'));
                let names = names.filter_map(|rest| rest.split('"').next());
                found.extend(names.filter(|name| is_seen(name)).map(str::to_owned));
            }
        }
    }

    /// It reads the code, so it fails also on a machine without a graphics driver, and for a crate that `tests/drawn.rs` does not
    /// know yet.
    #[test]
    fn every_option_in_the_code_of_the_engine_has_a_view_and_no_view_is_left_over() {
        let mut options = BTreeSet::new();
        let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for one in fs::read_dir(crates).unwrap() {
            let code = one.unwrap().path().join("src");
            if code.is_dir() {
                options_in_the_code(&code, &mut options);
            }
        }
        assert!(options.contains("graphics.style"), "{options:?}");
        let missing = missing(options.iter().map(String::as_str));
        assert!(missing.is_empty(), "{}", missing.join("\n"));
        let left_over = VIEWS.iter().map(|view| view.option);
        let left_over: Vec<_> = left_over.filter(|name| !options.contains(*name)).collect();
        assert!(
            left_over.is_empty(),
            "no option has the name of these views: {left_over:?}"
        );
    }

    #[test]
    fn the_views_stand_in_the_order_of_their_names_and_each_is_there_once() {
        assert!(VIEWS.is_sorted_by(|one, other| one.option < other.option));
        for needed in VIEWS.iter().filter_map(|view| view.needs) {
            assert!(view(needed.option).is_some(), "{needed:?}");
        }
    }

    #[test]
    fn an_option_that_does_nothing_without_another_one_says_which() {
        let real = SettingKey::new(REAL_SKY);
        let mut settings = Settings::default();
        let rays = view("graphics.god-rays").unwrap();
        // An engine without a sky of its own has nothing to say about it.
        assert_eq!(rays.lacks(&settings), None);
        let def = SettingDef::switch(real, "Real sky", "The sky of the place.", true);
        settings.declare(def).unwrap();
        assert_eq!(rays.lacks(&settings), None);
        settings.set(REAL_SKY, SettingValue::Bool(false)).unwrap();
        let needed = (REAL_SKY.to_owned(), SettingValue::Bool(true));
        assert_eq!(rays.lacks(&settings), Some(needed));
        assert_eq!(view(REAL_SKY).unwrap().lacks(&settings), None);
    }

    #[test]
    fn a_view_that_turns_stands_still_while_the_page_asks_for_less_motion() {
        let mut settings = Settings::default();
        let blur = view("graphics.motion-blur").unwrap();
        // Without the switch declared, nothing is asked.
        assert_eq!(blur.lacks(&settings), None);
        let def = SettingDef::switch(
            SettingKey::new(LESS_MOTION),
            "Reduce motion",
            "Less moves.",
            false,
        );
        settings.declare(def).unwrap();
        assert_eq!(blur.lacks(&settings), None);
        settings.set(LESS_MOTION, SettingValue::Bool(true)).unwrap();
        let needed = (LESS_MOTION.to_owned(), SettingValue::Bool(false));
        assert_eq!(blur.lacks(&settings), Some(needed));
        // A view that does not turn says nothing.
        assert_eq!(view("graphics.style").unwrap().lacks(&settings), None);
    }

    #[test]
    fn who_adds_an_option_without_a_view_reads_what_to_write() {
        let missing = missing(["graphics.style", "graphics.made-up"]);
        assert_eq!(missing.len(), 1);
        assert!(
            missing[0].contains("View::of(\"graphics.made-up\"") && missing[0].contains("views.rs")
        );
    }
}
