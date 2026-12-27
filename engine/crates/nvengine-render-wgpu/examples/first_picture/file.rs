// SPDX-License-Identifier: GPL-3.0-only

//! Pictures that go to a file: the world with the sky, a map of the whole sky, and the moon of a year.

use std::path::Path;
use std::time::Duration;

use bevy::app::App;
use bevy::image::Image;
use bevy::math::{Mat3, Quat, UVec2, Vec2, Vec3};
use bevy::time::TimeUpdateStrategy;
use bevy::transform::components::Transform;
use nvengine_assets::{FaceColours, FaceShapes, Loads, Model, Skeleton, SkinnedModel};
use nvengine_loop::RunningGame;
use nvengine_render::{CameraState, Sky};
use nvengine_render_wgpu::{Picture, Target};
use nvengine_settings::Settings;
use nvengine_sky::{Civil, MOON_CREDIT};
use nvengine_testkit::places::{Hills, Place, Room, Street, hills};
use nvengine_world::CameraSpace;
use nvplay_contract::describe::SettingValue;
use nvsim_almanac::{Moment, Moon, stars, turn};
use nvsim_world::Space;

use crate::clock::{Clock, MONTHS, real, seen, through_lens};
use crate::label::Label;
use crate::people::People;
use crate::words::Words;
use crate::{label, lit, made, moon, world};

/// Where the camera looks.
#[derive(Debug, Clone, Copy)]
pub enum Ahead {
    Sun,
    Moon,
    /// To this side: degrees from north, over the east.
    Side(f32),
}

/// Where the camera is.
#[derive(Debug, Clone, Copy)]
pub enum From {
    /// In the street.
    Street,
    /// In the room.
    Room,
    /// In the house with lamps.
    House,
    /// In the cellar.
    Cellar,
    /// On the hills, so many metres to the east and to the north of the street, at the height of the eyes.
    Hills(Vec2),
}

/// What the picture of the world has in it.
#[derive(Debug, Clone, Copy)]
pub struct View {
    ahead: Ahead,
    pub from: From,
    pub people: People,
    /// How high the middle of the picture is, in degrees, or as it fits.
    up: Option<f32>,
    /// From the lower edge to the upper one, in degrees.
    wide: f32,
    /// The settings of the sky, by their names without `sky.`.
    taste: [(&'static str, i64); 4],
    lens: bool,
    /// Whether the sky is the real one.
    real: bool,
}

impl View {
    pub fn new(ahead: Ahead) -> Self {
        Self {
            ahead,
            from: From::Street,
            people: People::Nobody,
            up: None,
            wide: 50.0,
            taste: [
                ("sun-size", 5),
                ("moon-size", 5),
                ("stars", 200),
                ("milky-way", 100),
            ],
            lens: false,
            real: true,
        }
    }

    /// Takes one of the numbers, or says nothing when there is none of this name.
    pub fn set(&mut self, name: &str, number: i16) -> Option<()> {
        match name {
            "up" => self.up = Some(number.into()),
            "wide" => self.wide = f32::from(number).clamp(1.0, 150.0),
            "lens" => self.lens = number > 0,
            "real" => self.real = number > 0,
            _ => {
                let mut taste = self.taste.iter_mut();
                let taste = taste.find(|taste| taste.0.trim_end_matches("-size") == name)?;
                taste.1 = number.into();
            }
        }
        Some(())
    }
}

/// A picture in memory: red, green and blue.
struct Sheet {
    width: usize,
    height: usize,
    pixels: Vec<[u8; 3]>,
}

const DARK: [u8; 3] = [10, 14, 26];

impl Sheet {
    fn new(width: usize, height: usize) -> Self {
        let pixels = vec![DARK; width * height];
        Self {
            width,
            height,
            pixels,
        }
    }

    fn set(&mut self, x: usize, y: usize, colour: [u8; 3]) {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x] = colour;
        }
    }

    /// Lays another one on it.
    fn lay(&mut self, x: usize, y: usize, other: &Self) {
        for (number, pixel) in other.pixels.iter().enumerate() {
            self.set(x + number % other.width, y + number / other.width, *pixel);
        }
    }

