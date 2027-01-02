// SPDX-License-Identifier: GPL-3.0-only

//! The tests of the steps that need whole scenes: the same result in every order of arrival, over ten
//! thousand made-up cases, ten thousand textures that do not fit, and a near texture that keeps its
//! sharpness while new textures arrive.

use super::super::aim::Level;
use super::super::need::Sight;
use super::steps_tests::{
    SETTING, chain, chain_flat, chain_squared, check, counted, loads, report_done, settle, sight,
    step_done, top,
};
use super::*;

/// A small deterministic generator, so the cases are the same on every machine.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

/// One texture of a made-up scene: its number, its chain, and the things that see it, each with the need
/// it keeps.
type SceneTexture = (TextureId, Chain, Vec<(ThingId, u32)>);

/// One made-up scene: the textures with their chains and the things that see them, each with the need it
/// keeps, and the budget they are held to.
struct Scene {
    textures: Vec<SceneTexture>,
    limit: u64,
    step_bytes: u64,
    floor_bytes: u64,
}

impl Scene {
    /// A random scene: any chains whose bytes never grow as the sizes shrink, any needs, any limit and
    /// allowances.
    fn random(rng: &mut Rng) -> Self {
        let count = 1 + rng.below(5);
        let mut textures = Vec::new();
        let mut whole = 0_u64;
        let mut thing = 0_u32;
        for id in 1..=u32::try_from(count).expect("at most five textures") {
            let largest = 1_u32 << rng.below(9);
            let depths = u64::from(largest.trailing_zeros()) + 1;
            let depth = u32::try_from(1 + rng.below(depths)).expect("a depth below ten");
            // From the smallest size up, each larger size costs at least as many bytes, up to a thousand
            // more: the bytes never grow as the sizes shrink.
            let mut levels: Vec<Level> = Vec::new();
            let mut bytes = rng.below(1000);
            for i in (0..depth).rev() {
                levels.push(Level {
                    size: largest >> i,
                    bytes,
                });
                whole = whole.saturating_add(bytes);
                bytes = bytes.saturating_add(rng.below(1000));
            }
            levels.reverse();
            let chain = Chain::new(levels).expect("a halving chain whose bytes grow with the size");
            let things = (0..=rng.below(3))
                .map(|_| {
                    thing += 1;
                    let need = u32::try_from(1 + rng.below(u64::from(largest)))
                        .expect("a need at most the largest size");
                    (ThingId(thing), need)
                })
                .collect();
            textures.push((TextureId(id), chain, things));
        }
        Scene {
            textures,
            limit: rng.below(2_u64.saturating_mul(whole).saturating_add(1)),
            step_bytes: 1 + rng.below(300),
            floor_bytes: 1 + rng.below(60),
        }
    }

    /// Every change of the scene, as one sight per thing, in the given order.
    fn changes(&self, order: &[usize]) -> Vec<Change> {
        let flat: Vec<(ThingId, TextureId, u32, u32)> = self
            .textures
            .iter()
            .flat_map(|(id, chain, things)| {
                let largest = chain.levels()[0].size;
                things
                    .iter()
                    .map(move |(thing, need)| (*thing, *id, *need, largest))
            })
            .collect();
        order
            .iter()
            .map(|&at| {
                let (thing, texture, need, largest) = flat[at];
                Change::Seen {
                    thing,
                    texture,
                    sight: sight_for(need, largest),
                }
            })
            .collect()
    }

    /// The number of changes.
    fn len(&self) -> usize {
        self.textures
            .iter()
            .map(|(_, _, things)| things.len())
            .sum()
    }

    /// The number of sizes over all the chains, the bound of the steps a scene needs to come to rest.
    fn levels(&self) -> usize {
        self.textures
            .iter()
            .map(|(_, chain, _)| chain.levels().len())
            .sum()
    }
}

/// A sight that needs exactly `need` pixels of a texture whose largest size is `largest`.
fn sight_for(need: u32, largest: u32) -> Sight {
    assert!((1..=largest).contains(&need));
    let setting = Setting {
        fov_y: std::f64::consts::FRAC_PI_2,
        sharpness: 1.0,
    };
    let metres_per_pixel = 2.0 * 50.0 * (setting.fov_y / 2.0).tan() / 1000.0;
    let tpp = f64::from(largest) * setting.sharpness / (f64::from(need) - 0.5);
    let sight = Sight {
        distance: 50.0,
        density: tpp / metres_per_pixel,
        picture_height: 1000.0,
    };
    assert_eq!(needed_size(&sight, &setting, largest), need);
    sight
}

