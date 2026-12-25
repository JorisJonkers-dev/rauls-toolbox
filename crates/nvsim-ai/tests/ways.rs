// SPDX-License-Identifier: GPL-3.0-only

//! Ways over ground that comes from the records of a plugin, and 200 made-up grounds on which the search has to agree with
//! a slow one that is too simple to be wrong.

mod made;

use made::cells::{Cell, WORLD, plugins, table};
use made::{Drawn, teleport};
use nvdata_testkit::rng::Rng;
use nvsim_ai::numbers::{KEPT_FROM_A_CORNER, ORDINARY, PREFERRED, STEPS_IN_A_UNIT, WATER};
use nvsim_ai::{Grounds, NoWay, Search, Spot, Way};
use nvsim_core::Forms;
use nvsim_testkit::{id, placed};
use nvsim_world::Space;

const SIDE: f32 = 128.0;
const ROOM: u32 = 0x10;

fn grounds(cells: Vec<Cell>) -> Grounds {
    let table = table(&plugins(cells, &[]), nvsim_ai::forms::register);
    Grounds::of(Forms::new(&table))
}

/// The ground of one room.
fn of_a_room(drawn: &Drawn) -> Grounds {
    grounds(vec![(ROOM, None, vec![drawn.record(0x20, ROOM)])])
}

fn inside(room: u32, at: [f32; 3]) -> Spot {
    let space = Space::Inside(id(0, room));
    Spot { space, at }
}

fn outside(at: [f32; 3]) -> Spot {
    let space = Space::World(id(0, WORLD));
    Spot { space, at }
}

fn find(grounds: &Grounds, from: Spot, to: Spot) -> Result<Way, NoWay> {
    let mut search = Search::new(grounds, from, to)?;
    search.run(grounds, u32::MAX).expect("it ends")
}

fn long([a, b]: [[f32; 3]; 2]) -> f64 {
    let along = |axis: usize| f64::from(b[axis]) - f64::from(a[axis]);
    (0..3).map(|axis| along(axis).powi(2)).sum::<f64>().sqrt()
}

/// How long a way without doors is.
fn length(from: Spot, way: &Way) -> f64 {
    let mut at = from.at;
    let parts = way
        .stops
        .iter()
        .map(|stop| long([std::mem::replace(&mut at, stop.at), stop.at]));
    parts.sum()
}

#[test]
fn in_a_room_with_a_pillar_the_way_goes_round_it() {
    let grounds = of_a_room(&Drawn::squares(
        &[".....", ".....", "..#..", "....."],
        SIDE,
        [0.0; 3],
    ));
    let [from, to] = [[64.0, 190.0, 0.0], [576.0, 190.0, 0.0]].map(|at| inside(ROOM, at));
    let way = find(&grounds, from, to).unwrap();
    // The pillar is from 256 to 384, and from 128 to 256. The way round the south is shorter by a little.
    let bends: Vec<_> = way.stops.iter().map(|stop| stop.at).collect();
    assert_eq!(bends, [[256.0, 104.0, 0.0], [384.0, 104.0, 0.0], to.at]);
    let shortest = long([from.at, [256.0, 128.0, 0.0]]) * 2.0 + 128.0;
    let share = length(from, &way) / shortest;
    assert!((1.0..1.06).contains(&share), "{share}");
}

#[test]
fn in_a_mesh_with_a_hole_the_way_stays_on_the_ground() {
    let picture = ["......", ".####.", ".#..#.", ".#.##.", ".#....", "......"];
    let grounds = of_a_room(&Drawn::squares(&picture, SIDE, [0.0; 3]));
    // Out of the pocket in the middle, which opens to the south and east.
    let [from, to] = [[450.0, 448.0, 0.0], [64.0, 448.0, 0.0]].map(|at| inside(ROOM, at));
    let way = find(&grounds, from, to).unwrap();
    assert!(length(from, &way) > 750.0, "{way:?}");
    for part in std::iter::once(from.at)
        .chain(way.stops.iter().map(|stop| stop.at))
        .collect::<Vec<_>>()
        .windows(2)
    {
        for step in 0..=100_u8 {
            let share = f32::from(step) / 100.0;
            let at = [0, 1, 2].map(|axis| part[0][axis] + (part[1][axis] - part[0][axis]) * share);
            assert!(
                grounds.floor(inside(ROOM, at), 1.0).is_some(),
                "{at:?} is in the hole"
            );
        }
    }
}

