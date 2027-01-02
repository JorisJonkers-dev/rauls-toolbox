// SPDX-License-Identifier: GPL-3.0-only

//! What a menu that changes makes anew: only the boxes of the change itself, and the same as one that was built from
//! nothing.

use nvengine_ui::parts::{bar, button, column, field, list, slider, switch, text};
use {bevy::ecs::hierarchy::Children, bevy::ecs::query::Changed, bevy::ecs::world::World};

use super::*;
use crate::art::Shows;
use crate::display::Turning;
use crate::letters::Written;
use crate::spinner::Spins;
use {
    bevy::text::{FontSize, FontWeight, LineHeight, TextColor, TextFont},
    bevy::ui::{BackgroundColor, BackgroundGradient, BorderColor, BoxShadow, ScrollPosition},
};

/// How a box is dressed in the world: everything that [`dress`] writes into it, as far as two apps can be compared. The
/// handle of the file with the font is left out, because two apps have a different one for the same font.
#[derive(Debug, PartialEq)]
struct Dressed {
    node: Option<Node>,
    ground: Option<BackgroundColor>,
    border: Option<BorderColor>,
    down: Option<f32>,
    words: Option<Text>,
    colour: Option<TextColor>,
    font: Option<(f32, FontWeight)>,
    line: Option<LineHeight>,
    written: Option<Written>,
    shows: Option<Shows>,
    fade: Option<BackgroundGradient>,
    soft: Option<BoxShadow>,
    turns: Option<Turning>,
    spins: Option<Spins>,
    spot: Option<Spot>,
}

/// How the box of this piece is dressed in the world. The pieces themselves say what is wanted, whether or not it came
/// to the world, so this asks the world.
fn how_it_is_dressed(world: &World, entity: Entity) -> Dressed {
    let font = world.get::<TextFont>(entity);
    let size = |font: Option<&TextFont>| {
        font.map(|font| match font.font_size {
            FontSize::Px(size) => size,
            _ => 0.0,
        })
    };
    Dressed {
        node: world.get::<Node>(entity).cloned(),
        ground: world.get::<BackgroundColor>(entity).copied(),
        border: world.get::<BorderColor>(entity).copied(),
        down: world.get::<ScrollPosition>(entity).map(|down| down.y),
        words: world.get::<Text>(entity).cloned(),
        colour: world.get::<TextColor>(entity).copied(),
        font: size(font).zip(font.map(|font| font.weight)),
        line: world.get::<LineHeight>(entity).copied(),
        written: world.get::<Written>(entity).cloned(),
        shows: world.get::<Shows>(entity).cloned(),
        fade: world.get::<BackgroundGradient>(entity).cloned(),
        soft: world.get::<BoxShadow>(entity).cloned(),
        turns: world.get::<Turning>(entity).copied(),
        spins: world.get::<Spins>(entity).copied(),
        spot: world.get::<Where>(entity).map(|Where(spot)| spot.clone()),
    }
}

/// Every piece of the menu is dressed in the world as one of a menu that was built from nothing, and says which piece
/// is not. The pieces themselves are not compared: both say what is wanted, whether or not it came to the world.
pub(super) fn is_dressed_as_built_from_nothing(laid: &Laid, fresh: &Laid, what: &str) {
    let of = |laid: &Laid| {
        laid.app
            .world()
            .resource::<Drawing>()
            .there
            .iter()
            .map(|(entity, _)| *entity)
            .collect::<Vec<_>>()
    };
    let (one, other) = (of(laid), of(fresh));
    assert_eq!(one.len(), other.len(), "{what}: how many pieces");
    for (at, (one, other)) in one.iter().zip(&other).enumerate() {
        let (one, other) = (
            how_it_is_dressed(laid.app.world(), *one),
            how_it_is_dressed(fresh.app.world(), *other),
        );
        assert_eq!(one, other, "{what}: piece {at}");
    }
}

/// Shows this menu and waits until everything is where it has to be.
fn open(laid: &mut Laid, menu: &UiModel) {
    let open = UiRequest::Open(PLAYER, menu.clone());
    laid.menus().handle(&Owner::Engine, open).unwrap();
    laid.settle();
}

/// The same menu in an app of its own, built from nothing in the plain look, as [`Laid::new`] shows it.
fn from_nothing(menu: &UiModel) -> Laid {
    let mut laid = Laid::empty([1600, 900]);
    laid.set(LOOK.name(), SettingValue::Text("plain".to_owned()));
    open(&mut laid, menu);
    laid
}

/// Every box is in the one that its piece says, and in no other; and the children of every box stand in the order that
/// the pieces say, and in no other.
fn is_held_as_the_pieces_say(laid: &Laid) {
    let world = laid.app.world();
    let there = world.resource::<Drawing>().there.clone();
    for (at, (entity, piece)) in there.iter().enumerate() {
        let holds = piece.within.map(|within| there[within].0);
        let parent = world
            .get_entity(*entity)
            .expect("the box is there")
            .get::<ChildOf>()
            .map(ChildOf::parent);
        assert_eq!(parent, holds, "piece {at}");
    }
    for (at, (entity, _)) in there.iter().enumerate() {
        let said = there
            .iter()
            .filter(|(_, piece)| piece.within == Some(at))
            .map(|(held, _)| *held)
            .collect::<Vec<_>>();
        let stands = world
            .get_entity(*entity)
            .expect("the box is there")
            .get::<Children>()
            .map_or_else(Vec::new, |children| children.iter().copied().collect());
        assert_eq!(stands, said, "the children of piece {at}");
    }
}