    fn write(&mut self, x: usize, y: usize, text: &str, size: usize) {
        let words = Words::new(text, size);
        for (number, [r, g, b, alpha]) in words.pixels.iter().enumerate() {
            let (x, y) = (x + number % words.width, y + number / words.width);
            if x < self.width && y < self.height {
                let old = &mut self.pixels[y * self.width + x];
                for (old, new) in old.iter_mut().zip([*r, *g, *b]) {
                    let mixed = u16::from(*old) * u16::from(255 - alpha)
                        + u16::from(new) * u16::from(*alpha);
                    *old = u8::try_from(mixed / 255).expect("it is between the two");
                }
            }
        }
    }

    fn save(&self, path: &Path) -> std::io::Result<()> {
        std::fs::write(path, png(self))
    }
}

/// A PNG file. Its data are not packed, which takes nothing but room.
fn png(sheet: &Sheet) -> Vec<u8> {
    let long = |number: usize| {
        u32::try_from(number)
            .expect("a picture is small")
            .to_be_bytes()
    };
    let mut file = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut part = |name: &[u8], data: &[u8]| {
        let start = file.len() + 4;
        file.extend(long(data.len()));
        file.extend(name);
        file.extend(data);
        let check = file[start..].iter().fold(u32::MAX, |sum, byte| {
            (0..8).fold(sum ^ u32::from(*byte), |sum, _| {
                (sum >> 1) ^ (0xedb8_8320 * (sum & 1))
            })
        });
        file.extend((!check).to_be_bytes());
    };
    // Eight bits for each of three colours.
    let head = [
        &long(sheet.width)[..],
        &long(sheet.height),
        &[8, 2, 0, 0, 0],
    ]
    .concat();
    part(b"IHDR", &head);
    let rows = sheet.pixels.chunks(sheet.width);
    let rows = rows.flat_map(|row| std::iter::once(&0).chain(row.as_flattened()));
    let rows: Vec<u8> = rows.copied().collect();
    let mut data = vec![0x78, 0x01];
    let mut pieces = rows.chunks(0xffff).peekable();
    while let Some(piece) = pieces.next() {
        let length = u16::try_from(piece.len()).expect("a piece has at most 65535 bytes");
        data.push(u8::from(pieces.peek().is_none()));
        data.extend(length.to_le_bytes());
        data.extend((!length).to_le_bytes());
        data.extend(piece);
    }
    let (low, high) = rows.iter().fold((1, 0), |(low, high), byte| {
        let low = (low + u32::from(*byte)) % 65_521;
        (low, (high + low) % 65_521)
    });
    data.extend((high << 16 | low).to_be_bytes());
    part(b"IDAT", &data);
    part(b"IEND", &[]);
    file
}

/// The app that draws the pictures.
struct Studio {
    app: App,
    size: UVec2,
    _folder: nvdata_testkit::TempDir,
}

impl Studio {
    fn new(width: u32, height: u32) -> Self {
        let mut app = App::new();
        app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::ZERO));
        let folder = world::show(&mut app, Target::Memory { width, height }, &made(), &Street);
        label::add(&mut app);
        app.finish();
        app.cleanup();
        real(&mut app.world_mut().resource_mut::<Settings>(), true);
        Self {
            app,
            size: UVec2::new(width, height),
            _folder: folder,
        }
    }

    /// Somebody comes in, and the game goes on for a few ticks. Then it knows what is near them.
    fn come_in(&mut self, space: Space) {
        // The first frame of an app takes no time, whatever it is told.
        self.app.update();
        let mut game = self.app.world_mut().resource_mut::<RunningGame>();
        lit::somebody_comes_in(&mut game, space);
        for time in [100, 0] {
            let time = Duration::from_millis(time);
            self.app
                .insert_resource(TimeUpdateStrategy::ManualDuration(time));
            self.app.update();
        }
    }

    /// How many files are not read yet.
    fn waits(&self) -> usize {
        let world = self.app.world();
        world.resource::<Loads<Model>>().pending()
            + world.resource::<Loads<Image>>().pending()
            + world.resource::<Loads<Skeleton>>().pending()
            + world.resource::<Loads<SkinnedModel>>().pending()
            + world.resource::<Loads<FaceShapes>>().pending()
            + world.resource::<Loads<FaceColours>>().pending()
    }

    fn draw(&mut self, camera: CameraState, words: String) -> Sheet {
        self.app
            .insert_resource(camera)
            .insert_resource(Label(words));
        // The files of what is near the camera are asked for in the frame in which it comes there.
        self.app.update();
        while self.waits() > 0 {
            self.app.update();
        }
        let picture = Picture::of(&mut self.app);
        let pixels = picture.pixels().map(|(_, [r, g, b, _])| [r, g, b]);
        Sheet {
            width: self.size.x as usize,
            height: self.size.y as usize,
            pixels: pixels.collect(),
        }
    }
}

