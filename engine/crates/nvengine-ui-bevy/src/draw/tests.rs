// SPDX-License-Identifier: GPL-3.0-only

//! Where Bevy puts the parts. Bevy measures the letters and lays out the boxes without a graphics card,
//! so this runs everywhere.

use std::collections::BTreeSet;
use std::time::Duration;

use bevy::app::TaskPoolPlugin;
use bevy::asset::AssetPlugin;
use bevy::camera::visibility::InheritedVisibility;
use bevy::camera::{Camera2d, CameraPlugin, ComputedCameraValues, RenderTargetInfo};
use bevy::ecs::query::With;
use bevy::image::ImagePlugin;
use bevy::math::UVec2;
use bevy::mesh::MeshPlugin;
use bevy::sprite::SpritePlugin;
use bevy::text::{FontAtlasSet, TextLayoutInfo, TextPlugin};
use bevy::time::TimeUpdateStrategy;
use bevy::transform::TransformPlugin;
use bevy::ui::{IsDefaultUiCamera, Node, OverflowAxis, UiPlugin};
use bevy::window::{ExitCondition, WindowPlugin};
use nvdata_testkit::TempDir;
use nvengine_assets::AssetPlugins;
use nvengine_input::InputPlugins;
use nvengine_loop::LoopPlugins;
use nvengine_settings::{SettingValue, Settings, SettingsPlugins};
use nvengine_ui::parts::{
    bar, button, choice, column, field, list, page, row, slider, switch, tabs, text,
};
use nvengine_ui::{Branch, Device, Direction, Look, Owner, PlayerId, UiAction, UiModel, UiRequest};

use super::*;
use crate::DrawMenusPlugin;
use crate::beforehand::tests::use_made_up_files;
use crate::engine_menus::{Playing, open_pause};
use crate::loading::{Coming, LoadingScreen};
use crate::menus::MenusPlugin;
use crate::settings::{LOOK, SIZE};

const PLAYER: PlayerId = PlayerId(0);

struct Laid {
    app: App,
}

impl Laid {
    /// This menu in the plain look on a screen of this size.
    fn new(size: [u32; 2], menu: Branch) -> Self {
        let mut laid = Self::empty(size);
        laid.set(LOOK.name(), SettingValue::Text("plain".to_owned()));
        let open = UiRequest::Open(PLAYER, UiModel::new("menu", menu));
        laid.menus().handle(&Owner::Engine, open).unwrap();
        laid.menus().use_device(Device::Pad);
        laid.settle();
        laid
    }

    /// A screen of this size without a menu.
    fn empty(size: [u32; 2]) -> Self {
        Self::with_files(size, None)
    }

    /// The same, with the menu files of the made-up game in this folder.
    fn with_files([width, height]: [u32; 2], folder: Option<&TempDir>) -> Self {
        let mut app = App::new();
        if folder.is_some() {
            app.add_plugins(AssetPlugins);
        } else {
            // What asks how large a thing is wants to know of models too.
            app.add_plugins((AssetPlugin::default(), ImagePlugin::default(), MeshPlugin));
        }
        app.add_plugins((SettingsPlugins, LoopPlugins, InputPlugins))
            .add_plugins((
                TaskPoolPlugin::default(),
                TransformPlugin,
                WindowPlugin {
                    primary_window: None,
                    exit_condition: ExitCondition::DontExit,
                    ..WindowPlugin::default()
                },
                CameraPlugin,
                SpritePlugin,
                TextPlugin,
                UiPlugin,
            ))
            .add_plugins((MenusPlugin { player: PLAYER }, DrawMenusPlugin))
            .insert_resource(frames_of(Duration::from_millis(16)));
        if let Some(folder) = folder {
            use_made_up_files(&mut app, folder);
        }
        app.finish();
        app.cleanup();
        // The renderer tells a camera how large its picture is, and there is none here.
        let target_info = Some(RenderTargetInfo {
            physical_size: UVec2::new(width, height),
            scale_factor: 1.0,
        });
        let computed = ComputedCameraValues {
            target_info,
            ..ComputedCameraValues::default()
        };
        let camera = Camera {
            computed,
            ..Camera::default()
        };
        app.world_mut().spawn((Camera2d, camera, IsDefaultUiCamera));
        Self { app }
    }

