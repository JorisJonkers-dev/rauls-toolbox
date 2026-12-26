// SPDX-License-Identifier: GPL-3.0-only

//! Makes the pictures in `assets/pictures/` from the files that `assets/pictures.toml` names.
//!
//! They are free pictures of public collections and photographers. The engine shows them where the game has none of its own. Load the
//! files that the list names into one folder, each under the name of its picture and with the end `.jpg`. Then run in `engine/`:
//!
//! ```sh
//! mise exec -- cargo run --release -p nvengine-ui-bevy --example free_pictures -- <folder> crates/nvengine-ui-bevy/assets
//! ```
//!
//! Names of pictures behind that make only those. Every picture goes the same way, so that all of them look like one set:
//!
//! 1. The part that the list names is cut out, in the shape of a wide screen, and made 1920 by 1080 pixels.
//! 2. It becomes grey. The engine lays its own colour over it.
//! 3. Its darkest and its brightest part, and how bright it is as a whole, become those of all others. Black is a dark grey and
//!    white a light one, like on faded paper, and the corners are a little darker.
//! 4. A soft grain comes over it, which is not the same for two pictures.
//!
//! The same files give the same pictures, byte for byte, as long as `engine/Cargo.lock` has the same version of the crate `image`.
//! The steps here use only the four kinds of sum and the root, which every machine works out alike. Whoever changes a picture writes
//! the number that the tool prints into the list.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "a picture has few pixels, and a grey few steps"
)]

use std::error::Error;
use std::path::Path;
use std::process::ExitCode;

use image::codecs::jpeg::JpegEncoder;
use image::imageops::{FilterType, crop_imm, resize};
use image::{ImageBuffer, ImageFormat, Luma, RgbImage};
use nvbase_digest::Sha256;
use serde::Deserialize;

const WIDTH: u32 = 1920;
const HEIGHT: u32 = 1080;
/// The most bytes of one picture. The tool takes the best quality that stays below.
const MOST_BYTES: usize = 380_000;
const QUALITIES: [u8; 8] = [90, 87, 84, 81, 78, 74, 70, 65];

/// The greys that black and white become.
const BLACK: f32 = 0.055;
const WHITE: f32 = 0.86;
/// The part of the pixels that may be darker than black, and that may be brighter than white.
const LOST: f32 = 0.004;
/// The grey that all pixels of a picture have together, between black and white, and how far a picture is pushed towards it.
const MIDDLE: f32 = 0.38;
const PUSH: std::ops::RangeInclusive<f32> = 0.22..=0.72;
/// How much darker the corners are, and how strong the grain is where it is strongest, in the middle greys.
const CORNERS: f32 = 0.30;
const GRAIN: f32 = 0.045;

type Grey = ImageBuffer<Luma<f32>, Vec<f32>>;