#[test]
fn a_place_that_nothing_joins_cannot_be_reached() {
    let grounds = of_a_room(&Drawn::squares(&["..#.."], SIDE, [0.0; 3]));
    let [here, there] = [[64.0, 64.0, 0.0], [576.0, 64.0, 0.0]].map(|at| inside(ROOM, at));
    assert_eq!(find(&grounds, here, there), Err(NoWay::NotJoined));
}

/// Two rooms, the second far away from the first, and the two sides of a door between them.
fn rooms(is_locked: bool) -> Grounds {
    let mut here = Drawn::squares(&["..", ".."], SIDE, [0.0; 3]);
    here.doors = vec![(0x30, here.at(1, 1)[0])];
    let mut there = Drawn::squares(&["..."], SIDE, [5000.0, 5000.0, 700.0]);
    there.doors = vec![(0x31, there.at(0, 0)[1])];
    let door = placed(0x30, 7, [256.0, 192.0, 0.0]);
    let mut door = teleport(door, 0x31, [5030.0, 5064.0, 700.0], 0.0);
    if is_locked {
        door = door.sub(b"XLOC", &[&[25][..], &[0; 11]].concat());
    }
    let back = placed(0x31, 7, [5000.0, 5064.0, 700.0]);
    let back = teleport(back, 0x30, [220.0, 192.0, 0.0], 0.0);
    grounds(vec![
        (ROOM, None, vec![here.record(0x20, ROOM), door]),
        (0x11, None, vec![there.record(0x21, 0x11), back]),
    ])
}

#[test]
fn a_way_leads_through_a_door_into_another_room_and_back() {
    let grounds = rooms(false);
    let (from, to) = (
        inside(ROOM, [30.0, 30.0, 0.0]),
        inside(0x11, [5300.0, 5064.0, 700.0]),
    );
    let way = find(&grounds, from, to).unwrap();
    let doors: Vec<_> = way.stops.iter().map(|stop| stop.door).collect();
    assert_eq!(doors, [Some(id(0, 0x30)), None], "{way:?}");
    let [before, goal] = [way.stops[0].at, way.stops[1].at];
    assert!(long([before, [256.0, 192.0, 0.0]]) < 60.0, "{before:?}");
    assert_eq!(goal, to.at);
    let back = find(&grounds, to, from).unwrap();
    assert_eq!(back.stops[0].door, Some(id(0, 0x31)));
    // Both ways are as long, up to where somebody arrives.
    assert_eq!(back.stops.last().unwrap().at, from.at);
}

#[test]
fn a_locked_door_is_no_way_out() {
    let (from, to) = (
        inside(ROOM, [30.0, 30.0, 0.0]),
        inside(0x11, [5300.0, 5064.0, 700.0]),
    );
    let grounds = rooms(true);
    assert_eq!(find(&grounds, from, to), Err(NoWay::NotJoined));
    assert!(find(&grounds, to, from).is_ok(), "the other side is open");
}