    fn set(&mut self, name: &str, value: SettingValue) {
        let mut settings = self.app.world_mut().resource_mut::<Settings>();
        settings.set(name, value).unwrap();
    }

    fn menus(&mut self) -> &mut nvengine_ui::UiHost {
        &mut self.app.world_mut().resource_mut::<Menus>().into_inner().0
    }

    /// Goes to the name of the page of the settings that is shown.
    fn goes_to_the_names(&mut self) {
        let menus = self.menus();
        menus.turn(true);
        menus.turn(false);
        menus.back();
        self.settle();
    }

    /// The frames until everything is where it has to be: the size of the screen is known after the first
    /// one, the places after the next, and the lists have scrolled in the one after that.
    fn settle(&mut self) {
        for _ in 0..5 {
            self.app.update();
        }
    }

    fn go(&mut self, way: &[Direction]) -> String {
        for direction in way {
            self.menus().navigate(*direction);
            self.app.update();
        }
        self.settle();
        self.menus().focus().map_or_default(ToString::to_string)
    }

    /// Where a part is, in the unit of the theme.
    fn place(&mut self, id: &str) -> Rect {
        self.spot(&Spot::Part(id.into()))
    }

    /// Where the arrow is that leads to the word before the one that is chosen.
    fn before(&mut self, id: &str) -> Rect {
        self.spot(&Spot::Before(id.into()))
    }

    fn spot(&mut self, wanted: &Spot) -> Rect {
        let world = self.app.world_mut();
        let mut all = world.query::<(&Where, &ComputedNode, &UiGlobalTransform)>();
        let mut all = all.iter(world).filter(|(Where(spot), ..)| spot == wanted);
        let (_, node, transform) = all.next().expect("the part is there");
        place(node, transform)
    }

    /// Every text that is seen, and whether all of it is.
    fn texts(&mut self) -> Vec<Written> {
        let world = self.app.world_mut();
        let mut texts = world.query::<(
            &Text,
            &TextLayoutInfo,
            &ComputedNode,
            &UiGlobalTransform,
            &InheritedVisibility,
            &ChildOf,
        )>();
        let mut around =
            world.query::<(&Node, &ComputedNode, &UiGlobalTransform, Option<&ChildOf>)>();
        let texts = texts.iter(world).filter(|(.., seen, _)| seen.get());
        let texts = texts.map(|(text, letters, node, transform, _, within)| {
            let mut is_whole = letters.size.x <= node.size().x + 1.0;
            is_whole &= letters.size.y <= node.size().y + 1.0;
            let of_text = place(node, transform);
            let mut seen = of_text;
            let mut next = Some(within.parent());
            while let Some((node, computed, transform, within)) =
                next.and_then(|outer| around.get(world, outer).ok())
            {
                let mut outer = place(computed, transform);
                let scrolls = node.overflow.y == OverflowAxis::Scroll;
                if scrolls {
                    let top = seen.top.max(outer.top);
                    seen.height = (seen.bottom().min(outer.bottom()) - top).max(0.0);
                    seen.top = top;
                    // It can be above or below what is seen of a list.
                    outer = Rect {
                        top: of_text.top,
                        height: of_text.height,
                        ..outer
                    };
                }
                is_whole &= is_in(&outer, &of_text);
                next = within.filter(|_| !scrolls).map(ChildOf::parent);
            }
            Written {
                text: text.0.clone(),
                place: of_text,
                seen,
                is_whole,
            }
        });
        texts.collect()
    }