/// The list. What each word of it means is written at its top.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    picture: Vec<Picture>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "the engine and the tests read the rest of it")
)]
struct Picture {
    name: String,
    about: String,
    credit: String,
    licence: String,
    terms: String,
    page: String,
    file: String,
    read: String,
    before: String,
    after: String,
    changed: String,
    cut: [u32; 3],
    focus: [f32; 2],
    fits: Vec<String>,
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let [from, to, names @ ..] = &words[..] else {
        eprintln!(
            "Name the folder with the files, the folder `assets`, and the pictures if you do not want all."
        );
        return ExitCode::FAILURE;
    };
    match run(from.as_ref(), to.as_ref(), names) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

/// Makes the pictures. Whether each of them is the one that the list names.
fn run(from: &Path, to: &Path, names: &[String]) -> Result<bool, Box<dyn Error>> {
    let list: List = toml::from_str(&std::fs::read_to_string(to.join("pictures.toml"))?)?;
    if let Some(name) = names
        .iter()
        .find(|name| list.picture.iter().all(|one| one.name != **name))
    {
        return Err(format!("The list has no picture {name}.").into());
    }
    let mut same = true;
    for one in &list.picture {
        if !names.is_empty() && !names.contains(&one.name) {
            continue;
        }
        let at = from.join(&one.name).with_extension("jpg");
        let file = std::fs::read(&at).map_err(|error| format!("{}: {error}", at.display()))?;
        let is = Sha256::of(&file).to_hex();
        if is != one.before {
            return Err(format!(
                "{}: this is not the file that the list names, but {is}",
                at.display()
            )
            .into());
        }
        let picture = make(&file, &one.name, one.cut)?;
        let is = Sha256::of(&picture).to_hex();
        let new = if is == one.after {
            ""
        } else {
            ", which is not in the list"
        };
        println!("{}: {} bytes, {is}{new}", one.name, picture.len());
        same &= is == one.after;
        std::fs::write(
            to.join("pictures").join(&one.name).with_extension("jpg"),
            picture,
        )?;
    }
    Ok(same)
}

/// The finished picture: `[left, top, width]` of the file, in pixels of it.
fn make(file: &[u8], name: &str, [left, top, width]: [u32; 3]) -> Result<Vec<u8>, Box<dyn Error>> {
    let file = image::load_from_memory_with_format(file, ImageFormat::Jpeg)?.into_rgb8();
    let height = (u64::from(width) * u64::from(HEIGHT) / u64::from(WIDTH)) as u32;
    let fits = |start: u32, size: u32, all: u32| {
        size > 0 && start.checked_add(size).is_some_and(|end| end <= all)
    };
    if !fits(left, width, file.width()) || !fits(top, height, file.height()) {
        return Err(format!("{name}: the part to cut out is not inside the file").into());
    }
    let mut grey = small(&crop_imm(&file, left, top, width, height).to_image());
    even(&mut grey);
    let grain = Grain::new(name);
    let (middle_x, middle_y) = (WIDTH as f32 / 2.0, HEIGHT as f32 / 2.0);
    let bytes: Vec<u8> = grey
        .enumerate_pixels()
        .map(|(x, y, Luma([light]))| {
            let (right, down) = (
                (x as f32 - middle_x) / middle_x,
                (y as f32 - middle_y) / middle_y,
            );
            // It is 2 in the corners.
            let far = right * right + down * down;
            let light = light * (1.0 - CORNERS / 4.0 * far * far);
            // Paper has its grain in the greys. What is black or white has less of it.
            let light = light + grain.at(x, y) * GRAIN * (0.25 + 3.0 * light * (1.0 - light));
            let light = BLACK + (WHITE - BLACK) * light.clamp(0.0, 1.0);
            (light * 255.0 + 0.5) as u8
        })
        .collect();
    let written = QUALITIES.iter().map(|quality| {
        let mut file = Vec::new();
        JpegEncoder::new_with_quality(&mut file, *quality).encode(
            &bytes,
            WIDTH,
            HEIGHT,
            image::ExtendedColorType::L8,
        )?;
        Ok::<_, image::ImageError>(file)
    });
    for file in written {
        let file = file?;
        if file.len() <= MOST_BYTES {
            return Ok(file);
        }
    }
    Err(format!("{name}: it does not get below {MOST_BYTES} bytes").into())
}

/// The picture in grey and in the size of the screen. Each number is about how bright an eye finds it.
fn small(part: &RgbImage) -> Grey {
    // A picture gets smaller in light, and not in the numbers of the file, or thin bright lines fade. The square stands in for the curve
    // of those numbers, because it and the root are the same on every machine.
    let light = Grey::from_fn(part.width(), part.height(), |x, y| {
        let [red, green, blue] = part.get_pixel(x, y).0.map(|colour| {
            let part = f32::from(colour) / 255.0;
            part * part
        });
        Luma([0.2126 * red + 0.7152 * green + 0.0722 * blue])
    });
    let mut small = resize(&light, WIDTH, HEIGHT, FilterType::CatmullRom);
    for Luma([light]) in small.pixels_mut() {
        *light = light.clamp(0.0, 1.0).sqrt();
    }
    small
}

/// Gives the picture the darkest, the brightest and the middle grey of all others.
fn even(grey: &mut Grey) {
    let mut sorted: Vec<f32> = grey.pixels().map(|Luma([light])| *light).collect();
    sorted.sort_unstable_by(f32::total_cmp);
    let lost = (sorted.len() as f32 * LOST) as usize;
    let (black, white) = (sorted[lost], sorted[sorted.len() - 1 - lost]);
    let range = (white - black).max(0.05);
    let stretched = |light: f32| ((light - black) / range).clamp(0.0, 1.0);
    // The bend that brings the middle to its place. More of it is always brighter, so halving finds it.
    let (mut low, mut high) = (*PUSH.start(), *PUSH.end());
    for _ in 0..24 {
        let push = f32::midpoint(low, high);
        let sum: f64 = sorted
            .iter()
            .step_by(64)
            .map(|light| f64::from(bent(stretched(*light), push)))
            .sum();
        let count = sorted.len().div_ceil(64) as f64;
        if sum / count < f64::from(MIDDLE) {
            low = push;
        } else {
            high = push;
        }
    }
    for Luma([light]) in grey.pixels_mut() {
        *light = bent(stretched(*light), low);
    }
}

/// A curve from 0 to 0 and from 1 to 1 that is brighter with more push. With 0.5 it is a straight line.
fn bent(light: f32, push: f32) -> f32 {
    light / ((1.0 / push - 2.0) * (1.0 - light) + 1.0)
}

/// The grain of a picture: a number from about -1 to 1 for each pixel, and close ones are alike.
struct Grain(u64);

impl Grain {
    /// Each picture has a grain of its own, or it would stand still while the pictures change.
    fn new(name: &str) -> Self {
        Self(name.bytes().fold(0x9e37_79b9_7f4a_7c15, |sum, byte| {
            mixed(sum ^ u64::from(byte))
        }))
    }