#[test]
fn a_way_goes_over_the_border_of_two_cells_where_they_are_joined() {
    let grid = |x: f32| [x, 0.0, 0.0];
    let picture = [".#", "..", ".."];
    let mut west = Drawn::squares(&picture, SIDE, grid(4096.0 - 2.0 * SIDE));
    let mut east = Drawn::squares(&["..", "..", "#."], SIDE, grid(4096.0));
    let joined = |west: &Drawn, east: Option<&Drawn>| {
        let mut cells = vec![(0x11, Some([0, 0]), vec![west.record(0x21, 0x11)])];
        cells.extend(east.map(|east| (0x12, Some([1, 0]), vec![east.record(0x22, 0x12)])));
        grounds(cells)
    };
    let apart = joined(&west, Some(&east));
    Drawn::join((&mut west, 0x21), (&mut east, 0x22));
    let grounds = joined(&west, Some(&east));
    let [from, to] = [[3900.0, 30.0, 0.0], [4300.0, 350.0, 0.0]].map(outside);
    let way = find(&grounds, from, to).unwrap();
    // Only the row in the middle is joined, and the way goes through it from corner to corner.
    let share = length(from, &way) / long([from.at, to.at]);
    assert!((1.0..1.08).contains(&share), "{way:?}");
    let back = find(&grounds, to, from).unwrap();
    assert!((length(to, &back) - length(from, &way)).abs() < 1.0);
    // Two meshes that touch and are not joined are no way, and the one stands without the other.
    assert_eq!(find(&apart, from, to), Err(NoWay::NotJoined));
    let alone = joined(&west, None);
    assert!(find(&alone, from, outside([4000.0, 200.0, 0.0])).is_ok());
    assert_eq!(find(&alone, from, to), Err(NoWay::NoGroundThere));
}

/// A ground with holes, with preferred ground and water, over hills and with corners that stand askew.
struct Made {
    drawn: Drawn,
    /// The squares that are ground.
    squares: Vec<(usize, usize)>,
}

const ACROSS: u32 = 7;

fn made(rng: &mut Rng, side: f32, squares: &str) -> Made {
    let picture = picture(rng, squares);
    ground(rng, side, &picture)
}

/// Squares drawn by chance from these.
fn picture(rng: &mut Rng, squares: &str) -> Vec<String> {
    let kinds: Vec<_> = squares.chars().collect();
    let count = u32::try_from(kinds.len()).unwrap();
    let mut line = || {
        let square = |_| kinds[rng.below(count) as usize];
        (0..ACROSS).map(square).collect::<String>()
    };
    (0..ACROSS).map(|_| line()).collect()
}

fn ground(rng: &mut Rng, side: f32, picture: &[String]) -> Made {
    let picture: Vec<_> = picture.iter().map(String::as_str).collect();
    let mut drawn = Drawn::squares(&picture, side, [0.0; 3]);
    for corner in &mut drawn.corners {
        let mut askew =
            |most: f32| (f32::from(u16::try_from(rng.below(201)).unwrap()) / 100.0 - 1.0) * most;
        *corner = [
            corner[0] + askew(side * 0.2),
            corner[1] + askew(side * 0.2),
            askew(20.0),
        ];
    }
    let squares = drawn.squares.keys().copied().collect();
    Made { drawn, squares }
}

impl Made {
    /// A place on the ground.
    fn place(&self, rng: &mut Rng) -> Spot {
        let square = rng.below(u32::try_from(self.squares.len()).unwrap());
        let (column, row) = self.squares[square as usize];
        let triangle = self.drawn.at(column, row)[rng.below(2) as usize];
        let corners = self.drawn.triangles[usize::from(triangle)].corners;
        let corners = corners.map(|corner| self.drawn.corners[usize::from(corner)]);
        let middle = |axis: usize| corners.iter().map(|corner| corner[axis]).sum::<f32>() / 3.0;
        inside(ROOM, [0, 1, 2].map(middle))
    }
}

type Point = [f64; 3];