/// The world under the sky, and the moon through a lens in a corner when it is asked for and up.
pub fn picture(file: &Path, clock: Clock, view: &View) -> std::io::Result<()> {
    let mut studio = Studio::new(1600, 900);
    clock.set(&mut studio.app);
    real(
        &mut studio.app.world_mut().resource_mut::<Settings>(),
        view.real,
    );
    let space = match view.from {
        From::Room => Room.space(),
        From::House => lit::house(),
        From::Cellar => lit::cellar(),
        From::Street | From::Hills(_) => Hills.space(),
    };
    studio.app.insert_resource(CameraSpace(Some(space)));
    if matches!(view.from, From::House | From::Cellar) {
        studio.come_in(space);
    }
    studio.app.insert_resource(view.people.at(0.0));
    for (name, number) in view.taste {
        let mut settings = studio.app.world_mut().resource_mut::<Settings>();
        let set = settings.set(&format!("sky.{name}"), SettingValue::Integer(number));
        set.map_err(|error| std::io::Error::other(error.to_string()))?;
    }
    let sky = clock.sky();
    let moon = seen(sky.moon.body.direction);
    let to = match view.ahead {
        Ahead::Sun => seen(sky.sun.direction),
        Ahead::Moon => moon,
        Ahead::Side(degrees) => Quat::from_rotation_y(-degrees.to_radians()) * Vec3::NEG_Z,
    };
    let around = Quat::from_rotation_y((-to.x).atan2(-to.z));
    // Lower than it is, so that the ground is in the picture too.
    let fits = (to.y.asin().to_degrees() - view.wide / 6.0).max(view.wide / 4.0);
    let up = view.up.unwrap_or(fits);
    let camera = CameraState {
        place: match view.from {
            // With the things of the world ahead.
            From::Street => around * Vec3::new(0.0, 1.7, 13.0),
            From::Room | From::House | From::Cellar => Room.stands()[0].camera().place,
            From::Hills(at) => Vec3::new(at.x, hills::height(at) + 1.7, -at.y),
        },
        rotation: around * Quat::from_rotation_x(up.to_radians()),
        field_of_view: view.wide.to_radians(),
    };
    let side = (-to.x).atan2(-to.z).to_degrees();
    let side = (720.0 - side) % 360.0;
    let [sun_size, moon_size, stars, milky_way] = view.taste.map(|taste| taste.1);
    let looking = format!("Looking {}, {up:.0} degrees up.", side_of(side));
    let words = if view.real {
        format!(
            "{}\n{looking} Sun x{sun_size}, moon x{moon_size}, stars {stars} %, Milky Way {milky_way} %",
            clock.words(),
        )
    } else {
        format!("The plain sky\n{looking}")
    };
    let mut sheet = studio.draw(camera, words);
    if view.real && view.lens && moon.y > 0.0 {
        let lens = through_lens(&sky, studio.app.world().resource::<Settings>());
        let lens = studio.draw(lens, String::new());
        let side = lens.height / 3;
        let mut corner = Sheet::new(side + 4, side + 4);
        corner.pixels.fill([190; 3]);
        let left = (lens.width - lens.height) / 2;
        for number in 0..side * side {
            let (x, y) = (number % side, number / side);
            // The middle of nine pixels.
            let parts = (0..9).map(|part| {
                let (x, y) = (left + x * 3 + part % 3, y * 3 + part / 3);
                lens.pixels[y * lens.width + x].map(u16::from)
            });
            let sum = parts.fold([0; 3], |sum, part| [0, 1, 2].map(|at| sum[at] + part[at]));
            let colour = sum.map(|sum| u8::try_from(sum / 9).expect("it is a middle"));
            corner.set(x + 2, y + 2, colour);
        }
        sheet.lay(sheet.width - side - 24, 20, &corner);
    }
    sheet.save(file)
}