    /// All boxes that there are, and how many of them are seen.
    fn boxes(&mut self) -> (BTreeSet<Entity>, usize) {
        let world = self.app.world_mut();
        let mut all = world.query_filtered::<(Entity, &InheritedVisibility), With<Node>>();
        let seen = all.iter(world).filter(|(_, seen)| seen.get()).count();
        (all.iter(world).map(|(entity, _)| entity).collect(), seen)
    }

    /// How large the screen is, in the unit of the theme.
    fn screen(&self, [width, height]: [f32; 2]) -> Rect {
        let scale = self.app.world().resource::<UiScale>().0;
        Rect {
            width: width / scale,
            height: height / scale,
            ..Rect::default()
        }
    }
}

/// A text on the screen.
#[derive(Debug)]
struct Written {
    text: String,
    place: Rect,
    /// The same without what its list hides.
    seen: Rect,
    is_whole: bool,
}

/// From now on each frame takes this long, whatever the clock says.
fn frames_of(time: Duration) -> TimeUpdateStrategy {
    TimeUpdateStrategy::ManualDuration(time)
}

fn act(name: &str) -> UiAction {
    UiAction::new(name)
}

fn press(id: &str) -> Branch {
    button(id, id, act(id))
}

fn is_in(outer: &Rect, inner: &Rect) -> bool {
    // Bevy puts everything on a whole pixel, and the largest one here is 1.25 of the theme.
    let room = 1.3;
    inner.left >= outer.left - room
        && inner.top >= outer.top - room
        && inner.right() <= outer.right() + room
        && inner.bottom() <= outer.bottom() + room
}

/// One of every kind of part.
fn every_kind() -> Branch {
    let options = ["Thin", "Thick"].map(str::to_owned);
    let of_page = [
        text("text", Look::Plain, "Words"),
        press("button"),
        switch("switch", "Switch", true),
        slider("slider", "Slider", 3, [0, 9, 1]),
        choice("choice", "Choice", &options, "Thin"),
        field("field", "Field", "Ada"),
        bar("bar", "Bar", 3, 9),
        Branch::new("unknown", "dial", "A dial").does(act("turn")),
    ];
    let pages = [
        page("one", "One", [list("list", of_page)]),
        page("two", "Two", [press("other")]),
    ];
    let last = row("row", [press("left"), press("right")]).with("even", true);
    column(
        "all",
        [text("title", Look::Title, "All"), tabs("tabs", pages), last],
    )
    .with("wide", true)
}

#[test]
fn every_kind_of_part_has_its_place_and_a_controller_reaches_it() {
    let size = [1600, 900];
    let mut laid = Laid::new(size, every_kind());
    let screen = laid.screen([1600.0, 900.0]);
    assert!((screen.height - Theme::SCREEN).abs() < 0.1, "{screen:?}");
    let menu = laid.place("all");
    assert!((menu.width - Theme::CALM.wide).abs() < 100.0, "{menu:?}");
    let ids = [
        "title", "one", "two", "text", "button", "switch", "slider", "choice", "field", "bar",
        "unknown", "left", "right",
    ];
    for id in ids {
        let place = laid.place(id);
        assert!(place.width > 20.0 && place.height > 15.0, "{id}: {place:?}");
        assert!(is_in(&screen, &place), "{id}: {place:?}");
        assert!(is_in(&menu, &place), "{id}: {place:?}");
    }
    // Two in an even row are equally wide.
    let [left, right] = ["left", "right"].map(|id| laid.place(id));
    assert!((left.width - right.width).abs() < 1.0, "{left:?} {right:?}");
    // Down through all of them. What is only to look at is left out.
    let mut way = vec![laid.go(&[])];
    for _ in 0..6 {
        way.push(laid.go(&[Direction::Down]));
    }
    let all = [
        "button", "switch", "slider", "choice", "field", "unknown", "left",
    ];
    assert_eq!(way, all);
    assert_eq!(laid.go(&[Direction::Right]), "right");
}

