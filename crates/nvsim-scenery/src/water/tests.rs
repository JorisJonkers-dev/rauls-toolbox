// SPDX-License-Identifier: GPL-3.0-only

use nvdata_testkit::plugin_file::RecordSpec;
use nvsim_testkit::id;

use super::*;
use crate::testing::Game;

/// The numbers of a look in the order of the record: 49 of four bytes each.
struct Look([[u8; 4]; 49]);

/// The places of some of them.
const SUN: usize = 4;
const MIRRORED: usize = 5;
const FROM_ABOVE: usize = 6;
const ABOVE_NEAR: usize = 8;
const COLOURS: usize = 10;
const STEEP: usize = 24;
const DIRECTIONS: usize = 25;
const SPEEDS: usize = 28;
const ABOVE_AMOUNT: usize = 33;
const SIZE: usize = 34;
const BELOW: usize = 35;
const SIZES: usize = 43;
const STRENGTHS: usize = 46;
/// What a number looks like that the editor never set.
const NEVER_SET: f32 = -431_602_080.0;

impl Look {
    fn new() -> Self {
        let mut look = Self([[0; 4]; 49]);
        look.0[COLOURS] = [10, 20, 30, 0];
        look.0[COLOURS + 1] = [1, 2, 3, 0];
        look.0[COLOURS + 2] = [255, 128, 64, 0];
        look.set(SUN, &[250.0, 0.8, 0.25])
            .set(ABOVE_NEAR, &[-50.0, 700.0])
            .set(STEEP, &[16.0])
            .set(DIRECTIONS, &[180.0, 370.0, -90.0])
            .set(SPEEDS, &[0.5, 0.25, 0.125])
            .set(ABOVE_AMOUNT, &[0.75, 1000.0])
            .set(BELOW, &[0.5, -100.0, 900.0])
            .set(SIZES, &[0.0, 50.0, 200.0])
            .set(STRENGTHS, &[0.3, 0.5, 0.0])
    }

    fn set(mut self, first: usize, numbers: &[f32]) -> Self {
        for (place, number) in self.0[first..].iter_mut().zip(numbers) {
            *place = number.to_le_bytes();
        }
        self
    }

    fn bytes(&self) -> Vec<u8> {
        self.0.concat()
    }
}

/// The looks of kinds of water with these subrecords, and how many of them are damaged.
fn read(all: Vec<Vec<(&[u8; 4], Vec<u8>)>>) -> (Vec<Option<WaterForm>>, usize) {
    let records = (1..).zip(all).map(|(local, parts)| {
        let record = RecordSpec::new(b"WATR", local);
        let parts = parts.into_iter();
        parts.fold(record, |record, (name, data)| record.sub(name, &data))
    });
    let records: Vec<_> = records.collect();
    let game = Game::new(&records);
    let stores = game.stores();
    let form = |local| stores.forms().get::<WaterForm>(id(0, local)).cloned();
    let forms = (1..=u32::try_from(records.len()).unwrap()).map(form);
    (forms.collect(), game.problems.len())
}

fn one(parts: Vec<(&[u8; 4], Vec<u8>)>) -> WaterForm {
    let (mut forms, problems) = read(vec![parts]);
    assert_eq!(problems, 0);
    forms.remove(0).unwrap()
}

#[test]
fn a_record_says_the_colours_the_mirror_the_fog_and_the_waves() {
    let water = one(vec![
        (b"NNAM", b"Data\\Textures\\Made\\Waves.dds\0".to_vec()),
        (b"ANAM", vec![40]),
        (b"FNAM", vec![0x02]),
        (b"DATA", vec![0; 2]),
        (b"DNAM", Look::new().bytes()),
    ]);
    let height = |size: f32, strength: f32| size * 16.0 * strength / 512.0;
    let expected = WaterForm {
        opacity: 0.4,
        shallow: [10, 20, 30],
        deep: [1, 2, 3],
        mirror: [255, 128, 64],
        mirrors: true,
        image: 0.8,
        mirrored: 0.25,
        mirrored_from_side: 0.75,
        sun: 250.0,
        above: Fog {
            near: -50.0,
            far: 700.0,
            amount: 0.75,
        },
        below: Fog {
            near: -100.0,
            far: 900.0,
            amount: 0.5,
        },
        noise: Some("textures\\made\\waves.dds".into()),
        layers: [
            Layer {
                degrees: 180.0,
                speed: 500.0,
                size: 1000.0,
                height: height(1000.0, 0.3),
            },
            Layer {
                degrees: 10.0,
                speed: 125.0,
                size: 500.0,
                height: height(500.0, 0.5),
            },
            Layer {
                degrees: 270.0,
                speed: 250.0,
                size: 2000.0,
                height: 0.0,
            },
        ],
    };
    assert_eq!(water, expected);
}