/// The name of a side, from its degrees from north over the east.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it is one of eight"
)]
fn side_of(degrees: f32) -> &'static str {
    let names = [
        "north",
        "north-east",
        "east",
        "south-east",
        "south",
        "south-west",
        "west",
        "north-west",
    ];
    names[(degrees / 45.0).round() as usize % 8]
}

/// The side of the pictures of which the map is made.
const FACE: u32 = 1000;
/// The way from the middle of the map, which is straight up, to the horizon, in pixels.
const RADIUS: f32 = 800.0;
/// The way from the middle to the edge of the map.
const MIDDLE: f32 = 850.0;

/// The whole sky as somebody sees it who lies on the ground with the head to the north: north is at the
/// top and east on the left. The horizon is the circle around it.
#[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it is a pixel"
)]
pub fn map(file: &Path, clock: Clock) -> std::io::Result<()> {
    let mut studio = Studio::new(FACE, FACE);
    clock.set(&mut studio.app);
    // Five sides of a cube around the eye. The sixth is below.
    let sides = [
        (Vec3::Y, Vec3::NEG_Z),
        (Vec3::NEG_Z, Vec3::Y),
        (Vec3::X, Vec3::Y),
        (Vec3::Z, Vec3::Y),
        (Vec3::NEG_X, Vec3::Y),
    ];
    let faces = sides.map(|(ahead, up)| {
        let rotation = Transform::default().looking_to(ahead, up).rotation;
        let camera = CameraState {
            // Far above the world, so that nothing is in front of the sky.
            place: Vec3::Y * 500.0,
            rotation,
            field_of_view: std::f32::consts::FRAC_PI_2,
        };
        let into = Mat3::from_quat(rotation.inverse());
        (ahead, into, studio.draw(camera, String::new()))
    });
    let look = |place: Vec2| {
        let (flat, up) = (place.length() / RADIUS * std::f32::consts::FRAC_PI_2).sin_cos();
        let side = place.normalize_or_zero() * flat;
        // Up in the map is north, which is -z, and left is east, which is x.
        let to = Vec3::new(-side.x, up, side.y);
        let nearest = faces
            .iter()
            .max_by(|one, other| one.0.dot(to).total_cmp(&other.0.dot(to)));
        let (_, into, face) = nearest.expect("there are five");
        let there = *into * to;
        let half = FACE as f32 / 2.0;
        let at = |part: f32| ((part * half + half) as usize).min(face.width - 1);
        let (x, y) = (at(there.x / -there.z), at(there.y / there.z));
        face.pixels[y * face.width + x]
    };
    let mut sheet = Sheet::new(2 * MIDDLE as usize, 2 * MIDDLE as usize);
    for number in 0..sheet.pixels.len() {
        let (x, y) = (number % sheet.width, number / sheet.width);
        let place = Vec2::new(x as f32, y as f32) + 0.5 - MIDDLE;
        let beyond = place.length() - RADIUS;
        sheet.pixels[number] = if beyond > 0.0 {
            if beyond < 2.0 { [190; 3] } else { DARK }
        } else {
            // The brightest of nine places in the pixel, or a star would fall between two pixels.
            let parts = (0..9_u8).map(|part| Vec2::new((part % 3).into(), (part / 3).into()));
            let colours = parts.map(|part| look(place + (part - 1.0) / 3.0));
            let brightest = colours.max_by_key(|colour| colour.map(u32::from).iter().sum::<u32>());
            brightest.expect("there are nine")
        };
    }
    names(&mut sheet, &clock);
    sheet.write(12, 12, &clock.words(), 2);
    sheet.save(file)
}