/// The lowest cost between two places, found by trying every step from every place until nothing gets cheaper.
fn slowly(grounds: &Grounds, from: Spot, to: Spot) -> Option<u64> {
    let [start, goal] = [from, to].map(|spot| grounds.nearest(spot).unwrap());
    // Every place at which a side can be crossed, with the triangle behind it.
    let mut places: Vec<(Point, u16)> = Vec::new();
    let mut of: Vec<Vec<usize>> = Vec::new();
    let count = u16::try_from(grounds.pieces()[0].mesh.triangles().len()).unwrap();
    for triangle in 0..count {
        let (corners, edges) = (
            grounds.corners(0, triangle).unwrap(),
            grounds.edges(0, triangle).unwrap(),
        );
        let mut its = Vec::new();
        for side in 0..3 {
            let Some((_, behind)) = grounds.behind(0, triangle, side) else {
                continue;
            };
            let ends = [side, (side + 1) % 3];
            let [a, b] = ends.map(|end| corners[end]);
            let kept = ends.map(|end| if edges[end] { KEPT_FROM_A_CORNER } else { 0.0 });
            let long = (a[0] - b[0]).hypot(a[1] - b[1]);
            let at = |share: f64| [0, 1, 2].map(|axis| a[axis] + (b[axis] - a[axis]) * share);
            let shares = if long > kept[0] + kept[1] {
                let [first, last] = [kept[0] / long, 1.0 - kept[1] / long];
                vec![first, f64::midpoint(first, last), last]
            } else {
                vec![kept[0] / (kept[0] + kept[1])]
            };
            for share in shares {
                its.push(places.len());
                places.push((at(share), behind));
            }
        }
        of.push(its);
    }
    let step = |a: Point, b: Point, triangle: u16| {
        let long: f64 = (0..3).map(|axis| (b[axis] - a[axis]).powi(2)).sum();
        let marks = grounds.triangle(0, triangle).unwrap().marks.0;
        let weight = match marks {
            0x40 => PREFERRED,
            0x200 => WATER,
            _ => ORDINARY,
        };
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let steps = (long.sqrt() * STEPS_IN_A_UNIT).ceil() as u64;
        steps * weight
    };
    let mut costs = vec![u64::MAX; places.len()];
    for &place in &of[usize::from(start.triangle)] {
        costs[place] = step(start.at, places[place].0, start.triangle);
    }
    let mut has_changed = true;
    while std::mem::take(&mut has_changed) {
        for place in 0..places.len() {
            let ((at, into), cost) = (places[place], costs[place]);
            if cost == u64::MAX {
                continue;
            }
            for &next in &of[usize::from(into)] {
                let there = cost + step(at, places[next].0, into);
                if there < costs[next] {
                    costs[next] = there;
                    has_changed = true;
                }
            }
        }
    }
    let ends = places.iter().zip(&costs);
    let ends = ends.filter(|((_, into), cost)| *into == goal.triangle && **cost < u64::MAX);
    let last = ends.map(|((at, _), cost)| cost + step(*at, goal.at, goal.triangle));
    let at_once = (start.triangle == goal.triangle).then(|| step(start.at, goal.at, goal.triangle));
    last.chain(at_once).min()
}

#[test]
fn on_two_hundred_grounds_the_search_finds_the_cost_of_a_slow_one() {
    let mut rng = Rng::new(519);
    let (mut found, mut none) = (0, 0);
    for ground in 0..200 {
        // On every third of them the sides have no room for a body.
        let side = if ground % 3 == 0 { 40.0 } else { SIDE };
        let made = made(&mut rng, side, "....**~###");
        let grounds = of_a_room(&made.drawn);
        let [from, to] = [(); 2].map(|()| made.place(&mut rng));
        let cost = find(&grounds, from, to).map(|way| way.cost);
        assert_eq!(cost.ok(), slowly(&grounds, from, to), "ground {ground}");
        if cost.is_ok() {
            found += 1;
        } else {
            assert_eq!(cost, Err(NoWay::NotJoined));
            none += 1;
        }
    }
    assert!(found > 100 && none > 10, "{found} ways, {none} times none");
}