/// Of the older ones, one has the look where others have the harm, and one ends before the strengths of its layers.
#[test]
fn an_older_record_has_its_look_too() {
    let look = Look::new().bytes();
    let older = [&look[..184], &[9, 0]].concat();
    let [older, shorter] =
        [(b"DATA", older), (b"DNAM", look[..184].to_vec())].map(|part| one(vec![part]));
    let strengths = [1.0, 0.5, 0.25];
    for water in [older, shorter] {
        assert_eq!((water.deep, water.sun), ([1, 2, 3], 250.0));
        // Nobody says that one sees through it.
        assert_eq!((water.opacity, water.mirrors), (1.0, false));
        let heights = water.layers.map(|layer| layer.height * 512.0 / layer.size);
        assert_eq!(heights, strengths.map(|strength| 16.0 * strength));
    }
}

#[test]
fn a_number_that_is_none_enormous_or_never_set_gives_way_to_the_usual_one() {
    for damaged in [NEVER_SET, f32::NAN, f32::INFINITY, -f32::INFINITY, 1.0e30] {
        let look = Look::new()
            .set(SUN, &[damaged; 3])
            .set(ABOVE_NEAR, &[damaged; 2])
            .set(DIRECTIONS, &[damaged; 6])
            .set(ABOVE_AMOUNT, &[damaged])
            .set(BELOW, &[damaged; 3])
            .set(SIZES, &[damaged; 6]);
        let water = one(vec![(b"DNAM", look.bytes())]);
        assert_eq!(water.sun, 100.0, "for {damaged}");
        assert_eq!((water.image, water.mirrored), (0.5, 0.1));
        let fog = Fog {
            near: 0.0,
            far: 1000.0,
            amount: 1.0,
        };
        assert_eq!([water.above, water.below], [fog; 2]);
        for (layer, strength) in water.layers.into_iter().zip([1.0, 0.5, 0.25]) {
            assert_eq!([layer.degrees, layer.speed, layer.size], [0.0, 0.0, 1000.0]);
            assert_eq!(layer.height, 1000.0 * 16.0 * strength / 512.0);
        }
        // Without a size there are no waves, and without a slope they are flat.
        let look = Look::new().set(SIZE, &[damaged]);
        let water = one(vec![(b"DNAM", look.bytes())]);
        assert_eq!(water.layers.map(|layer| layer.size), [0.0; 3]);
        let look = Look::new().set(STEEP, &[damaged]);
        let water = one(vec![(b"DNAM", look.bytes())]);
        assert_eq!(water.layers.map(|layer| layer.height), [0.0; 3]);
    }
}

#[test]
fn numbers_past_their_ends_stay_inside_and_a_fog_never_ends_before_it_begins() {
    let look = Look::new()
        .set(SUN, &[-5.0])
        .set(MIRRORED, &[3.0])
        .set(FROM_ABOVE, &[-1.0])
        .set(ABOVE_NEAR, &[1000.0, 10.0])
        .set(ABOVE_AMOUNT, &[7.0, -1000.0])
        .set(STEEP, &[-3.0]);
    let water = one(vec![(b"ANAM", vec![200]), (b"DNAM", look.bytes())]);
    assert_eq!((water.sun, water.opacity), (0.0, 1.0));
    let shares = [water.image, water.mirrored, water.mirrored_from_side];
    assert_eq!(shares, [1.0, 0.0, 1.0]);
    let fog = Fog {
        near: 1000.0,
        far: 1000.0,
        amount: 1.0,
    };
    assert_eq!(water.above, fog);
    let still = Layer {
        degrees: 180.0,
        ..Layer::default()
    };
    assert_eq!(water.layers[0], still);
}

#[test]
fn water_without_a_look_has_the_plain_one_and_a_damaged_record_is_left_out() {
    let look = Look::new().bytes();
    let short = look[..100].to_vec();
    let long = [&look[..], &[1, 2, 3]].concat();
    let noise = (b"NNAM", b"Data\\Textures\\Made\\Waves.dds\0".to_vec());
    let (forms, problems) = read(vec![
        vec![],
        vec![noise, (b"DATA", vec![7, 0])],
        vec![(b"DNAM", short)],
        vec![(b"DNAM", long)],
        vec![(b"DATA", look[..50].to_vec())],
    ]);
    let plain = WaterForm::default();
    let named = WaterForm {
        noise: Some("textures\\made\\waves.dds".into()),
        ..WaterForm::default()
    };
    assert_eq!(forms[0], Some(plain));
    assert_eq!(forms[1], Some(named));
    // What is behind the last field says nothing.
    assert_eq!(forms[3].as_ref().map(|water| water.sun), Some(250.0));
    assert_eq!([&forms[2], &forms[4]], [&None; 2]);
    assert_eq!(problems, 2);
}