#[test]
fn what_is_below_the_pages_stays_in_its_place() {
    let long = (0..30).map(|at| press(&at.to_string()));
    let pages = [
        page("short", "Short", [press("a")]),
        page("long", "Long", [list("list", long)]),
    ];
    let menu = column("all", [tabs("tabs", pages), row("last", [press("back")])]);
    let mut laid = Laid::new([1600, 900], menu);
    let back = laid.place("back");
    let above = laid.place("a").bottom();
    assert!(back.top > above + 200.0, "{back:?} below {above}");
    laid.menus().turn(true);
    laid.settle();
    assert_eq!(laid.place("back"), back);
    let list = laid.place("list").bottom();
    assert!(
        back.top > list + 2.0 * Theme::CALM.gap,
        "{back:?} below {list}"
    );
}

#[test]
fn a_button_in_a_row_is_as_wide_as_its_text_and_a_long_word_ends_with_the_menu() {
    let short = button("short", "Ring the bell", act("ring"));
    let long = button("long", &"o".repeat(400), act("long"));
    let mut laid = Laid::new([1600, 900], column("all", [row("row", [short]), long]));
    let short = laid.place("short");
    let one_line = laid.place("row").height;
    assert!((one_line - Theme::CALM.row).abs() < 1.0, "{short:?}");
    assert!(short.width < 250.0, "{short:?}");
    let all = laid.place("all");
    assert!(is_in(&all, &laid.place("long")), "{all:?}");
}

#[test]
fn a_menu_stays_on_the_screen_however_large_it_is_and_scrolls_to_the_focus() {
    let size = [1280, 720];
    let many = (0..40).map(|at| press(&at.to_string()));
    let mut laid = Laid::new(
        size,
        column(
            "all",
            [
                text("title", Look::Title, "Many"),
                list("list", many),
                press("last"),
            ],
        ),
    );
    for percent in [100, 200] {
        laid.set(SIZE.name(), SettingValue::Integer(percent));
        laid.settle();
        let screen = laid.screen([1280.0, 720.0]);
        for id in ["title", "list", "last"] {
            let place = laid.place(id);
            assert!(is_in(&screen, &place), "{id}: {place:?} in {screen:?}");
        }
        for (steps, direction) in [(39, Direction::Down), (39, Direction::Up)] {
            for _ in 0..steps {
                let focus = laid.go(&[direction]);
                let [list, place] = ["list", focus.as_str()].map(|id| laid.place(id));
                assert!(is_in(&list, &place), "{focus}: {place:?} in {list:?}");
            }
        }
        assert_eq!(laid.go(&[]), "0");
    }
}

#[test]
fn a_long_list_shows_the_focus_also_when_its_mark_makes_it_longer() {
    // The mark at the side takes some room, so some of these need a line more once it is there.
    let parts = (0..16).map(|at| field(&at.to_string(), "Field", &"a ".repeat(18 + at)));
    let many = UiModel::new("many", column("all", [list("list", parts)]));
    for steps in [9, 12, 15] {
        let mut laid = Laid::new([1600, 900], press("first"));
        let open = UiRequest::Open(PLAYER, many.clone());
        laid.menus().handle(&Owner::Engine, open).unwrap();
        // The player is faster than the picture.
        for _ in 0..steps {
            laid.menus().navigate(Direction::Down);
        }
        let focus = laid.go(&[]);
        assert_eq!(focus, steps.to_string());
        let [list, place] = ["list", &focus].map(|id| laid.place(id));
        assert!(is_in(&list, &place), "{focus}: {place:?} in {list:?}");
    }
}