/// Runs the scene's changes in the given order, one per step or in random batches, then empty steps to
/// rest, and gives the sizes everything came to rest at. Every load is reported as done within the
/// picture, as a caller whose reads finish in the same picture.
fn run(
    scene: &Scene,
    order: &[usize],
    batches: bool,
    rng: &mut Rng,
) -> (Vec<(u32, u32)>, u64, u64) {
    let setting = Setting {
        fov_y: std::f64::consts::FRAC_PI_2,
        sharpness: 1.0,
    };
    let mut budget = Budget::new(scene.limit, scene.step_bytes, scene.floor_bytes, setting);
    for (id, chain, _) in &scene.textures {
        assert!(budget.add_texture(*id, chain.clone()));
    }
    let changes = scene.changes(order);
    let mut at = 0;
    while at < changes.len() {
        let take = if batches {
            1 + usize::try_from(rng.below(4)).expect("a batch below five")
        } else {
            1
        };
        let end = (at + take).min(changes.len());
        let plan = budget.step(&changes[at..end]);
        check(&budget, &plan, scene.limit);
        report_done(&mut budget, &plan);
        at = end;
    }
    let bound = scene.levels() + 4;
    let mut rested = false;
    for _ in 0..bound {
        let plan = budget.step(&[]);
        check(&budget, &plan, scene.limit);
        report_done(&mut budget, &plan);
        if plan.give_up.is_empty() && plan.load.is_empty() {
            rested = true;
            break;
        }
    }
    assert!(
        rested,
        "the scene did not come to rest within {bound} steps"
    );
    let plan = budget.step(&[]);
    assert!(
        plan.give_up.is_empty() && plan.load.is_empty(),
        "rest is not rest"
    );
    check(&budget, &plan, scene.limit);
    let tops = scene
        .textures
        .iter()
        .map(|(id, _, _)| (id.0, top(&budget, id.0)))
        .collect();
    (tops, budget.total(), plan.over)
}

#[test]
fn the_same_result_in_every_order_ten_thousand_random_cases() {
    for case in 0..10_000_u64 {
        let mut rng = Rng(0x9E37_79B9_7F4A_7C15 ^ case.wrapping_mul(0x100_0000_01B3));
        let scene = Scene::random(&mut rng);
        let mut order: Vec<usize> = (0..scene.len()).collect();
        // The same changes in the order they were made up, one per step.
        let first = run(&scene, &order, false, &mut rng);
        // The same changes shuffled, in random batches.
        for i in (1..order.len()).rev() {
            let j = usize::try_from(rng.below(i as u64 + 1)).expect("an index inside the order");
            order.swap(i, j);
        }
        let second = run(&scene, &order, true, &mut rng);
        assert_eq!(
            first, second,
            "case {case} came to different sizes in a different order"
        );
    }
}

#[test]
fn a_size_larger_than_the_allowance_loads_alone_despite_new_arrivals() {
    // A near texture whose next sizes are larger than the whole allowance of a step loads alone in its
    // step, even while new textures with a larger lack and smaller next sizes arrive in every picture:
    // its raise joins the line when it begins to wait, what joins later joins behind it, and the first
    // of the line loads in every step whatever its size — so it loads alone although it is larger than
    // the whole allowance. The ticket asks for a near texture to be as sharp as without the budget
    // after at most 30 pictures.
    let mut budget = Budget::new(1_000_000_000, 8, 8, SETTING);
    for id in 1..=64 {
        assert!(budget.add_texture(TextureId(id), chain_flat()));
    }
    // The near texture first sees its texture at a need covered by the size of 128 and comes to rest
    // there; then it comes nearer, and its next sizes cost 16, 32 and 64 bytes against an allowance of 8.
    step_done(
        &mut budget,
        &[Change::Seen {
            thing: ThingId(1),
            texture: TextureId(1),
            sight: sight(100),
        }],
    );
    settle(&mut budget, 20);
    assert_eq!(top(&budget, 1), 3);
    step_done(
        &mut budget,
        &[Change::Seen {
            thing: ThingId(1),
            texture: TextureId(1),
            sight: sight(1000),
        }],
    );
    // A new texture arrives in every picture, each with a need of 100: on its smallest size its lack is
    // larger than the near texture's, and its next sizes all fit the allowance.
    let mut pictures = 0;
    for id in 2..=64_u32 {
        let plan = step_done(
            &mut budget,
            &[Change::Seen {
                thing: ThingId(id),
                texture: TextureId(id),
                sight: sight(100),
            }],
        );
        pictures += 1;
        check(&budget, &plan, 1_000_000_000);
        if top(&budget, 1) == 0 {
            break;
        }
    }
    assert_eq!(top(&budget, 1), 0, "the near texture never came sharp");
    assert!(
        pictures <= 30,
        "the near texture took {pictures} pictures to come sharp"
    );
}

