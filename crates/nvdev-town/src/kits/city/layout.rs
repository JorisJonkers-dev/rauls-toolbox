// SPDX-License-Identifier: GPL-3.0-only

//! The city as it stands: which house is where and what became of it.

use std::f32::consts::{FRAC_PI_2, PI};

use super::ground::{self, Middle, Shop};
use super::hang;
use super::house::{Block, Side, Walls, blind, corner, edge, high, on_roof, roof, torn, wall};
use super::plan::{Plan, place};
use super::top::{self, Edge};
use super::upper::{Fell, Style};
use super::{crown, inside, look, parking, ruin, streets};
use crate::form::{Tint, count};
use crate::kit::{Frame, MODULE, State};
use Side::{East, North, South, West};
use State::{Broken, Kept, Ruined, Worn};

/// Puts a house or the square.
type House = fn(&mut Plan);

/// Everything.
pub(super) fn city() -> Plan {
    let mut plan = Plan::new();
    streets::streets(&mut plan);
    // Every house is one model.
    let houses: [(&'static str, House); 11] = [
        ("hotel", hotel),
        ("corner", corner_house),
        ("tower", tower),
        ("bank", bank),
        ("parking", cars),
        ("cinema", cinema),
        ("shops", shops),
        ("grocery", grocery),
        ("hanging", hanging),
        ("back", back_row),
        ("square", square),
    ];
    for (name, house) in houses {
        plan.block(name, house);
    }
    streets::things(&mut plan);
    signs(&mut plan);
    plan
}

/// The walls of a house on all sides that are asked for, with its edge and its roof.
fn house(p: &mut Plan, block: &Block, walls: &Walls, sides: [Option<bool>; 4], from: u32) {
    let y = high(walls.style, walls.floors);
    for (side, seen) in [North, South, East, West].into_iter().zip(sides) {
        let Some(seen) = seen else { continue };
        for (n, along) in block.sixes(side).enumerate() {
            let variant = (from + u32::try_from(n).unwrap_or(0)) % 3;
            if seen {
                wall(p, walls, block.on(side, along, 0.0), variant);
            } else {
                blind(p, walls, block.on(side, along, 0.0), variant % 2);
            }
            edge(p, walls, block.on(side, along, y), variant % 2);
        }
        corner(p, walls, block.on(side, 0.0, y));
    }
    roof(p, block, y, walls.state);
}

const NAMELESS: Shop = Shop {
    style: Style::Brick,
    front: look::CREAM,
    says: None,
    awning: None,
    opens: false,
};

fn shop(p: &mut Plan, what: &str, state: State, at: Frame, one: Shop, seed: u32) {
    p.add(&format!("shop_6_{what}"), state, at, move |name| {
        ground::shop(name, &one, seed)
    });
}

fn rear(p: &mut Plan, style: Style, state: State, at: Frame, n: u32) {
    p.add(
        &format!("rear_6_{}_{}", style.word(), ["a", "b"][n as usize % 2]),
        state,
        at,
        move |name| ground::rear(name, style, 20 + n % 2),
    );
}

const fn doors_if(yes: bool) -> Middle {
    if yes { Middle::Doors } else { Middle::Panes }
}

fn grand(p: &mut Plan, what: &str, state: State, at: Frame, doors: Middle, paint: Tint) {
    p.add(&format!("portal_6_{what}"), state, at, move |name| {
        ground::grand(name, doors, paint, true)
    });
}

/// Hotel Perihelion: eight storeys of light brick with piers, and its name on the roof.
fn hotel(p: &mut Plan) {
    let foot = ground::HIGH;
    let base = Block {
        at: [-49.0, -32.0],
        size: [18.0, 24.0],
        foot: 0.0,
    };
    for (n, along) in base.sixes(South).enumerate() {
        let at = base.on(South, along, 0.0);
        if n == 1 {
            grand(p, "teal_way", Worn, at, Middle::Way, look::TEAL);
            let leaves = at.on(Frame::at(2.0 * MODULE + 0.51, 0.0, 0.36));
            p.apart(|p| {
                p.add("leaves_teal", Worn, leaves, |name| {
                    ground::leaves(name, look::TEAL)
                });
            });
            inside::the_lobby(p);
        } else {
            grand(p, "teal", Worn, at, Middle::Panes, look::TEAL);
        }
    }
    for side in [East, West, North] {
        for (n, along) in base.sixes(side).enumerate() {
            if side == East && n > 1 {
                grand(
                    p,
                    "teal",
                    Worn,
                    base.on(side, along, 0.0),
                    Middle::Panes,
                    look::TEAL,
                );
            } else {
                rear(
                    p,
                    Style::Hotel,
                    Worn,
                    base.on(side, along, 0.0),
                    u32::try_from(n).unwrap_or(0),
                );
            }
        }
    }
    let body = Block { foot, ..base };
    let walls = Walls {
        style: Style::Hotel,
        floors: 7,
        state: Worn,
        edge: Edge::Stepped,
    };
    house(
        p,
        &body,
        &walls,
        [Some(true), Some(true), Some(true), Some(true)],
        0,
    );
    let y = high(walls.style, walls.floors);
    p.apart(|p| {
        on_roof(
            p,
            &body,
            [9.0, 21.6],
            [y, PI],
            ("letters_hotel", Worn),
            hang::letters,
        );
    });
    on_roof(p, &body, [4.0, 5.0], [y, 0.0], ("tank", Worn), top::tank);
    on_roof(
        p,
        &body,
        [11.0, 7.0],
        [y, 0.0],
        ("stairhouse", Worn),
        |name| top::stairhouse(name, 3),
    );
}

/// The brick house in the west whose corner fell.
fn corner_house(p: &mut Plan) {
    let foot = ground::HIGH;
    let base = Block {
        at: [-65.0, -32.0],
        size: [12.0, 24.0],
        foot: 0.0,
    };
    let body = Block { foot, ..base };
    let walls = Walls {
        style: Style::Brick,
        floors: 4,
        state: Broken,
        edge: Edge::Metal,
    };
    let y = high(walls.style, walls.floors);
    // The front: the half at the alley stands, and that at the corner fell.
    shop(
        p,
        "radio",
        Broken,
        base.on(South, 0.0, 0.0),
        Shop {
            says: Some("LINDEN RADIO"),
            front: look::GREEN,
            ..NAMELESS
        },
        31,
    );
    wall(p, &walls, body.on(South, 0.0, 0.0), 0);
    edge(p, &walls, body.on(South, 0.0, y), 0);
    torn(
        p,
        &walls,
        body.on(South, 6.0, 0.0),
        Fell {
            keeps: 0.4,
            rises: 2.4,
            left: false,
        },
        0,
    );
    for (n, along) in base.sixes(West).enumerate() {
        if n == 0 {
            torn(
                p,
                &walls,
                body.on(West, along, 0.0),
                Fell {
                    keeps: 0.2,
                    rises: 1.9,
                    left: true,
                },
                1,
            );
            continue;
        }
        rear(
            p,
            Style::Brick,
            Broken,
            base.on(West, along, 0.0),
            u32::try_from(n).unwrap_or(0),
        );
        blind(
            p,
            &walls,
            body.on(West, along, 0.0),
            u32::try_from(n).unwrap_or(0) % 2,
        );
        edge(p, &walls, body.on(West, along, y), 1);
    }
    for side in [East, North] {
        for (n, along) in base.sixes(side).enumerate() {
            let n = u32::try_from(n).unwrap_or(0);
            rear(p, Style::Brick, Broken, base.on(side, along, 0.0), n);
            wall(p, &walls, body.on(side, along, 0.0), n % 3);
            edge(p, &walls, body.on(side, along, y), n % 2);
        }
    }
    let each = high(Style::Brick, 1);
    // The corner is the south-west one, so the front goes to the east and the side to the north.
    let at = body.on(West, 0.0, 0.0);
    p.add("floors_torn_6x4", Broken, at, move |name| {
        ruin::floors(name, 4, each, [4.6, 1.15])
    });
    p.add(
        "floors_torn_6x1",
        Ruined,
        base.on(West, 0.0, 0.0),
        move |name| ruin::floors(name, 1, ground::HIGH, [5.2, 0.6]),
    );
    let rest = Block {
        at: [-65.0, -32.0],
        size: [12.0, 18.0],
        foot,
    };
    roof(p, &rest, y, Broken);
    p.add(
        "heap_city_large",
        Ruined,
        place([-63.6, -8.6], 0.0, 0.3),
        |name| ruin::heap(name, 5.4, 2.6, 51),
    );
    p.add(
        "heap_city_small",
        Ruined,
        place([-67.4, -13.0], 0.0, 1.1),
        |name| ruin::heap(name, 3.2, 1.2, 53),
    );
    p.add(
        "escape_4_brick",
        Broken,
        body.on(East, 1.2, 0.0),
        move |name| hang::escape(name, 4, each),
    );
    p.add(
        "escape_4_brick",
        Broken,
        body.on(East, 13.2, 0.0),
        move |name| hang::escape(name, 4, each),
    );
}

/// The tower: three boxes, one on the other, and the crown.
fn tower(p: &mut Plan) {
    let foot = ground::HIGH;
    let base = Block {
        at: [-15.0, -32.0],
        size: [30.0, 24.0],
        foot: 0.0,
    };
    for side in [South, East, West, North] {
        for (n, along) in base.sixes(side).enumerate() {
            let door = side == South && n == 2;
            grand(
                p,
                if door { "bronze_doors" } else { "bronze" },
                Worn,
                base.on(side, along, 0.0),
                doors_if(door),
                look::BRONZE,
            );
        }
    }
    let all = [Some(true); 4];
    let podium = Block { foot, ..base };
    let walls = Walls {
        style: Style::Shaft,
        floors: 3,
        state: Worn,
        edge: Edge::Stone,
    };
    house(p, &podium, &walls, all, 0);
    let mut y = foot + high(Style::Shaft, 3);
    for (size, floors, state) in [(18.0, 6, Broken), (12.0, 5, Worn)] {
        let block = Block {
            at: [-size / 2.0, -20.0 - size / 2.0],
            size: [size, size],
            foot: y,
        };
        let walls = Walls {
            floors,
            state,
            ..walls
        };
        house(p, &block, &walls, all, 1);
        y += high(Style::Shaft, floors);
    }
    p.add(
        "crown",
        Broken,
        place([0.0, -20.0], y + 0.4, 0.0),
        crown::crown,
    );
}

/// Tamarisk Trust.
fn bank(p: &mut Plan) {
    let foot = ground::HIGH;
    let base = Block {
        at: [31.0, -32.0],
        size: [18.0, 24.0],
        foot: 0.0,
    };
    for side in [South, West, East, North] {
        for (n, along) in base.sixes(side).enumerate() {
            let door = side == South && n == 1;
            grand(
                p,
                if door { "green_doors" } else { "green" },
                Worn,
                base.on(side, along, 0.0),
                doors_if(door),
                look::GREEN,
            );
        }
    }
    let body = Block { foot, ..base };
    let walls = Walls {
        style: Style::Shaft,
        floors: 2,
        state: Worn,
        edge: Edge::Stone,
    };
    house(p, &body, &walls, [Some(true); 4], 0);
}

/// The parking house.
fn cars(p: &mut Plan) {
    let base = Block {
        at: [49.0, -32.0],
        size: [18.0, 24.0],
        foot: 0.0,
    };
    for (n, along) in base.sixes(South).enumerate() {
        let state = [Broken, Worn, Broken][n];
        p.add("deck_6x5", state, base.on(South, along, 0.0), |name| {
            parking::bay(name, 5, 61)
        });
    }
    for (n, along) in base.sixes(East).enumerate() {
        let state = [Worn, Broken, Ruined, Broken][n];
        p.add("deck_6x5", state, base.on(East, along, 0.0), |name| {
            parking::bay(name, 5, 61)
        });
    }
    for side in [North, West] {
        for along in base.sixes(side) {
            p.add("deck_side_6x5", Worn, base.on(side, along, 0.0), |name| {
                parking::side(name, 5, 62)
            });
        }
    }
    p.add("deck_ramp_5", Worn, place([67.0, -8.0], 0.0, 0.0), |name| {
        parking::ramp(name, 5)
    });
}

/// The cinema Vesper. Its doors are in the east, where the square is.
fn cinema(p: &mut Plan) {
    let foot = ground::HIGH;
    let base = Block {
        at: [-49.0, 8.0],
        size: [18.0, 24.0],
        foot: 0.0,
    };
    let body = Block { foot, ..base };
    let walls = Walls {
        style: Style::Brick,
        floors: 2,
        state: Worn,
        edge: Edge::Stepped,
    };
    for (n, along) in base.sixes(East).enumerate() {
        grand(
            p,
            if n == 1 || n == 2 { "red_doors" } else { "red" },
            Worn,
            base.on(East, along, 0.0),
            doors_if(n == 1 || n == 2),
            look::RED,
        );
    }
    for (n, along) in base.sixes(North).enumerate() {
        let one = Shop {
            style: Style::Brick,
            front: [look::TEAL, look::CREAM, look::RED][n],
            says: [Some("ODELL SHOES"), None, None][n],
            awning: [None, Some(look::RED), None][n],
            opens: false,
        };
        shop(
            p,
            ["shoes", "awning", "red"][n],
            [Worn, Broken, Broken][n],
            base.on(North, along, 0.0),
            one,
            33 + u32::try_from(n).unwrap_or(0),
        );
    }
    for side in [South, West] {
        for (n, along) in base.sixes(side).enumerate() {
            rear(
                p,
                Style::Brick,
                Worn,
                base.on(side, along, 0.0),
                u32::try_from(n).unwrap_or(0),
            );
        }
    }
    house(
        p,
        &body,
        &walls,
        [Some(true), Some(false), Some(false), Some(false)],
        1,
    );
    p.add("marquee", Worn, base.on(East, 6.0, 0.0), hang::marquee);
    p.apart(|p| {
        p.add("blade_vesper", Worn, body.on(East, 2.2, 0.6), |name| {
            hang::blade(name, "VESPER", look::TEAL)
        });
    });
}

/// The shops in the west.
fn shops(p: &mut Plan) {
    let foot = ground::HIGH;
    let base = Block {
        at: [-67.0, 8.0],
        size: [18.0, 24.0],
        foot: 0.0,
    };
    let body = Block { foot, ..base };
    let walls = Walls {
        style: Style::Brick,
        floors: 3,
        state: Broken,
        edge: Edge::Metal,
    };
    for (n, along) in base.sixes(North).enumerate() {
        let one = Shop {
            front: [look::CREAM, look::GREEN, look::RED][n],
            awning: [Some(look::GREEN), None, Some(look::AMBER)][n],
            opens: false,
            ..NAMELESS
        };
        shop(
            p,
            ["cream", "green", "amber"][n],
            [Broken, Ruined, Broken][n],
            base.on(North, along, 0.0),
            one,
            43 + u32::try_from(n).unwrap_or(0),
        );
    }
    for side in [South, West] {
        for (n, along) in base.sixes(side).enumerate() {
            rear(
                p,
                Style::Brick,
                Broken,
                base.on(side, along, 0.0),
                u32::try_from(n).unwrap_or(0),
            );
        }
    }
    house(
        p,
        &body,
        &walls,
        [Some(true), Some(true), None, Some(true)],
        2,
    );
    let y = high(walls.style, walls.floors);
    on_roof(p, &body, [5.0, 14.0], [y, 0.4], ("tank", Broken), top::tank);
    on_roof(
        p,
        &body,
        [12.0, 6.0],
        [y, 0.0],
        ("mast_6", Broken),
        |name| top::mast(name, 6.0),
    );
}

/// The grocery in the house whose corner goes round.
fn grocery(p: &mut Plan) {
    let foot = ground::HIGH;
    let base = Block {
        at: [31.0, 8.0],
        size: [18.0, 24.0],
        foot: 0.0,
    };
    let body = Block { foot, ..base };
    let walls = Walls {
        style: Style::Office,
        floors: 3,
        state: Broken,
        edge: Edge::Ledge,
    };
    let radius = 6.0 * MODULE;
    let each = walls.floors;
    p.add(
        "round_shop_6",
        Worn,
        base.on(North, 0.0, 0.0),
        move |name| ground::round(name, radius, look::GREEN, 35),
    );
    p.add(
        "round_office_6x3",
        Broken,
        body.on(North, 0.0, 0.0),
        move |name| {
            super::upper::upper(
                name,
                Style::Office,
                each,
                super::wall::Way::Round(radius),
                None,
                77,
            )
        },
    );
    for (side, first) in [(North, 1), (West, 0)] {
        for n in 0..(if side == North { 2 } else { 3 }) {
            let along = 6.0 * count(n + first);
            let one = Shop {
                style: Style::Office,
                front: look::GREEN,
                says: (n == 0).then_some("BRINDLE GROCERY"),
                awning: if n == 1 { Some(look::GREEN) } else { None },
                opens: n == 0 && side == North,
            };
            let what = if one.opens {
                "grocery_opens"
            } else {
                ["grocery", "grocery_awning", "grocery_plain"][n]
            };
            shop(
                p,
                what,
                if n == 0 { Worn } else { Broken },
                base.on(side, along, 0.0),
                one,
                37,
            );
            if one.opens {
                let to = Frame::at(
                    (ground::WIDE - ground::LEAVES) / 2.0,
                    0.0,
                    ground::BACK - 0.04,
                );
                let leaves = base.on(side, along, 0.0).on(to);
                p.apart(|p| {
                    p.add("leaves_green", Worn, leaves, |name| {
                        ground::leaves(name, look::GREEN)
                    });
                });
                inside::the_grocery(p);
            }
            wall(
                p,
                &walls,
                body.on(side, along, 0.0),
                u32::try_from(n).unwrap_or(0),
            );
            edge(p, &walls, body.on(side, along, high(Style::Office, 3)), 0);
        }
    }
    for (n, along) in base.sixes(South).enumerate() {
        rear(
            p,
            Style::Office,
            Broken,
            base.on(South, along, 0.0),
            u32::try_from(n).unwrap_or(0),
        );
        wall(p, &walls, body.on(South, along, 0.0), 2);
        edge(p, &walls, body.on(South, along, high(Style::Office, 3)), 0);
    }
    roof(
        p,
        &Block {
            at: [31.0, 14.0],
            size: [18.0, 18.0],
            foot,
        },
        high(Style::Office, 3),
        Broken,
    );
    roof(
        p,
        &Block {
            at: [37.0, 8.0],
            size: [12.0, 6.0],
            foot,
        },
        high(Style::Office, 3),
        Broken,
    );
    p.add(
        "roof_round_6",
        Broken,
        body.on(North, 0.0, high(Style::Office, 3)),
        move |name| top::roof_round(name, radius),
    );
}

/// The house in the south-east in which the floors hang.
fn hanging(p: &mut Plan) {
    let foot = ground::HIGH;
    let base = Block {
        at: [49.0, 8.0],
        size: [18.0, 24.0],
        foot: 0.0,
    };
    let body = Block { foot, ..base };
    let walls = Walls {
        style: Style::Brick,
        floors: 5,
        state: Ruined,
        edge: Edge::Metal,
    };
    let each = high(Style::Brick, 1);
    let y = high(walls.style, walls.floors);
    // The north-west corner of it fell, at the avenue.
    torn(
        p,
        &walls,
        body.on(North, 0.0, 0.0),
        Fell {
            keeps: -1.0,
            rises: 2.6,
            left: true,
        },
        2,
    );
    torn(
        p,
        &walls,
        body.on(North, 6.0, 0.0),
        Fell {
            keeps: 11.0,
            rises: 1.6,
            left: true,
        },
        3,
    );
    wall(p, &walls, body.on(North, 12.0, 0.0), 1);
    edge(p, &walls, body.on(North, 12.0, y), 1);
    shop(p, "ruin", Ruined, base.on(North, 6.0, 0.0), NAMELESS, 48);
    shop(
        p,
        "ruin_red",
        Ruined,
        base.on(North, 12.0, 0.0),
        Shop {
            front: look::RED,
            ..NAMELESS
        },
        49,
    );
    for (n, along) in base.sixes(East).enumerate() {
        rear(
            p,
            Style::Brick,
            Ruined,
            base.on(East, along, 0.0),
            u32::try_from(n).unwrap_or(0),
        );
        wall(
            p,
            &walls,
            body.on(East, along, 0.0),
            u32::try_from(n).unwrap_or(0) % 3,
        );
        edge(p, &walls, body.on(East, along, y), 0);
    }
    for (n, along) in base.sixes(South).enumerate() {
        rear(
            p,
            Style::Brick,
            Ruined,
            base.on(South, along, 0.0),
            u32::try_from(n).unwrap_or(0),
        );
        wall(
            p,
            &walls,
            body.on(South, along, 0.0),
            u32::try_from(n).unwrap_or(0),
        );
        edge(p, &walls, body.on(South, along, y), 1);
    }
    for (n, along) in base.sixes(West).enumerate() {
        // The west side stands behind the grocery, and its end at the avenue fell.
        if n == 3 {
            torn(
                p,
                &walls,
                body.on(West, along, 0.0),
                Fell {
                    keeps: 0.0,
                    rises: 2.2,
                    left: false,
                },
                4,
            );
        } else {
            rear(
                p,
                Style::Brick,
                Ruined,
                base.on(West, along, 0.0),
                u32::try_from(n).unwrap_or(0),
            );
            blind(
                p,
                &walls,
                body.on(West, along, 0.0),
                u32::try_from(n).unwrap_or(0) % 2,
            );
        }
    }
    p.add(
        "floors_torn_6x5",
        Ruined,
        body.on(North, 0.0, 0.0),
        move |name| ruin::floors(name, 5, each, [3.6, 1.7]),
    );
    p.add(
        "floors_torn_6x1",
        Ruined,
        base.on(North, 0.0, 0.0),
        move |name| ruin::floors(name, 1, ground::HIGH, [5.2, 0.6]),
    );
    roof(
        p,
        &Block {
            at: [49.0, 14.0],
            size: [18.0, 18.0],
            foot,
        },
        y,
        Ruined,
    );
    p.add(
        "heap_city_large",
        Ruined,
        place([51.0, 8.4], 0.0, 2.1),
        |name| ruin::heap(name, 5.4, 2.6, 51),
    );
    p.add(
        "heap_city_small",
        Ruined,
        place([54.6, 6.4], 0.0, 0.2),
        |name| ruin::heap(name, 3.2, 1.2, 53),
    );
    p.add(
        "heap_city_small",
        Broken,
        place([47.8, 5.6], 0.0, 3.0),
        |name| ruin::heap(name, 3.2, 1.2, 55),
    );
}

/// The houses behind the lane, which one sees over and between the others.
fn back_row(p: &mut Plan) {
    let foot = ground::HIGH;
    for (n, (x, wide, style, floors, state, edge_of)) in [
        (-61.0, 24.0, Style::Flat, 6, Broken, Edge::Coping),
        (-15.0, 30.0, Style::Office, 5, Worn, Edge::Ledge),
        (37.0, 24.0, Style::Flat, 7, Broken, Edge::Coping),
    ]
    .into_iter()
    .enumerate()
    {
        let n = u32::try_from(n).unwrap_or(0);
        let base = Block {
            at: [x, -56.0],
            size: [wide, 18.0],
            foot: 0.0,
        };
        for side in [North, South, East, West] {
            for (m, along) in base.sixes(side).enumerate() {
                rear(
                    p,
                    style,
                    state,
                    base.on(side, along, 0.0),
                    u32::try_from(m).unwrap_or(0),
                );
            }
        }
        let body = Block { foot, ..base };
        let walls = Walls {
            style,
            floors,
            state,
            edge: edge_of,
        };
        // To the north there is only the sand.
        house(
            p,
            &body,
            &walls,
            [Some(false), Some(true), Some(true), Some(true)],
            n,
        );
        let y = high(style, floors);
        on_roof(
            p,
            &body,
            [6.0, 8.0],
            [y, 0.0],
            ("tank", [Worn, Broken, Ruined][n as usize]),
            top::tank,
        );
        on_roof(
            p,
            &body,
            [13.0, 6.0],
            [y, FRAC_PI_2],
            ("stairhouse", Worn),
            |name| top::stairhouse(name, 3),
        );
        on_roof(
            p,
            &body,
            [17.0, 13.0],
            [y, 0.5],
            ("mast_6", Broken),
            |name| top::mast(name, 6.0),
        );
    }
}

/// The square with its fountain.
fn square(p: &mut Plan) {
    let middle = place([0.0, 20.0], 0.0, 0.3);
    p.add("fountain", Worn, middle, crown::fountain);
    p.add(
        "statue",
        Broken,
        place([0.0, 20.0], 0.52, 0.3),
        crown::statue,
    );
    for (n, (x, z, yaw)) in [
        (-7.4, 15.0, 2.2),
        (7.6, 15.4, -2.3),
        (-7.0, 25.6, 0.9),
        (7.2, 25.2, -0.8),
        (0.4, 28.6, 0.05),
    ]
    .into_iter()
    .enumerate()
    {
        p.apart(|p| {
            p.other(
                "things",
                "bench",
                [Worn, Broken][n % 2],
                place([x, z], 0.0, yaw),
            );
        });
    }
    for (n, (x, z)) in [(-11.6, 11.4), (11.4, 11.8), (-11.8, 28.4), (11.6, 28.2)]
        .into_iter()
        .enumerate()
    {
        p.apart(|p| {
            p.other(
                "things",
                ["tree_dead_1", "tree_dead_2"][n % 2],
                [Worn, Broken, Worn, Broken][n],
                place([x, z], 0.0, count(n) * 1.4),
            );
        });
    }
}

/// Signs over the walks, letters on the bank, and the lights that still burn at night.
fn signs(p: &mut Plan) {
    let up = ground::HIGH;
    p.block(streets::WEST_HALF, |p| {
        p.add(
            "board_radio",
            Broken,
            place([-59.4, -8.0], up + 0.5, 0.0).yaw(PI),
            |name| hang::board(name, "RADIO", look::RED, look::CREAM),
        );
        p.add(
            "board_shoes",
            Worn,
            place([-37.0, 8.0], up + 0.4, 0.0),
            |name| hang::board(name, "SHOES", look::CREAM, look::RED),
        );
        p.add(
            "board_hotel",
            Worn,
            place([-31.6, -8.0], up + 1.2, 0.0).yaw(PI),
            |name| hang::board(name, "HOTEL", look::TEAL, look::CREAM),
        );
    });
    p.block(streets::EAST_HALF, |p| {
        p.add(
            "board_grocery",
            Broken,
            place([43.0, 8.0], up + 0.5, 0.0),
            |name| hang::board(name, "GROCERY", look::GREEN, look::CREAM),
        );
        p.add(
            "letters_trust",
            Worn,
            place([40.0, -7.86], up + 0.02, PI),
            |name| hang::standing(name, "TAMARISK TRUST", 0.72, look::BRONZE),
        );
        p.add(
            "blade_parking",
            Broken,
            place([53.2, -8.0], 4.4, PI),
            |name| hang::blade(name, "PARKING", look::RED),
        );
    });
    // Windows with a light, by the wall they are in: the corner of the house, its side, how far along and how many floors up.
    let hotel = Block {
        at: [-49.0, -32.0],
        size: [18.0, 24.0],
        foot: up,
    };
    let flats = Block {
        at: [37.0, -56.0],
        size: [24.0, 18.0],
        foot: up,
    };
    let west = Block {
        at: [-61.0, -56.0],
        size: [24.0, 18.0],
        foot: up,
    };
    let brick = Block {
        at: [-67.0, 8.0],
        size: [18.0, 24.0],
        foot: up,
    };
    for (block, side, along, floor, style) in [
        (hotel, South, 6.0, 4.0, Style::Hotel),
        (hotel, South, 0.0, 1.0, Style::Hotel),
        (hotel, East, 6.0, 5.0, Style::Hotel),
        (hotel, East, 18.0, 2.0, Style::Hotel),
        (flats, South, 6.0, 6.0, Style::Flat),
        (flats, South, 18.0, 4.0, Style::Flat),
        (west, South, 12.0, 5.0, Style::Flat),
        (brick, North, 12.0, 1.0, Style::Brick),
        (brick, South, 0.0, 2.0, Style::Brick),
    ] {
        let at = block.on(side, along, floor * high(style, 1));
        p.add(&format!("light_{}", style.word()), Kept, at, move |name| {
            super::upper::lit(name, style)
        });
    }
}
