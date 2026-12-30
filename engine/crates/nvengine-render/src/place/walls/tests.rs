// SPDX-License-Identifier: GPL-3.0-only

use super::*;

const RADIUS: f32 = 8.0;
const LAST: u16 = WallsState::SIDE - 1;

/// A box from one corner to the other.
type Boxed = [Vec3; 2];

/// How far one sees from the zero, among these boxes. One sees the inner sides of a box around it.
fn far(boxes: &[Boxed], way: Vec3) -> f32 {
    let through = |corners: &Boxed| {
        let [one, other] = corners.map(|corner| corner / way);
        let (from, to) = (one.min(other).max_element(), one.max(other).min_element());
        (from <= to && to > 0.0).then_some(if from > 0.0 { from } else { to })
    };
    boxes.iter().filter_map(through).fold(RADIUS, f32::min)
}

fn number(map: &[u32], [column, row]: [u16; 2]) -> [f32; 3] {
    WallsState::parts(map[usize::from(row) * usize::from(WallsState::SIDE) + usize::from(column)])
}

fn all() -> impl Iterator<Item = [u16; 2]> {
    (0..=LAST).flat_map(|row| (0..=LAST).map(move |column| [column, row]))
}

fn looks_to(at: [u16; 2]) -> Vec3 {
    way(middle(across(at).0))
}

#[test]
fn the_numbers_look_to_all_sides_and_neighbours_look_nearly_the_same_way() {
    // Over the edge too, but for the four corners, which are all straight down.
    let is_corner =
        |[column, row]: [u16; 2]| [column, row].iter().all(|one| *one == 0 || *one == LAST);
    for [column, row] in all().filter(|at| !is_corner(*at)) {
        let next = [[column + 1, row], [column, row + 1]];
        for next in next
            .into_iter()
            .filter(|at| at[0].max(at[1]) <= LAST && !is_corner(*at))
        {
            let turn = looks_to([column, row]).angle_between(looks_to(next));
            assert!(turn.to_degrees() < 5.0, "{column}, {row}: {turn}");
        }
    }
    let ways: Vec<_> = WallsState::ways().collect();
    assert_eq!(ways.len(), 62 * 62);
    for (number, way) in ways.iter().enumerate() {
        assert!((way.length() - 1.0).abs() < 1e-5);
        assert_eq!(WallsState::number(*way * 3.0), number);
    }
    // Whichever way one looks, a number looks nearly there too.
    for number in 0..500_u16 {
        let up = 1.0 - (f32::from(number) + 0.5) / 250.0;
        let (sin, cos) = (f32::from(number) * 2.4).sin_cos();
        let way = Vec3::new(cos, 0.0, sin) * (1.0 - up * up).sqrt() + Vec3::Y * up;
        let nearest = ways.iter().map(|other| other.angle_between(way));
        let nearest = nearest.fold(f32::MAX, f32::min).to_degrees();
        assert!(nearest < 3.0, "{way}: {nearest} degrees");
    }
}

#[test]
fn a_number_says_two_distances_and_how_much_is_the_nearer_one() {
    let [near, beside, share] = WallsState::parts(packed(RADIUS, [2.0, 6.0], 0.25));
    assert!(
        (near - 0.25).abs() < 1e-4 && (beside - 0.75).abs() < 1e-4,
        "{near} {beside}"
    );
    assert!((share - 0.25).abs() < 0.01, "{share}");
    assert_eq!(
        WallsState::parts(packed(RADIUS, [RADIUS, 99.0], 1.0)),
        [1.0; 3]
    );
}