#[test]
fn the_smallest_sizes_load_on_their_own_allowance_and_do_not_eat_the_rest() {
    // Four bytes of raises and one byte of floors in a step. A near texture that wants the largest size
    // grows one size every step, even while a new texture comes into sight in every step: the floors load
    // on their own allowance, and a size larger than the whole allowance of the raises loads alone in its
    // step. The new textures need only their smallest size, so they never compete for the raises.
    let mut budget = Budget::new(100_000, 4, 1, SETTING);
    for id in 1..=8 {
        budget.add_texture(TextureId(id), chain());
    }
    let mut expected_top = 10;
    for step in 1..=5_u32 {
        let plan = step_done(
            &mut budget,
            &[Change::Seen {
                thing: ThingId(step),
                texture: TextureId(step),
                sight: sight(if step == 1 { 1000 } else { 1 }),
            }],
        );
        assert_eq!(plan.over, 0);
        assert_eq!(budget.total(), counted(&budget));
        assert!(budget.total() <= 100_000);
        if step > 1 {
            assert_eq!(top(&budget, step), 10, "the new texture holds its floor");
            expected_top -= 1;
        }
        assert_eq!(
            top(&budget, 1),
            expected_top,
            "the near texture grew in step {step}"
        );
    }
}

#[test]
fn the_aim_is_reached_after_a_number_of_steps_that_can_be_worked_out() {
    // Three bytes of raises and one byte of floors in a step, one texture that wants everything. The floor
    // loads in the first step and the size of 2 in the second; then every size is larger than the whole
    // allowance and loads alone in its own step: eleven steps in all, worked out by hand.
    let mut budget = Budget::new(10_000, 3, 1, SETTING);
    budget.add_texture(TextureId(1), chain());
    let mut steps: Vec<Vec<u32>> = Vec::new();
    steps.push(loads(&step_done(
        &mut budget,
        &[Change::Seen {
            thing: ThingId(1),
            texture: TextureId(1),
            sight: sight(1000),
        }],
    )));
    for _ in 0..10 {
        steps.push(loads(&step_done(&mut budget, &[])));
    }
    assert_eq!(
        steps,
        [
            vec![1],
            vec![2],
            vec![4],
            vec![8],
            vec![16],
            vec![32],
            vec![64],
            vec![128],
            vec![256],
            vec![512],
            vec![1024]
        ]
    );
    assert_eq!(budget.total(), 2047);
    assert_eq!(budget.total(), counted(&budget));
    // The twelfth step does nothing: the aim is reached.
    assert_eq!(budget.step(&[]), Plan::default());
}

#[test]
fn never_above_the_limit_unless_the_smallest_sizes_alone_do_not_fit() {
    // A limit that holds: no step holds more than it, and the plan says 0 over.
    let mut budget = Budget::new(100, 100, 100, SETTING);
    budget.add_texture(TextureId(1), chain());
    budget.add_texture(TextureId(2), chain());
    let plan = step_done(
        &mut budget,
        &[
            Change::Seen {
                thing: ThingId(1),
                texture: TextureId(1),
                sight: sight(1000),
            },
            Change::Seen {
                thing: ThingId(2),
                texture: TextureId(2),
                sight: sight(1000),
            },
        ],
    );
    assert!(budget.total() <= 100);
    assert_eq!(plan.over, 0);
    assert_eq!(budget.total(), counted(&budget));
    for _ in 0..8 {
        let plan = step_done(&mut budget, &[]);
        assert!(budget.total() <= 100);
        assert_eq!(plan.over, budget.total().saturating_sub(100));
        assert_eq!(budget.total(), counted(&budget));
    }
    // A limit below the smallest sizes alone: every texture in sight holds their smallest size, the total
    // stands above the limit by exactly that shortfall, and the plan says it.
    let mut budget = Budget::new(1, 100, 100, SETTING);
    for id in 1..=3 {
        budget.add_texture(TextureId(id), chain());
    }
    for id in 1..=3_u32 {
        let plan = step_done(
            &mut budget,
            &[Change::Seen {
                thing: ThingId(id),
                texture: TextureId(id),
                sight: sight(1000),
            }],
        );
        let floors: u64 = budget
            .textures
            .values()
            .filter(|t| !t.needs.is_empty())
            .map(|t| t.chain.bytes(t.chain.len() - 1))
            .sum();
        assert!(budget.total() <= floors.max(1));
        assert_eq!(plan.over, budget.total().saturating_sub(1));
        assert_eq!(budget.total(), counted(&budget));
    }
    let plan = budget.step(&[]);
    assert!(plan.give_up.is_empty() && plan.load.is_empty());
    assert_eq!(plan.over, 2);
    assert_eq!(budget.total(), 3);
    for id in 1..=3 {
        assert_eq!(top(&budget, id), 10);
    }
}