/// The boxes as they are, with the entities that carry them.
fn pieces(laid: &Laid) -> Vec<(Entity, Piece)> {
    laid.app.world().resource::<Drawing>().there.clone()
}

/// Runs one frame and says which boxes were dressed in it: the ones whose [`Node`] was written.
fn one_frame_dressed(laid: &mut Laid) -> BTreeSet<Entity> {
    let was = laid.app.world().last_change_tick();
    laid.app.update();
    let world = laid.app.world_mut();
    world.last_change_tick_scope(was, |world| {
        let mut dressed = world.query_filtered::<Entity, Changed<Node>>();
        dressed.iter(world).collect()
    })
}

#[test]
fn a_line_added_in_the_middle_of_a_long_list_makes_only_its_own_pieces() {
    // A list of 200 lines, with one more in the middle of it when it changed.
    let menu = |changed: bool| {
        let mut lines = (0..200)
            .map(|at| press(&at.to_string()))
            .collect::<Vec<_>>();
        if changed {
            lines.insert(100, press("added"));
        }
        UiModel::new("menu", column("all", [list("list", lines)]))
    };
    let mut laid = Laid::new(
        [1600, 900],
        column(
            "all",
            [list("list", (0..200).map(|at| press(&at.to_string())))],
        ),
    );
    let of_laid = |laid: &Laid| {
        laid.app
            .world()
            .resource::<Drawing>()
            .there
            .iter()
            .map(|(entity, _)| *entity)
            .collect::<BTreeSet<_>>()
    };
    let before = of_laid(&laid);
    open(&mut laid, &menu(true));
    let after = of_laid(&laid);
    // How many boxes one line has, said by the same menus built from nothing.
    let one =
        there_of(&from_nothing(&menu(true))).len() - there_of(&from_nothing(&menu(false))).len();
    let (came, went) = (
        after.difference(&before).count(),
        before.difference(&after).count(),
    );
    // The line is added in the middle: its own boxes come, and nothing goes.
    assert_eq!((came, went), (one, 0));
    is_dressed_as_built_from_nothing(&laid, &from_nothing(&menu(true)), "the menu that changed");
    is_held_as_the_pieces_say(&laid);
}

#[test]
fn a_line_added_in_the_middle_of_a_scrolled_list_dresses_only_itself() {
    // A list of 200 lines, with one more in the middle of it when it changed.
    let menu = |changed: bool| {
        let mut lines = (0..200)
            .map(|at| press(&at.to_string()))
            .collect::<Vec<_>>();
        if changed {
            lines.insert(100, press("added"));
        }
        UiModel::new("menu", column("all", [list("list", lines)]))
    };
    let mut laid = Laid::new(
        [1600, 900],
        column(
            "all",
            [list("list", (0..200).map(|at| press(&at.to_string())))],
        ),
    );
    // The focus is on a line in the middle of the list, and it is scrolled to that line.
    let focus = laid.go(&[Direction::Down; 50]);
    assert_eq!(focus, "50");
    // A frame in which nothing changes dresses nothing.
    let quiet = one_frame_dressed(&mut laid);
    assert!(quiet.is_empty(), "a frame without a change dresses nothing");
    // The line is added in the middle of the list.
    let before = pieces(&laid);
    let scrolls = |there: &[(Entity, Piece)]| {
        there
            .iter()
            .filter(|(_, piece)| piece.down != 0.0)
            .map(|(entity, piece)| (*entity, piece.down))
            .collect::<Vec<_>>()
    };
    let open = UiRequest::Open(PLAYER, menu(true));
    laid.menus().handle(&Owner::Engine, open).unwrap();
    let dressed = one_frame_dressed(&mut laid);
    let after = pieces(&laid);
    let stayed = before
        .iter()
        .map(|(entity, _)| *entity)
        .collect::<BTreeSet<_>>();
    // Every box that was made is dressed, and a box that stayed is dressed only when it is other than before,
    // wherever its holder moved to.
    for (entity, _) in &after {
        if !stayed.contains(entity) {
            assert!(
                dressed.contains(entity),
                "the box {entity:?} was made and dressed"
            );
        }
    }
    for entity in &dressed {
        if !stayed.contains(entity) {
            continue;
        }
        let (_, old) = before
            .iter()
            .find(|(was, _)| was == entity)
            .expect("the box was there");
        let (_, new) = after
            .iter()
            .find(|(held, _)| held == entity)
            .expect("the box is there");
        let moved = Piece {
            within: old.within,
            ..new.clone()
        };
        assert!(
            *old != moved,
            "the box {entity:?} was dressed without a change"
        );
    }
    let line = |id: &str| {
        after
            .iter()
            .find(|(_, piece)| piece.spot == Some(Spot::Part(id.into())))
            .map_or(Entity::PLACEHOLDER, |(entity, _)| *entity)
    };
    for at in 0..200 {
        let id = at.to_string();
        assert!(stayed.contains(&line(&id)), "the line {at} stayed");
        assert!(
            !dressed.contains(&line(&id)),
            "the line {at} was dressed again"
        );
    }
    assert!(
        dressed.contains(&line("added")),
        "the added line was dressed"
    );
    // The focus and the place that the list is scrolled to stayed where they were.
    assert_eq!(
        laid.menus().focus().map(ToString::to_string).as_deref(),
        Some("50")
    );
    assert_eq!(scrolls(&after), scrolls(&before));
    is_held_as_the_pieces_say(&laid);
}
struct Chance(u64);