/// The floor, the ceiling and the walls of a room are flat, and nothing of them lies behind another, also in the corners.
#[test]
fn a_room_with_nothing_in_it_has_one_thing_in_every_direction() {
    let room = [Vec3::new(-3.0, -1.2, -5.0), Vec3::new(2.5, 1.7, 4.0)];
    let mut looks = 0;
    let map = WallsState::around(RADIUS, |way| {
        looks += 1;
        far(&[room], way)
    });
    for at in all() {
        let [near, _, share] = number(&map, at);
        let expected = far(&[room], looks_to(at)) / RADIUS;
        assert!(
            (near - expected).abs() < 1e-4,
            "{at:?}: {near} and not {expected}"
        );
        assert_eq!(share, 1.0, "{at:?}");
    }
    println!("{looks} looks into an empty room");
    assert!(looks < 10_000, "{looks}");
}

/// How much of the light is taken from a place, as `walls.wesl` works it out for one that faces the lamp.
fn dark(map: &[u32], place: Vec3) -> f32 {
    let at = (folded(place) * 0.5 + 0.5) * 62.0 + 0.5;
    let (first, share) = (at.floor(), at.fract());
    let part = |east: f32, south: f32| {
        let part = (1.0 - (east - share.x).abs()) * (1.0 - (south - share.y).abs());
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "it is below 64"
        )]
        let at = [first.x + east, first.y + south].map(|one| one as u16);
        let [near, beside, share] = number(map, at);
        let takes = |far: f32| f32::from(u8::from(far * RADIUS + 0.2 < place.length()));
        part * (takes(near) * share + takes(beside) * (1.0 - share))
    };
    part(0.0, 0.0) + part(1.0, 0.0) + part(0.0, 1.0) + part(1.0, 1.0)
}

/// A shelf is thinner than one direction of the map is wide. So its shadow is wider than it should be and not as dark, but along all
/// of the shelf it takes as much light as it should.
#[test]
fn a_thin_board_throws_an_even_shadow() {
    let wall = [Vec3::new(-9.0, -9.0, -4.0), Vec3::new(9.0, 9.0, -3.0)];
    // The last one is nearly as high as the lamp. There the map is folded, and it is less even.
    let boards = [
        (0.38, 0.04, 0.2),
        (0.68, 0.03, 0.2),
        (0.28, 0.04, 0.2),
        (-0.6, 0.03, 0.2),
        (0.1, 0.03, 0.3),
    ];
    for (high, thick, differs) in boards {
        let board = [
            Vec3::new(-1.5, high, -2.65),
            Vec3::new(1.5, high + thick, -2.35),
        ];
        let look = |way: Vec3| far(&[wall, board], way);
        // All that is taken on a line down the wall for each 5 centimetres along the board: the least and the most of it.
        let taken = |map: &[u32]| {
            let line = |east: i8| {
                let steps = (-150..=150_i16).map(|up| f32::from(up) / 100.0);
                let place = |up| Vec3::new(f32::from(east) / 20.0, up, -3.0);
                steps.map(|up| dark(map, place(up))).sum::<f32>() / 100.0
            };
            let lines = (-20..=20).map(line);
            lines.fold((f32::MAX, 0.0_f32), |(least, most), line| {
                (least.min(line), most.max(line))
            })
        };
        // From the lowest of its edges to the highest one, as they are seen on the wall.
        let [low, up] = [high, high + thick].map(|edge| [edge / 2.35, edge / 2.65]);
        let real = 3.0 * (up[0].max(up[1]) - low[0].min(low[1]));
        let (least, most) = taken(&WallsState::around(RADIUS, look));
        // With one look for each number it is a row of dots.
        let ways: Vec<_> = WallsState::ways().collect();
        let once = all().map(|at| {
            let far = look(ways[index(across(at).0)]);
            packed(RADIUS, [far; 2], 1.0)
        });
        let dots = taken(&once.collect::<Vec<_>>());
        println!("{high} m high: {least} to {most} of {real} m, and with one look {dots:?}");
        let is_even = least > (1.0 - differs) * real && most < (1.0 + differs) * real;
        assert!(is_even, "{high}");
        assert!(dots.0 < 0.5 * real || dots.1 > 1.5 * real, "{high}");
    }
}