#[test]
fn a_menu_without_a_list_scrolls_and_the_mouse_uses_what_is_seen() {
    let many = (0..40).map(|at| press(&at.to_string()));
    let mut laid = Laid::new([1600, 900], column("all", many));
    let all = laid.place("all");
    let last = laid.place("39");
    assert!(last.top > all.bottom(), "{last:?}");
    let middle = |place: Rect| {
        [
            place.left + place.width / 2.0,
            place.top + place.height / 2.0,
        ]
    };
    // Nothing is where the last one would be without the end of the menu.
    laid.menus().press(middle(last));
    assert_eq!(laid.menus().answers(), []);
    laid.menus().wheel(middle(all), 100_000.0);
    laid.settle();
    let last = laid.place("39");
    assert!(is_in(&all, &last), "{last:?} in {all:?}");
    laid.menus().press(middle(last));
    assert_eq!(laid.menus().answers().len(), 1);
}

#[test]
fn a_menu_that_looks_like_the_one_before_hears_where_its_parts_are() {
    let mut laid = Laid::new([1600, 900], column("all", [press("a")]));
    let same = UiModel::new("menu", column("all", [press("a")]));
    for request in [
        UiRequest::Close("menu".into()),
        UiRequest::Open(PLAYER, same),
    ] {
        laid.menus().handle(&Owner::Engine, request).unwrap();
    }
    laid.settle();
    let place = laid.place("a");
    let middle = [
        place.left + place.width / 2.0,
        place.top + place.height / 2.0,
    ];
    laid.menus().press(middle);
    assert_eq!(laid.menus().answers().len(), 1);
}

#[test]
fn a_menu_that_opens_again_has_its_boxes_already() {
    let menu = |second: &str| {
        let entries = [("first", "First"), ("second", second)];
        let entries = entries.map(|(id, text)| button(id, text, UiAction::new("use")));
        UiModel::new("menu", column("all", entries))
    };
    let mut laid = Laid::empty([1280, 720]);
    let asks = |laid: &mut Laid, request: UiRequest| {
        laid.menus().handle(&Owner::Engine, request).unwrap();
        laid.settle();
    };
    asks(&mut laid, UiRequest::Open(PLAYER, menu("Second")));
    let (before, seen) = laid.boxes();
    assert_eq!(seen, before.len());
    asks(&mut laid, UiRequest::Close("menu".into()));
    assert_eq!(laid.boxes(), (before.clone(), 0));
    // Nothing of it can be pressed while it is closed.
    laid.menus().press([640.0, 360.0]);
    assert_eq!(laid.menus().answers(), []);
    asks(&mut laid, UiRequest::Open(PLAYER, menu("Another")));
    assert_eq!(laid.boxes(), (before.clone(), before.len()));
    let world = laid.app.world_mut();
    let mut words = world.query::<&Text>();
    let words = words.iter(world).map(|text| text.as_str());
    assert_eq!(
        words
            .filter(|text| !text.is_empty())
            .collect::<BTreeSet<_>>(),
        BTreeSet::from(["First", "Another"])
    );
    // One with other boxes takes its place, and nothing of the first one is left: the veil and the ground of the menu stay,
    // and every other box of it is gone.
    asks(&mut laid, UiRequest::Close("menu".into()));
    let other = UiModel::new("other", column("all", [text("one", Look::Plain, "One")]));
    asks(&mut laid, UiRequest::Open(PLAYER, other.clone()));
    let (after, seen) = laid.boxes();
    assert_eq!(seen, after.len());
    changes::is_dressed_as_built_from_nothing(&laid, &built_from_nothing(&other), "the other menu");
    assert!(
        before
            .difference(&after)
            .all(|entity| laid.app.world_mut().get_entity(*entity).is_err())
    );
}