/// How long the shortest line of a point without a width is, over ground that is flat. It bends only at corners at which the
/// ground ends, so every line between two of them is tried.
fn shortest(grounds: &Grounds, from: Spot, to: Spot) -> f64 {
    let mesh = &grounds.pieces()[0].mesh;
    let count = u16::try_from(mesh.triangles().len()).unwrap();
    let sides = (0..count).flat_map(|triangle| (0..3).map(move |side| (triangle, side)));
    let walls: Vec<_> = sides
        .filter(|&(triangle, side)| grounds.behind(0, triangle, side).is_none())
        .map(|(triangle, side)| {
            let corners = grounds.corners(0, triangle).unwrap();
            [corners[side], corners[(side + 1) % 3]]
        })
        .collect();
    let mut places: Vec<Point> = vec![from.at.map(f64::from), to.at.map(f64::from)];
    places.extend(walls.iter().map(|wall| wall[0]));
    let turn = |a: Point, b: Point, c: Point| {
        (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
    };
    let is_open = |a: Point, b: Point| {
        let crosses = |&[c, d]: &[Point; 2]| {
            let apart =
                |one: f64, other: f64| one * other < 0.0 && one.abs().min(other.abs()) > 1e-6;
            apart(turn(a, b, c), turn(a, b, d)) && apart(turn(c, d, a), turn(c, d, b))
        };
        // A line between two corners of a hole crosses no side and is in the hole.
        #[allow(clippy::cast_possible_truncation)]
        let middle = [0, 1, 2].map(|axis| f64::midpoint(a[axis], b[axis]) as f32);
        let there = grounds.nearest(inside(ROOM, middle));
        let is_ground = there.is_some_and(|on| {
            (on.at[0] - f64::from(middle[0])).hypot(on.at[1] - f64::from(middle[1])) < 1e-3
        });
        is_ground && !walls.iter().any(crosses)
    };
    let mut far = vec![f64::INFINITY; places.len()];
    let mut is_done = vec![false; places.len()];
    far[0] = 0.0;
    loop {
        let next = (0..places.len()).filter(|&place| !is_done[place]);
        let next = next.min_by(|a, b| far[*a].total_cmp(&far[*b])).unwrap();
        if next == 1 {
            return far[1];
        }
        is_done[next] = true;
        for place in 0..places.len() {
            let [a, b] = [next, place].map(|place| places[place]);
            let there = far[next] + (a[0] - b[0]).hypot(a[1] - b[1]);
            if !is_done[place] && there < far[place] && is_open(a, b) {
                far[place] = there;
            }
        }
    }
}

/// Two pieces of ground that touch in one corner are not joined, and a point without a width could pass there. So one of the
/// two holes at such a corner is filled.
fn open_corners(picture: &mut [String]) {
    let mut has_changed = true;
    while std::mem::take(&mut has_changed) {
        for row in 1..picture.len() {
            for column in 1..picture[row].len() {
                let is_hole = |row: usize, column: usize| picture[row].as_bytes()[column] == b'#';
                let [a, b] = [is_hole(row - 1, column - 1), is_hole(row - 1, column)];
                let [c, d] = [is_hole(row, column - 1), is_hole(row, column)];
                if a == d && b == c && a != b {
                    let column = if d { column } else { column - 1 };
                    picture[row].replace_range(column..=column, ".");
                    has_changed = true;
                }
            }
        }
    }
}

/// The README states these two numbers.
#[test]
fn a_way_is_little_longer_than_the_shortest_line_that_there_is() {
    let mut rng = Rng::new(1905);
    let mut shares = Vec::new();
    while shares.len() < 200 {
        let mut picture = picture(&mut rng, "......###");
        open_corners(&mut picture);
        let mut made = ground(&mut rng, 256.0, &picture);
        made.drawn
            .corners
            .iter_mut()
            .for_each(|corner| corner[2] = 0.0);
        let grounds = of_a_room(&made.drawn);
        let [from, to] = [(); 2].map(|()| made.place(&mut rng));
        let Ok(way) = find(&grounds, from, to) else {
            continue;
        };
        if from != to {
            shares.push(length(from, &way) / shortest(&grounds, from, to));
        }
    }
    shares.sort_by(f64::total_cmp);
    let [middle, worst] = [shares[100], shares[199]];
    println!("a way is {middle:.4} times as long in the middle, and {worst:.4} at worst");
    assert!(shares[0] > 0.9999, "{}", shares[0]);
    assert!(middle < 1.01 && worst < 1.07, "{middle} {worst}");
}