impl Chance {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, most: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(most).unwrap_or(1)).unwrap_or(0)
    }
}

/// One thing of the made-up menu. Its kind says what it is, and every kind has its own boxes.
#[derive(Clone)]
struct Thing {
    id: String,
    kind: usize,
}

impl Thing {
    fn new(at: usize, kind: usize) -> Self {
        Self {
            id: format!("thing {at}"),
            kind,
        }
    }

    fn branch(&self) -> Branch {
        let id = self.id.as_str();
        let number = i64::try_from(self.kind % 9).unwrap_or(0);
        match self.kind % 6 {
            0 => button(id, &format!("Button {id}"), act(id)),
            1 => switch(id, &format!("Switch {id}"), self.kind.is_multiple_of(2)),
            2 => slider(id, &format!("Slider {id}"), number, [0, 9, 1]),
            3 => text(id, Look::Plain, &format!("Text {id}")),
            4 => field(id, &format!("Field {id}"), &format!("Value {id}")),
            _ => bar(id, &format!("Bar {id}"), number, 9),
        }
    }
}

/// The menu of these things: a line that never changes, so that the focus stays where it was, and the things in a list
/// below it.
fn menu(things: &[Thing]) -> UiModel {
    let lines = std::iter::once(press("first")).chain(things.iter().map(Thing::branch));
    UiModel::new("menu", column("all", [list("list", lines)]))
}

#[test]
fn a_menu_that_changed_is_the_same_as_one_that_was_built_from_nothing() {
    let mut chance = Chance(0x2545_F491_4F6C_DD1D);
    let mut things = (0..12)
        .map(|at| Thing::new(at, chance.below(1000)))
        .collect::<Vec<_>>();
    let mut made = 12;
    let first = column(
        "all",
        [list(
            "list",
            std::iter::once(press("first")).chain(things.iter().map(Thing::branch)),
        )],
    );
    let mut laid = Laid::new([1600, 900], first);
    for round in 0..30 {
        match chance.below(6) {
            // A line is added.
            0 => {
                let at = chance.below(things.len() + 1);
                things.insert(at, Thing::new(made, chance.below(1000)));
                made += 1;
            }
            // A line goes.
            1 if things.len() > 2 => {
                things.remove(chance.below(things.len()));
            }
            // A line is moved.
            2 => {
                let thing = things.remove(chance.below(things.len()));
                things.insert(chance.below(things.len() + 1), thing);
            }
            // A line is changed into another kind.
            3 => {
                let at = chance.below(things.len());
                things[at].kind = chance.below(1000);
            }
            // Several at once.
            _ => {
                things.remove(chance.below(things.len()));
                let at = chance.below(things.len() + 1);
                things.insert(at, Thing::new(made, chance.below(1000)));
                made += 1;
                let at = chance.below(things.len());
                things[at].kind = chance.below(1000);
                let thing = things.remove(chance.below(things.len()));
                things.insert(chance.below(things.len() + 1), thing);
            }
        }
        open(&mut laid, &menu(&things));
        is_dressed_as_built_from_nothing(
            &laid,
            &from_nothing(&menu(&things)),
            &format!("round {round}"),
        );
        is_held_as_the_pieces_say(&laid);
    }
}

#[test]
fn nothing_is_left_behind_after_200_openings() {
    let menu = |at: usize| {
        let lines = (0..10).map(|line| press(&format!("{at} {line}")));
        UiModel::new("menu", column("all", [list("list", lines)]))
    };
    let first = column(
        "all",
        [list(
            "list",
            (0..10).map(|line| press(&format!("0 {line}"))),
        )],
    );
    let mut laid = Laid::new([1600, 900], first);
    for at in 1..=200 {
        open(&mut laid, &menu(at % 7));
        if at % 25 == 0 {
            let close = UiRequest::Close("menu".into());
            laid.menus().handle(&Owner::Engine, close).unwrap();
            open(&mut laid, &menu(at % 7));
        }
    }
    let last = menu(200 % 7);
    is_dressed_as_built_from_nothing(&laid, &from_nothing(&last), "after 200 openings");
    is_held_as_the_pieces_say(&laid);
    // No box is anywhere else in the world.
    let (all, seen) = laid.boxes();
    assert_eq!(seen, all.len());
    assert_eq!(all.len(), there_of(&laid).len());
}