/// Writes the four sides, and the names of what is bright and up.
#[allow(clippy::cast_precision_loss, reason = "a picture has few pixels")]
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "it is a pixel"
)]
fn names(sheet: &mut Sheet, clock: &Clock) {
    let sky = clock.sky();
    let on_map = |to: Vec3| {
        let far = to.y.clamp(-1.0, 1.0).acos() / std::f32::consts::FRAC_PI_2;
        let side = Vec2::new(-to.x, to.z).normalize_or_zero();
        side * far * RADIUS + MIDDLE
    };
    for (name, to) in [
        ("N", Vec3::NEG_Z),
        ("E", Vec3::X),
        ("S", Vec3::Z),
        ("W", Vec3::NEG_X),
    ] {
        let at = MIDDLE + (on_map(to) - MIDDLE) * 1.03;
        sheet.write(at.x as usize - 8, at.y as usize - 12, name, 3);
    }
    let mut named = vec![
        ("the sun", seen(sky.sun.direction)),
        ("the moon", seen(sky.moon.body.direction)),
    ];
    // By day the stars are there too, and nobody sees them.
    if sky.sun.direction[1] < -0.1 {
        let planets = sky.planets.iter();
        named.extend(planets.map(|(planet, body)| (planet.name(), seen(body.direction))));
        let stars = stars(clock.civil.year()).filter(|star| star.magnitude < 2.1);
        named
            .extend(stars.filter_map(|star| {
                Some((star.name?, seen(turn(&sky.from_stars, star.direction))))
            }));
    }
    let mut taken: Vec<Vec2> = Vec::new();
    for (number, (name, to)) in named.into_iter().enumerate() {
        // The first two are discs, and not points.
        let beside = if number < 2 { 20.0 } else { 8.0 };
        let mut at = on_map(to) + Vec2::new(beside, -7.0);
        // A letter is twelve pixels wide.
        let wide = 12.0 * name.len() as f32;
        if at.x + wide > sheet.width as f32 {
            at.x -= wide + 2.0 * beside;
        }
        let free = |other: &Vec2| (at.x - other.x).abs() > 110.0 || (at.y - other.y).abs() > 20.0;
        if to.y > 0.02 && taken.iter().all(free) {
            sheet.write(at.x as usize, at.y as usize, name, 2);
            taken.push(at);
        }
    }
}

/// The side of one moon in the sheet of a year.
const CELL: u32 = 60;

/// The moon at 0:00 UTC of each day of a year, as from the middle of the earth.
pub fn moons(file: &Path, year: i32) -> std::io::Result<()> {
    let mut studio = Studio::new(CELL, CELL);
    let start = Civil::new(year, 1, 1, 0.0).expect("the year was read as a date");
    let clock = Clock {
        place: 0,
        civil: start,
    };
    clock.set(&mut studio.app);
    studio.app.update();
    let sky = studio.app.world().resource::<Sky>().0.clone();
    let sky = sky.expect("the sky is real and has a date");
    real(
        &mut studio.app.world_mut().resource_mut::<Settings>(),
        false,
    );
    studio.app.update();
    let (left, top) = (80, 90);
    let cell = CELL as usize;
    let mut sheet = Sheet::new(left + 31 * cell + 20, top + 12 * cell + 20);
    // Around a moon it is black too.
    sheet.pixels.fill([0; 3]);
    let words = format!("The moon of {year}, each day at 0:00 UTC, with north up\n{MOON_CREDIT}");
    sheet.write(12, 12, &words, 2);
    let mut days = 0.0;
    for (row, month) in MONTHS.iter().enumerate() {
        sheet.write(12, top + row * cell + 20, &month[..3], 2);
        let number = u8::try_from(row + 1).expect("there are twelve");
        for day in (1..=31).filter(|day| Civil::new(year, number, *day, 0.0).is_ok()) {
            let moment = Moment::new(start, 0.0).later(days);
            let moon = moon::alone(&Moon::from_earths_centre(moment), &sky);
            studio.app.insert_resource(Sky(Some(moon.into())));
            let picture = studio.draw(moon::camera(0.0105), String::new());
            let column = left + (usize::from(day) - 1) * cell;
            sheet.lay(column, top + row * cell, &picture);
            if row == 0 {
                sheet.write(column + 20, top - 26, &day.to_string(), 2);
            }
            days += 1.0;
        }
    }
    sheet.save(file)
}