#[test]
fn the_same_things_and_needs_come_to_the_same_sizes_whatever_came_first() {
    // Two chains whose sizes cost their size squared, a limit of 360000 bytes, needs of 300 and 1000.
    // Every order of arrival must come to the same sizes.
    let scene = |order: [u32; 2]| {
        let mut budget = Budget::new(360_000, 1_000_000_000, 1_000_000_000, SETTING);
        budget.add_texture(TextureId(1), chain_squared());
        budget.add_texture(TextureId(2), chain_squared());
        let need_of = |id: u32| if id == 1 { 300 } else { 1000 };
        for id in order {
            let plan = step_done(
                &mut budget,
                &[Change::Seen {
                    thing: ThingId(id),
                    texture: TextureId(id),
                    sight: sight(need_of(id)),
                }],
            );
            assert!(budget.total() <= 360_000, "step over the budget");
            assert_eq!(plan.over, budget.total().saturating_sub(360_000));
            assert_eq!(budget.total(), counted(&budget));
        }
        for _ in 0..200 {
            let plan = step_done(&mut budget, &[]);
            assert!(budget.total() <= 360_000);
            assert_eq!(budget.total(), counted(&budget));
            if plan.give_up.is_empty() && plan.load.is_empty() {
                return (top(&budget, 1), top(&budget, 2), budget.total());
            }
        }
        panic!("the scene did not come to rest");
    };
    let first = scene([1, 2]);
    assert_eq!(
        scene([2, 1]),
        first,
        "the order of arrival changed the sizes"
    );
}

#[test]
fn a_near_texture_comes_sharp_while_two_new_textures_arrive_in_every_picture() {
    // Two new textures in every picture, already flowing when the thing comes nearer: their raises with
    // a lack above the near one's — four groups of 100, 50, 25 and 12.5 against the near one's 7.8 —
    // fill the allowance of 8 exactly, eight one-byte raises a picture. Before the lines, the near
    // texture never came sharp: the loading ended each step at exactly the allowance, so the near one
    // was never reached. Now every wait has a place in a line given when it begins, what joins later
    // joins behind it, and the first of the line loads in every step whatever its size — so the near
    // texture's raises are planned after at most as many steps as there were others before them when
    // they joined, and one more.
    let mut budget = Budget::new(1_000_000_000, 8, 8, SETTING);
    for id in 1..=400 {
        assert!(budget.add_texture(TextureId(id), chain_flat()));
    }
    step_done(
        &mut budget,
        &[Change::Seen {
            thing: ThingId(1),
            texture: TextureId(1),
            sight: sight(100),
        }],
    );
    settle(&mut budget, 20);
    assert_eq!(top(&budget, 1), 3);
    // Ten pictures of arrivals first, two in each picture.
    let mut id = 2_u32;
    for _ in 0..10 {
        let plan = step_done(
            &mut budget,
            &[
                Change::Seen {
                    thing: ThingId(id),
                    texture: TextureId(id),
                    sight: sight(100),
                },
                Change::Seen {
                    thing: ThingId(id + 1),
                    texture: TextureId(id + 1),
                    sight: sight(100),
                },
            ],
        );
        check(&budget, &plan, 1_000_000_000);
        id += 2;
    }
    // The thing comes nearer: the near texture wants the largest size, three raises of 16, 32 and 64
    // bytes against an allowance of 8, each loading alone in its step once it is the first of the line.
    let plan = step_done(
        &mut budget,
        &[Change::Seen {
            thing: ThingId(1),
            texture: TextureId(1),
            sight: sight(1000),
        }],
    );
    check(&budget, &plan, 1_000_000_000);
    let mut pictures = 0;
    while id <= 400 && top(&budget, 1) != 0 {
        let plan = step_done(
            &mut budget,
            &[
                Change::Seen {
                    thing: ThingId(id),
                    texture: TextureId(id),
                    sight: sight(100),
                },
                Change::Seen {
                    thing: ThingId(id + 1),
                    texture: TextureId(id + 1),
                    sight: sight(100),
                },
            ],
        );
        check(&budget, &plan, 1_000_000_000);
        pictures += 1;
        id += 2;
    }
    assert_eq!(
        top(&budget, 1),
        0,
        "the near texture never came sharp in {pictures} pictures"
    );
}