    fn at(&self, x: u32, y: u32) -> f32 {
        const PARTS: [(u32, u32, f32); 9] = [
            (0, 0, 1.0),
            (1, 0, 2.0),
            (2, 0, 1.0),
            (0, 1, 2.0),
            (1, 1, 4.0),
            (2, 1, 2.0),
            (0, 2, 1.0),
            (1, 2, 2.0),
            (2, 2, 1.0),
        ];
        let sum: f32 = PARTS
            .iter()
            .map(|(right, down, much)| self.alone(x + right, y + down) * much)
            .sum();
        sum / 6.0
    }

    /// A number from -1 to 1 for one place, that has nothing to do with its neighbours.
    fn alone(&self, x: u32, y: u32) -> f32 {
        let number = mixed(self.0 ^ (u64::from(x) << 32 | u64::from(y)));
        (number >> 48) as f32 / 32_768.0 - 1.0
    }
}

/// The last step of the generator `SplitMix64`: one bit more or less in, and half of the bits out are others.
fn mixed(number: u64) -> u64 {
    let number = (number ^ (number >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    let number = (number ^ (number >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    number ^ (number >> 31)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::path::PathBuf;

    use super::*;

    const FREE: [&str; 3] = ["public domain", "CC0-1.0", "CC-BY-4.0"];
    const PLACES: [&str; 7] = [
        "first",
        "loading",
        "settings",
        "las-vegas",
        "washington",
        "inside",
        "outside",
    ];

    fn assets() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("assets")
    }

    fn list() -> Vec<Picture> {
        let text =
            std::fs::read_to_string(assets().join("pictures.toml")).expect("the list is there");
        toml::from_str::<List>(&text)
            .expect("the list can be read")
            .picture
    }

    #[test]
    fn the_folder_has_the_pictures_of_the_list_and_no_others() {
        let mut named = BTreeSet::new();
        let mut all = 0;
        for one in list() {
            let file = std::fs::read(
                assets()
                    .join("pictures")
                    .join(&one.name)
                    .with_extension("jpg"),
            )
            .expect(&one.name);
            assert_eq!(Sha256::of(&file).to_hex(), one.after, "{}", one.name);
            assert!(file.len() < 400_000, "{}", one.name);
            let picture =
                image::load_from_memory_with_format(&file, ImageFormat::Jpeg).expect(&one.name);
            assert_eq!(
                (picture.width(), picture.height()),
                (WIDTH, HEIGHT),
                "{}",
                one.name
            );
            all += file.len();
            assert!(
                named.insert(format!("{}.jpg", one.name)),
                "{} is there twice",
                one.name
            );
        }
        assert!(all < 12_000_000, "all together have {all} bytes");
        let there: BTreeSet<String> = std::fs::read_dir(assets().join("pictures"))
            .expect("the folder is there")
            .map(|file| {
                file.expect("it can be read")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(there, named);
    }

    #[test]
    fn every_picture_says_whose_it_is_and_what_it_shows() {
        for one in list() {
            let name = &one.name;
            assert!(
                FREE.contains(&one.licence.as_str()),
                "{name}: {} is not one of the free licences",
                one.licence
            );
            for address in [&one.terms, &one.page, &one.file] {
                assert!(address.starts_with("https://"), "{name}: {address}");
            }
            for words in [&one.about, &one.credit, &one.changed, &one.read] {
                assert!(!words.trim().is_empty(), "{name}: an entry is empty");
            }
            assert!(
                one.focus.iter().all(|part| (0.0..=1.0).contains(part)),
                "{name}: {:?}",
                one.focus
            );
            assert!(!one.fits.is_empty(), "{name} is shown nowhere");
            for place in &one.fits {
                assert!(PLACES.contains(&place.as_str()), "{name}: {place}");
            }
        }
    }

    /// Whoever passes the engine on passes the notice on with it, so it names everybody without the list.
    #[test]
    fn the_notice_names_every_picture() {
        let notice =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../notices/free-pictures/NOTICE.md");
        let notice = std::fs::read_to_string(notice).expect("the notice is there");
        let rows = notice
            .lines()
            .filter(|line| line.starts_with("| [`"))
            .count();
        let list = list();
        for one in &list {
            let row = format!(
                "| [`{}`]({}) | {} | {} |",
                one.name, one.page, one.credit, one.licence
            );
            assert!(
                notice.lines().any(|line| line == row),
                "the notice has no row {row}"
            );
        }
        assert_eq!(
            rows,
            list.len(),
            "the notice names a picture that is not in the list"
        );
    }

    #[test]
    fn the_fonts_are_the_files_that_their_notice_names() {
        let notices = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../notices/free-fonts");
        let sources =
            std::fs::read_to_string(notices.join("SOURCE.txt")).expect("the sources are there");
        let mut fonts = 0;
        for file in std::fs::read_dir(assets().join("fonts")).expect("the folder is there") {
            let path = file.expect("it can be read").path();
            let name = path
                .file_name()
                .expect("a file has a name")
                .to_string_lossy()
                .into_owned();
            let number = Sha256::of(&std::fs::read(&path).expect(&name)).to_hex();
            let mut after = sources
                .lines()
                .skip_while(|line| !line.starts_with(&format!("{name}, ")));
            let named = after.find_map(|line| line.strip_prefix("sha256 "));
            assert_eq!(named, Some(number.as_str()), "{name}");
            fonts += 1;
        }
        assert_eq!(
            fonts,
            sources
                .lines()
                .filter(|line| line.starts_with("sha256 "))
                .count()
        );
    }

    /// A menu needs one for each of them, or it stays empty where the game has none.
    #[test]
    fn there_is_a_picture_for_every_place() {
        let list = list();
        for place in PLACES {
            assert!(
                list.iter()
                    .any(|one| one.fits.iter().any(|fits| fits == place)),
                "{place}"
            );
        }
    }

    /// A picture that code makes up: light at the top, dark at the bottom, with stripes, as a file of the size that is asked for.
    fn made_up(width: u32, height: u32) -> Vec<u8> {
        let picture = RgbImage::from_fn(width, height, |x, y| {
            let light = (220 - y * 180 / height) as u8;
            image::Rgb(if x / 40 % 2 == 0 {
                [light, light / 2, 30]
            } else {
                [20, light, light]
            })
        });
        let mut file = std::io::Cursor::new(Vec::new());
        picture
            .write_to(&mut file, ImageFormat::Jpeg)
            .expect("it can be written");
        file.into_inner()
    }

    #[test]
    fn the_same_file_gives_the_same_picture_twice_and_another_part_of_it_another_one() {
        let file = made_up(960, 600);
        let one = make(&file, "made-up", [0, 0, 960]).expect("it can be made");
        assert_eq!(
            one,
            make(&file, "made-up", [0, 0, 960]).expect("it can be made")
        );
        assert_ne!(
            one,
            make(&file, "made-up", [0, 60, 960]).expect("it can be made")
        );
        assert!(one.len() <= MOST_BYTES);
        let picture =
            image::load_from_memory_with_format(&one, ImageFormat::Jpeg).expect("it is a picture");
        assert_eq!((picture.width(), picture.height()), (WIDTH, HEIGHT));
        assert_eq!(picture.color(), image::ColorType::L8);
    }

    #[test]
    fn a_part_that_is_not_in_the_file_is_refused() {
        let file = made_up(960, 600);
        for cut in [
            [0, 0, 0],
            [0, 0, 1],
            [0, 0, 961],
            [1, 0, 960],
            [0, 61, 960],
            [0, 0, u32::MAX],
            [u32::MAX, 0, 960],
        ] {
            let error = make(&file, "made-up", cut).expect_err("there is no such part");
            assert!(error.to_string().contains("made-up"), "{cut:?}: {error}");
        }
    }

    /// Most of the first one is dark and most of the second one bright, and their black and white are not the same either.
    #[test]
    fn a_dark_and_a_bright_picture_get_the_same_black_white_and_middle() {
        let of = |shape: fn(f32) -> f32| {
            let mut grey = Grey::from_fn(256, 256, |x, _| Luma([shape(x as f32 / 255.0)]));
            even(&mut grey);
            let all = grey.into_raw();
            let (mut low, mut high) = (1.0_f32, 0.0_f32);
            for light in &all {
                (low, high) = (low.min(*light), high.max(*light));
            }
            (low, high, all.iter().sum::<f32>() / all.len() as f32)
        };
        for (low, high, middle) in [
            of(|x| 0.4 * x * x),
            of(|x| 0.3 + 0.7 * x - 0.1 * x * x),
            of(|x| x),
        ] {
            assert!(low < 0.001 && high > 0.999, "{low} to {high}");
            assert!((middle - MIDDLE).abs() < 0.01, "{middle}");
        }
        // One that is nearly all bright is not pushed the whole way, or too few greys would be left in it.
        let (.., middle) = of(|x| 0.3 + 0.6 * x.sqrt());
        assert!(middle > MIDDLE + 0.03 && middle < 0.5, "{middle}");
    }

    #[test]
    fn the_grain_is_not_the_same_for_two_pictures_and_has_no_drift() {
        let of = |name: &str| {
            let grain = Grain::new(name);
            (0..4096)
                .map(|at| grain.at(at % 64, at / 64))
                .collect::<Vec<_>>()
        };
        assert_eq!(of("dam"), of("dam"));
        assert_ne!(of("dam"), of("tunnel"));
        assert!((of("dam").iter().sum::<f32>() / 4096.0).abs() < 0.03);
    }
}