#[test]
fn the_boxes_of_a_closed_menu_go_after_a_while_and_not_all_in_one_frame() {
    let menu = || {
        UiModel::new(
            "menu",
            column("all", (0..GO).map(|at| press(&at.to_string()))),
        )
    };
    let mut laid = Laid::empty([1280, 720]);
    let ask = |laid: &mut Laid, request: UiRequest| {
        laid.menus().handle(&Owner::Engine, request).unwrap();
        laid.app.update();
    };
    // A frame of a second for every second that they stay.
    laid.app.insert_resource(frames_of(Duration::from_secs(1)));
    let close = || UiRequest::Close("menu".into());
    ask(&mut laid, UiRequest::Open(PLAYER, menu()));
    laid.settle();
    let all = laid.boxes().0;
    assert!(all.len() > 2 * GO);
    ask(&mut laid, close());
    for _ in 2..STAY.as_secs() {
        laid.app.update();
    }
    assert_eq!(laid.boxes(), (all.clone(), 0));
    laid.app.update();
    assert_eq!(laid.boxes().0.len(), all.len() - GO);
    // It is whole again when it opens in the middle of that.
    ask(&mut laid, UiRequest::Open(PLAYER, menu()));
    laid.settle();
    assert_eq!(laid.boxes().1, all.len());
    ask(&mut laid, close());
    for _ in 0..STAY.as_secs() {
        laid.app.update();
    }
    for _ in 0..all.len() / GO {
        laid.app.update();
    }
    assert_eq!(laid.boxes(), (BTreeSet::new(), 0));
    ask(&mut laid, UiRequest::Open(PLAYER, menu()));
    laid.settle();
    assert_eq!(laid.boxes().1, all.len());
}

#[test]
fn only_what_is_other_than_before_is_touched() {
    let mut laid = Laid::new([1600, 900], every_kind());
    let entities = |laid: &Laid| {
        let drawing = laid.app.world().resource::<Drawing>();
        drawing
            .there
            .iter()
            .map(|(entity, _)| *entity)
            .collect::<Vec<_>>()
    };
    let before = entities(&laid);
    laid.go(&[Direction::Down, Direction::Down, Direction::Right]);
    assert_eq!(entities(&laid), before);
    // Another page has other parts.
    laid.menus().turn(true);
    laid.settle();
    assert_ne!(entities(&laid), before);
    laid.menus().back();
    laid.settle();
    assert_eq!(laid.boxes().1, 0);
}

/// The pieces that are there.
fn there_of(laid: &Laid) -> Vec<Piece> {
    let drawing = laid.app.world().resource::<Drawing>();
    drawing
        .there
        .iter()
        .map(|(_, piece)| piece.clone())
        .collect()
}

/// The pieces of this menu in an app of its own, built from nothing.
fn built_from_nothing(menu: &UiModel) -> Laid {
    let mut laid = Laid::empty([1280, 720]);
    let open = UiRequest::Open(PLAYER, menu.clone());
    laid.menus().handle(&Owner::Engine, open).unwrap();
    laid.settle();
    laid
}

mod arranged;
mod changes;
mod display;
mod from_files;
mod saves;

#[test]
fn no_letter_is_drawn_when_the_pause_opens_after_a_loading_screen() {
    let folder = TempDir::new("letters-beforehand");
    let mut laid = Laid::with_files([1920, 1080], Some(&folder));
    // How many letters Bevy has drawn, and into how many pictures.
    let drawn = |laid: &Laid| {
        let set = laid.app.world().resource::<FontAtlasSet>();
        let all = || set.values().flatten();
        let letters = all().map(|atlas| atlas.glyph_to_atlas_index.len());
        (letters.sum::<usize>(), all().count())
    };
    laid.settle();
    assert_eq!(drawn(&laid), (0, 0));
    let loading = |laid: &mut Laid, coming| {
        laid.app.world_mut().resource_mut::<LoadingScreen>().coming = coming;
        laid.settle();
    };
    loading(&mut laid, Some(Coming::default()));
    loading(&mut laid, None);
    while laid.app.world().resource::<LoadingScreen>().is_there() {
        laid.app.update();
    }
    laid.settle();
    let before = drawn(&laid);
    assert!(laid.texts().is_empty(), "nobody saw them");

    let playing = laid.app.world().resource::<Playing>().clone();
    let menus = laid.app.world_mut().resource_mut::<Menus>();
    open_pause(menus.into_inner(), &playing);
    laid.settle();
    assert!(!laid.texts().is_empty());
    assert_eq!(drawn(&laid), before);
}