#[test]
fn a_near_texture_with_a_higher_number_gets_its_smallest_size_while_lower_numbers_come_and_go() {
    // The floor allowance is exactly two smallest sizes of one byte. In every picture two textures with
    // lower numbers come into sight and the two before them go out of sight, so the floors are always
    // taken by the lower numbers: the near texture with the higher number never loaded its smallest
    // size, because the floors were served in the order of the numbers and a first was remembered only
    // when one did not fit, which never happened here. Now everything that waits has a place in a line
    // given when it begins to wait, and the first of the line loads in every step.
    let mut budget = Budget::new(1_000_000, 0, 2, SETTING);
    for id in 1..=4_u32 {
        assert!(budget.add_texture(TextureId(id), chain()));
    }
    assert!(budget.add_texture(TextureId(100), chain()));
    // Picture 1: the two lower numbers and the near texture come into sight together.
    step_done(
        &mut budget,
        &[
            Change::Seen {
                thing: ThingId(1),
                texture: TextureId(1),
                sight: sight(1),
            },
            Change::Seen {
                thing: ThingId(2),
                texture: TextureId(2),
                sight: sight(1),
            },
            Change::Seen {
                thing: ThingId(100),
                texture: TextureId(100),
                sight: sight(1000),
            },
        ],
    );
    // The near texture joined the line with two others before it, so the promise plans it within three
    // pictures. The lower numbers keep coming and going, two in every picture.
    for picture in 2..=6_u32 {
        let (gone, seen) = if picture % 2 == 0 {
            ([1, 2], [3, 4])
        } else {
            ([3, 4], [1, 2])
        };
        let mut changes = vec![
            Change::Gone {
                thing: ThingId(gone[0]),
            },
            Change::Gone {
                thing: ThingId(gone[1]),
            },
        ];
        for id in seen {
            changes.push(Change::Seen {
                thing: ThingId(id),
                texture: TextureId(id),
                sight: sight(1),
            });
        }
        let plan = step_done(&mut budget, &changes);
        check(&budget, &plan, 1_000_000);
        if picture >= 3 {
            assert_eq!(
                top(&budget, 100),
                10,
                "the near texture still holds nothing in picture {picture}"
            );
        }
    }
    assert_eq!(
        top(&budget, 100),
        10,
        "the near texture never got its smallest size"
    );
}

#[test]
fn what_joins_later_in_the_same_step_does_not_go_before_what_waited_since_its_beginning() {
    // One raise of two bytes against an allowance of one byte, so a step plans exactly one raise.
    // Texture 2's raise joins in the recompute at the beginning of step 2; texture 1's next raise joins
    // later in the same step, when the load planned in step 2 is reported done, and has the lower
    // number. Under the old rule both waits carried the same step as their age, so the lower number
    // went first and texture 1's later raise was planned before texture 2's earlier one. Now the place
    // in the line is given when the wait begins, so the earlier wait goes first.
    let mut budget = Budget::new(1_000_000, 1, 100, SETTING);
    assert!(budget.add_texture(TextureId(1), chain()));
    assert!(budget.add_texture(TextureId(2), chain()));
    // Step 1: both floors load; texture 1 wants everything, texture 2 only its smallest size.
    let plan = budget.step(&[
        Change::Seen {
            thing: ThingId(1),
            texture: TextureId(1),
            sight: sight(1000),
        },
        Change::Seen {
            thing: ThingId(2),
            texture: TextureId(2),
            sight: sight(1),
        },
    ]);
    assert_eq!(loads(&plan), [1, 1]);
    for planned in &plan.load {
        assert!(budget.loaded(planned.texture, planned.id));
    }
    // Step 2: texture 2 comes nearer, so its raise joins at the beginning of the step; the step plans
    // texture 1's raise (the larger lack), and its report pushes texture 1's next raise later in the
    // same step.
    let plan = budget.step(&[Change::Seen {
        thing: ThingId(2),
        texture: TextureId(2),
        sight: sight(500),
    }]);
    assert_eq!(loads(&plan), [2]);
    assert_eq!(plan.load[0].texture, TextureId(1));
    for planned in &plan.load {
        assert!(budget.loaded(planned.texture, planned.id));
    }
    // Step 3: both raises wait. The one that joined first — texture 2's, from the beginning of step 2 —
    // must be planned now, not texture 1's, which joined later in the same step with a lower number.
    let plan = budget.step(&[]);
    assert_eq!(plan.load.len(), 1);
    assert_eq!(
        plan.load[0].texture,
        TextureId(2),
        "the raise that joined later in the same step went before the one that waited since its beginning"
    );
}
