// SPDX-License-Identifier: GPL-3.0-only

use super::*;
use crate::model::{Branch, UiChange, UiModel, UiPatch};
use crate::parts::{
    Look, bar, button, choice, column, field, list, page, row, slider, switch, tabs, text,
};
use crate::plain::{PlainText, spoken};
use crate::renderer::{Shown, UiRenderer};
use Direction::{Down, Left, Right, Up};

const ME: PlayerId = PlayerId(1);

fn bells() -> Owner {
    Owner::Mod("bells".parse().unwrap())
}

fn act(name: &str) -> UiAction {
    UiAction::new(name)
}

fn press(id: &str) -> Branch {
    button(id, id, act(id))
}

/// The menus of a player as text.
struct Seen {
    host: UiHost,
    screen: PlainText,
}

impl Seen {
    fn new(lines: usize) -> Self {
        Self {
            host: UiHost::new(ME),
            screen: PlainText::with_lists_of(lines),
        }
    }

    /// One menu of a mod.
    fn of(menu: Branch) -> Self {
        let mut seen = Self::new(12);
        seen.host.use_device(Device::Pad);
        seen.open("menu", menu).unwrap();
        seen
    }

    fn open(&mut self, name: &str, menu: Branch) -> Result<(), UiProblem> {
        let model = UiModel::new(name, menu);
        self.host.handle(&bells(), UiRequest::Open(ME, model))
    }

    fn update(&mut self, patch: UiPatch) -> Result<(), UiProblem> {
        let update = UiRequest::Update("menu".into(), patch);
        self.host.handle(&bells(), update)
    }

    /// What the player sees, without the name of the mod.
    fn text(&mut self) -> &str {
        self.host.show(&mut self.screen, &Theme::CALM);
        let text = self.screen.text();
        text.strip_suffix("\nMod: bells").unwrap_or(text)
    }

    /// Goes there step by step, as with a controller, and says where that led.
    fn go(&mut self, way: &[Direction]) -> &str {
        for direction in way {
            self.text();
            self.host.navigate(*direction);
        }
        self.host.focus().map_or("", NodeId::as_str)
    }

    /// Presses the button of the controller, and says what the owner hears.
    fn confirm(&mut self) -> Vec<(String, Option<Value>)> {
        self.host.activate();
        self.told()
    }

    fn told(&mut self) -> Vec<(String, Option<Value>)> {
        let told = self.host.answers().into_iter().map(|answer| {
            assert_eq!((answer.owner, answer.player), (bells(), ME));
            match answer.did {
                Did::Used { action, value, .. } => (action.target, value),
                Did::PutBack { action, .. } => (format!("put back {}", action.target), None),
                Did::Closed => (format!("closed {}", answer.menu), None),
            }
        });
        told.collect()
    }
}

fn told(name: &str, value: impl Into<Value>) -> Vec<(String, Option<Value>)> {
    vec![(name.to_owned(), Some(value.into()))]
}

// Every kind of part with a controller.

#[test]
fn a_controller_presses_a_button_and_goes_past_a_text_and_a_bar() {
    let mut seen = Seen::of(column(
        "all",
        [
            text("title", Look::Title, "Bells"),
            press("ring").about("It is loud."),
            text("said", Look::Plain, "Nobody rang."),
            bar("rope", "Rope", 70, 100),
            press("rest"),
            press("rust").off(),
        ],
    ));
    assert_eq!(
        seen.text(),
        "# Bells\n> [ring]\nNobody rang.\nRope: 70/100\n  [rest]\n[rust] (cannot be used now)\n\nIt is loud."
    );
    assert_eq!(seen.confirm(), [("ring".to_owned(), None)]);
    assert_eq!(seen.go(&[Down]), "rest");
    // What is off is no place to go, and there is no way out at the end.
    assert_eq!(seen.go(&[Down, Down, Left]), "rest");
    assert_eq!(seen.confirm(), [("rest".to_owned(), None)]);
    assert_eq!(seen.go(&[Up, Up]), "ring");
}

#[test]
fn a_controller_turns_a_switch() {
    let mut seen = Seen::of(switch("deep", "Deep", false).does(act("deep")));
    assert_eq!(seen.text(), "> Deep: Off");
    assert_eq!(seen.confirm(), told("deep", true));
    assert_eq!(seen.text(), "> Deep: On");
    assert_eq!(seen.confirm(), told("deep", false));
}

#[test]
fn a_controller_moves_a_slider_in_steps() {
    let loud = |value| slider("loud", "Loud", value, [10, 95, 20]).does(act("loud"));
    let mut seen = Seen::of(column("all", [loud(50), press("other")]));
    seen.go(&[Right]);
    assert_eq!(seen.told(), told("loud", 70));
    seen.go(&[Right, Right]);
    // The last step is a short one, and after it nothing more happens.
    assert_eq!(seen.told(), [told("loud", 90), told("loud", 95)].concat());
    assert_eq!(seen.go(&[Right]), "loud");
    assert_eq!(seen.told(), []);
    seen.go(&[Left]);
    assert_eq!(seen.told(), told("loud", 90));
    assert_eq!(seen.confirm(), []);
    // A value between two steps goes to the next one.
    for (way, value) in [(Left, 50), (Right, 70)] {
        seen.update(UiPatch::set("loud", "value", 53)).unwrap();
        seen.go(&[way]);
        assert_eq!(seen.told(), told("loud", value));
    }
    // Numbers at the ends of what there is.
    let ends = slider("loud", "Loud", 0, [i64::MIN, i64::MAX, i64::MAX]).does(act("loud"));
    seen.update(UiPatch::put(ends)).unwrap();
    seen.go(&[Right, Right, Right, Left, Left, Left, Left]);
    let last = seen.told().pop().unwrap();
    assert_eq!(last.1, Some(i64::MIN.into()));
}

#[test]
fn a_controller_goes_through_a_choice() {
    let options = ["bronze", "iron", "glass"].map(str::to_owned);
    let mut seen = Seen::of(choice("metal", "Metal", &options, "iron").does(act("metal")));
    assert_eq!(seen.text(), "> Metal: iron (bronze, iron, glass)");
    seen.go(&[Right]);
    assert_eq!(seen.told(), told("metal", "glass"));
    // To the side it ends there, and with the button it goes round.
    seen.go(&[Right]);
    assert_eq!(seen.told(), []);
    assert_eq!(seen.confirm(), told("metal", "bronze"));
    seen.go(&[Left]);
    assert_eq!(seen.told(), []);
}

#[test]
fn a_controller_writes_with_the_keyboard_on_the_screen() {
    let name = field("name", "Name", "Bo")
        .with("most", 4)
        .does(act("name"));
    let mut seen = Seen::of(column("all", [name, press("other")]));
    assert_eq!(seen.confirm(), []);
    assert!(!seen.host.takes_letters());
    let shown = seen.text();
    assert!(shown.starts_with("## Name\n# Bo|\n  [1]"), "{shown}");
    let to = |seen: &mut Seen, key: &str| {
        let keys = seen.host.writing.as_mut().unwrap().keys.as_mut().unwrap();
        keys.focus = Some(keys.tree.find(&key.into()).unwrap());
        seen.confirm()
    };
    // From G it is two up to 5 and three down to the last row.
    assert_eq!(seen.go(&[Up, Up]), "key 5");
    assert_eq!(seen.go(&[Down, Down, Right]), "key h");
    for key in ["shift", "key n", "key n", "key n"] {
        assert_eq!(to(&mut seen, key), []);
    }
    // There is room for four letters, and one capital letter is one.
    assert!(seen.text().contains("# BoNn|"), "{}", seen.text());
    to(&mut seen, "erase");
    assert_eq!(to(&mut seen, "done"), told("name", "BoN"));
    assert_eq!(seen.text(), "> Name: BoN\n  [other]");
    // Back leaves the keyboard and not the menu, and what was written is gone.
    seen.confirm();
    to(&mut seen, "erase");
    seen.host.back();
    assert_eq!(seen.told(), []);
    assert_eq!(seen.text(), "> Name: BoN\n  [other]");
    // The mod changes something beside the field, and then it takes the field away.
    seen.confirm();
    seen.update(UiPatch::set("other", "text", "Other")).unwrap();
    assert!(seen.text().starts_with("## Name"));
    seen.update(UiPatch::set("other", "text", "other")).unwrap();
    seen.update(UiPatch::put(press("name"))).unwrap();
    assert_eq!(seen.text(), "> [name]\n  [other]");
    assert_eq!(seen.confirm(), [("name".to_owned(), None)]);
}

#[test]
fn a_controller_goes_through_the_pages() {
    let pages = tabs(
        "tabs",
        [
            page("one", "One", [press("a"), press("b")]),
            page("two", "Two", [press("c")]),
            page("empty", "Empty", []),
        ],
    );
    let mut seen = Seen::of(column("all", [pages, press("below")]));
    // The first part of a page has the focus, and not the name of the page.
    assert_eq!(
        seen.text(),
        "  [One*]    [Two]    [Empty]\n> [a]\n  [b]\n  [below]"
    );
    seen.host.turn(true);
    assert_eq!(
        seen.text(),
        "  [One]    [Two*]    [Empty]\n> [c]\n  [below]"
    );
    seen.host.turn(true);
    assert_eq!(seen.go(&[]), "empty");
    seen.host.turn(true);
    assert_eq!(seen.go(&[]), "empty");
    // The names of the pages are a row, and the one with the focus is shown.
    assert_eq!(seen.go(&[Left]), "two");
    assert_eq!(seen.go(&[Down]), "c");
    // From the page the way up leads to its own name, though that of another one is nearer.
    assert_eq!(seen.go(&[Up]), "two");
    assert_eq!(seen.go(&[Left]), "one");
    seen.confirm();
    assert_eq!(seen.go(&[]), "a");
    assert_eq!(seen.go(&[Down, Down]), "below");
    seen.host.turn(false);
    assert_eq!(seen.go(&[]), "below");

    // The owner makes the menu anew, and the player stays on the page.
    seen.host.turn(true);
    let pages = |two| tabs("tabs", [page("one", "One", []), page("two", "Two", [two])]);
    seen.update(UiPatch::put(pages(press("d")))).unwrap();
    assert_eq!(seen.text(), "  [One]    [Two*]\n> [d]\n  [below]");
    let other = pages(press("d")).with("shown", "one");
    seen.update(UiPatch::put(other)).unwrap();
    assert_eq!(seen.text(), "> [One*]    [Two]\n  [below]");
}

#[test]
fn a_list_scrolls_to_what_has_the_focus() {
    let mut parts = vec![text("heading", Look::Heading, "Rings")];
    parts.extend((0..9).map(|at| press(&at.to_string())));
    let mut seen = Seen::new(4);
    let menu = column("all", [list("list", parts), press("below")]);
    seen.open("menu", menu).unwrap();
    assert_eq!(seen.text(), "## Rings\n> [0]\n  [1]\n  [2]\n  [below]");
    // What is in the list comes before what is below it.
    assert_eq!(seen.go(&[Down, Down, Down]), "3");
    assert_eq!(seen.text(), "  [0]\n  [1]\n  [2]\n> [3]\n  [below]");
    seen.host.turn(true);
    assert_eq!(seen.text(), "  [5]\n  [6]\n  [7]\n> [8]\n  [below]");
    assert_eq!(seen.go(&[Down]), "below");
    assert_eq!(seen.go(&[Up]), "8");
    // The first one takes its heading along.
    seen.host.turn(false);
    assert_eq!(seen.go(&[Up]), "0");
    assert!(seen.text().starts_with("## Rings\n> [0]"));
    // The wheel moves the list and not the focus.
    seen.host.wheel([1.0, 1.0], 4.0);
    assert_eq!(seen.text(), "  [3]\n  [4]\n  [5]\n  [6]\n  [below]");
    seen.host.wheel([1.0, 1.0], 99.0);
    seen.host.point([4.0, 0.0]);
    assert_eq!(seen.text(), "> [5]\n  [6]\n  [7]\n  [8]\n  [below]");
    // Less is in it now.
    let less = list("list", [press("7"), press("8")]);
    seen.update(UiPatch::put(less)).unwrap();
    assert_eq!(seen.text(), "  [7]\n> [8]\n  [below]");

    // A menu without a list scrolls as a whole.
    let all = column("all", (0..9).map(|at| press(&at.to_string())));
    seen.open("menu", all).unwrap();
    seen.host.turn(true);
    assert_eq!(seen.text(), "  [5]\n  [6]\n  [7]\n> [8]");
}

#[test]
fn a_controller_goes_by_where_the_parts_are_and_uses_a_part_that_is_not_known() {
    let dial = Branch::new("dial", "dial", "Turn the dial")
        .does(act("turn"))
        .holds([text("degrees", Look::Quiet, "It stands at 7.")]);
    let mut seen = Seen::of(row(
        "all",
        [
            column("left", [press("a"), press("b"), press("c")]),
            column("right", [text("space", Look::Plain, "Right\n"), dial]),
        ],
    ));
    assert_eq!(
        seen.text(),
        "> [a]  Right\n  [b]    [Turn the dial]\n  [c]  It stands at 7."
    );
    assert_eq!(seen.go(&[Down, Right]), "dial");
    assert_eq!(seen.confirm(), [("turn".to_owned(), None)]);
    assert_eq!(seen.go(&[Left]), "b");
    assert_eq!(seen.go(&[Down, Down]), "c");
}

// What is open.

#[test]
fn what_is_open_stays_when_something_is_refused() {
    let mut seen = Seen::of(column("all", [press("a"), press("b")]));
    seen.go(&[Down]);
    let before = seen.text().to_owned();
    let itself = UiProblem::Twice("a".into());
    assert_eq!(
        seen.open("menu", column("a", [press("a")])),
        Err(itself.clone())
    );
    // The first change is fine and the second one is not, so none of them counts.
    let changes = UiPatch(vec![
        UiChange::Set("a".into(), "text".to_owned(), "other".into()),
        UiChange::Put(UiModel::new("", column("b", [press("a")])).nodes),
    ]);
    assert_eq!(seen.update(changes), Err(itself));
    let nowhere = Err(UiProblem::NothingToChange("c".into()));
    assert_eq!(seen.update(UiPatch::put(press("c"))), nowhere);
    assert_eq!(seen.update(UiPatch::set("c", "text", "")), nowhere);
    // One that contains itself, taken out by the next change.
    let mut nodes = UiModel::new("", column("b", [column("c", [])])).nodes;
    nodes[1].children.push("b".into());
    let changes = UiPatch(vec![
        UiChange::Put(nodes),
        UiChange::Put(UiModel::new("", press("b")).nodes),
    ]);
    seen.update(changes).unwrap();
    assert_eq!(seen.text(), before);
    let many = vec![UiChange::Put(Vec::new()); Limits::OF_A_MOD.parts + 1];
    let too_many = Err(UiProblem::TooManyParts(Limits::OF_A_MOD.parts));
    assert_eq!(seen.update(UiPatch(many)), too_many);
    // The menu of another mod is out of reach.
    let owner = Owner::Mod("ropes".parse().unwrap());
    let refused = seen.host.handle(&owner, UiRequest::Close("menu".into()));
    assert_eq!(refused, Err(UiProblem::NotOpen("menu".into())));
    assert_eq!(seen.text(), before);
}

#[test]
fn the_menus_lie_on_each_other_and_each_keeps_its_focus() {
    let mut seen = Seen::of(column("all", [press("a"), press("b")]));
    seen.go(&[Down]);
    seen.open("second", press("c")).unwrap();
    let pause = UiModel::new("pause", column("all", [press("go-on")]));
    let open = UiRequest::Open(ME, pause);
    seen.host.handle(&Owner::Engine, open).unwrap();
    // A mod does not take the place of the menu of the engine.
    seen.open("third", press("d")).unwrap();
    assert_eq!(seen.host.top(), Some((&Owner::Engine, &"pause".into())));
    seen.host.back();
    let closed = seen.host.answers();
    assert_eq!(
        (&closed[0].owner, &closed[0].did),
        (&Owner::Engine, &Did::Closed)
    );
    assert_eq!(seen.go(&[]), "d");
    // The same menu again comes on top, with the focus where it was.
    let again = column("all", [press("a"), press("b"), press("e")]);
    seen.open("menu", again).unwrap();
    assert_eq!(seen.go(&[]), "b");
    // The part with the focus goes, so the next one gets it.
    let less = column("all", [press("a"), press("e")]);
    seen.update(UiPatch::put(less)).unwrap();
    assert_eq!(seen.go(&[]), "e");
    // The owner closes its own menu, and hears nothing of it.
    seen.host
        .handle(&bells(), UiRequest::Close("menu".into()))
        .unwrap();
    assert_eq!(seen.told(), []);
    for name in ["third", "second"] {
        seen.host.back();
        assert_eq!(seen.told(), [(format!("closed {name}"), None)]);
    }
    assert!(!seen.host.is_open());
    assert_eq!(seen.text(), "");
    seen.host.back();
    seen.host.activate();
    seen.host.turn(true);
    assert_eq!(seen.go(&[Down]), "");
    assert_eq!(seen.told(), []);
}

#[test]
fn a_menu_for_another_player_is_checked_and_not_shown() {
    let mut seen = Seen::new(9);
    let mut ask = |menu| {
        let model = UiModel::new("menu", menu);
        seen.host
            .handle(&bells(), UiRequest::Open(PlayerId(2), model))
    };
    assert_eq!(ask(press("a")), Ok(()));
    let twice = Err(UiProblem::Twice("a".into()));
    assert_eq!(ask(column("a", [press("a")])), twice);
    assert!(!seen.host.is_open());
}

#[test]
fn a_mod_has_no_more_menus_open_than_the_limit() {
    let mut seen = Seen::new(4);
    let most = Limits::OF_A_MOD.menus;
    for menu in 0..most {
        seen.open(&menu.to_string(), press("a")).unwrap();
    }
    let too_many = Err(UiProblem::TooManyMenus(most));
    assert_eq!(seen.open("more", press("a")), too_many);
    // One that is open already is no new one.
    assert_eq!(seen.open("0", press("b")), Ok(()));
    assert_eq!(seen.go(&[]), "b");
}

// Keyboard and mouse.

#[test]
fn a_keyboard_writes_into_the_field_itself() {
    let name = field("name", "Name", "").with("most", 5).does(act("name"));
    let mut seen = Seen::of(column("all", [name, press("other")]));
    seen.host.use_device(Device::Keyboard);
    assert_eq!(seen.text(), "> Name: empty\n  [other]");
    seen.confirm();
    assert!(seen.host.takes_letters());
    seen.host.write("J\u{8}\u{f6}rg\n");
    seen.host.erase();
    // An arrow is no way out of the text.
    assert_eq!(seen.go(&[Down]), "name");
    // The mod opens another menu in the meantime, and that comes below.
    seen.open("other", press("a")).unwrap();
    assert_eq!(seen.text(), "> Name: J\u{f6}r|\n  [other]");
    assert_eq!(seen.confirm(), told("name", "J\u{f6}r"));
    assert!(!seen.host.takes_letters());
    seen.confirm();
    seen.host.write("abc");
    seen.host.back();
    assert_eq!(seen.text(), "> Name: J\u{f6}r\n  [other]");
    assert_eq!(seen.told(), []);
    // The player takes the controller, and then the keyboard again.
    seen.confirm();
    seen.host.use_device(Device::Pad);
    assert!(!seen.host.takes_letters());
    seen.host.use_device(Device::Keyboard);
    assert!(seen.host.takes_letters());
    seen.host
        .handle(&bells(), UiRequest::Close("menu".into()))
        .unwrap();
    assert!(!seen.host.takes_letters());
}

#[test]
fn a_mouse_points_presses_and_pulls() {
    let loud = slider("loud", "Loud", 0, [0, 10, 5]).does(act("loud"));
    let name = field("name", "Name", "Bo").does(act("name"));
    let mut seen = Seen::of(column("all", [press("a"), loud, name, press("b")]));
    seen.host.use_device(Device::Mouse);
    assert_eq!(
        seen.text(),
        "> [a]\n  Loud: 0 (0\u{2013}10)\n  Name: Bo\n  [b]"
    );
    seen.host.point([3.0, 3.5]);
    assert_eq!(seen.go(&[]), "b");
    // Beside everything nothing changes.
    seen.host.point([70.0, 0.0]);
    seen.host.press([70.0, 0.0]);
    assert_eq!(seen.go(&[]), "b");
    assert_eq!(seen.told(), []);
    // Beside its line a slider only gets the focus. A press never changes a value by the way.
    seen.host.press([40.0, 1.0]);
    seen.host.point([9.0, 1.0]);
    assert_eq!(seen.go(&[]), "loud");
    assert_eq!(seen.told(), []);
    // The line of the slider is 16 wide here, with a step in the middle.
    seen.host.press([9.0, 1.0]);
    assert_eq!(seen.told(), told("loud", 5));
    seen.host.point([99.0, 0.0]);
    seen.host.point([10.0, 0.0]);
    assert_eq!(seen.told(), [told("loud", 10), told("loud", 5)].concat());
    seen.host.release();
    seen.host.point([3.0, 0.0]);
    assert_eq!(seen.go(&[]), "a");
    assert_eq!(seen.told(), []);
    // A press somewhere else keeps what was written.
    seen.text();
    seen.host.press([3.0, 2.0]);
    seen.host.write("b");
    seen.host.press([3.0, 3.0]);
    let answers = [told("name", "Bob"), vec![("b".to_owned(), None)]].concat();
    assert_eq!(seen.told(), answers);
}

#[test]
fn what_has_the_focus_is_said() {
    let options = ["thin", "thick"].map(str::to_owned);
    let mut seen = Seen::of(column(
        "all",
        [
            press("Ring").about("It is loud."),
            switch("s", "Deep", true),
            slider("l", "Loud", 7, [0, 9, 1]).about("How loud."),
            choice("c", "Rope", &options, "thick"),
            field("f", "Name", ""),
            Branch::new("dial", "dial", "Turn").does(act("turn")),
        ],
    ));
    let mut said = Vec::new();
    for _ in 0..6 {
        said.push(spoken(&seen.host.shown().unwrap()).unwrap());
        seen.go(&[Down]);
    }
    let all = [
        "Ring, button. It is loud.",
        "Deep, switch, On.",
        "Loud, slider, 7 (0\u{2013}9). How loud.",
        "Rope, choice, thick (thin, thick).",
        "Name, text field, empty.",
        "Turn, button.",
    ];
    assert_eq!(said, all);
}

/// Tells where the parts are only when one of them moved, as a graphics library does.
#[derive(Default)]
struct Sparing {
    text: PlainText,
    told: Option<Places>,
}

impl UiRenderer for Sparing {
    fn draw(&mut self, shown: Option<&Shown<'_>>, theme: &Theme) {
        self.text.draw(shown, theme);
    }

    fn places(&mut self) -> Option<Places> {
        let places = self
            .text
            .places()
            .filter(|new| self.told.as_ref() != Some(new));
        if places.is_some() {
            self.told.clone_from(&places);
        }
        places
    }
}

#[test]
fn a_list_scrolls_to_the_focus_also_when_nothing_moved_since() {
    let mut host = UiHost::new(ME);
    let menu = list("list", (0..9).map(|at| press(&at.to_string())));
    let open = UiRequest::Open(ME, UiModel::new("menu", menu));
    host.handle(&Owner::Engine, open).unwrap();
    let text = PlainText::with_lists_of(3);
    let mut screen = Sparing { text, told: None };
    let mut show = |host: &mut UiHost| {
        host.show(&mut screen, &Theme::CALM);
        screen.text.text().to_owned()
    };
    show(&mut host);
    for _ in 0..3 {
        host.navigate(Down);
        show(&mut host);
    }
    assert_eq!(show(&mut host), "  [1]\n  [2]\n> [3]");
    // The player looks at the others, and the list stays there.
    host.wheel([1.0, 1.0], 9.0);
    assert_eq!(show(&mut host), "  [6]\n  [7]\n  [8]");
    assert_eq!(show(&mut host), "  [6]\n  [7]\n  [8]");
}

#[test]
fn a_menu_says_of_which_mod_it_is() {
    let mut seen = Seen::of(column("all", [field("name", "Name", "Ada")]));
    seen.text();
    assert_eq!(seen.screen.text(), "> Name: Ada\nMod: bells");
    // The keyboard for a field of a mod says it too, because it asks in the words of the mod.
    seen.host.activate();
    seen.text();
    assert!(seen.screen.text().ends_with("\nMod: bells"));
    let own = UiModel::new("own", column("all", [press("a")]));
    let open = UiRequest::Open(ME, own);
    seen.host.back();
    seen.host.handle(&Owner::Engine, open).unwrap();
    seen.text();
    assert_eq!(seen.screen.text(), "> [a]");
}

#[test]
fn an_update_takes_away_what_was_in_a_part_wherever_it_stands_in_the_list() {
    let mut seen = Seen::new(12);
    let mut model = UiModel::new(
        "menu",
        column("all", [column("in", [press("a")]), press("b")]),
    );
    // The part `a` comes before `in`, which holds it.
    model.nodes.swap(1, 2);
    let open = UiRequest::Open(ME, model);
    seen.host.handle(&bells(), open).unwrap();
    let new = UiPatch::put(column("in", [press("c")]));
    seen.update(new).unwrap();
    assert_eq!(seen.text(), "> [c]\n  [b]");
}

#[test]
fn a_whole_menu_can_be_put_anew_and_names_without_end_are_refused() {
    let most = Limits::OF_A_MOD.parts;
    let full = || column("all", (1..most).map(|at| press(&at.to_string())));
    let mut seen = Seen::of(full());
    seen.update(UiPatch::put(full())).unwrap();
    let mut endless = UiModel::new("", column("all", [press("1")])).nodes;
    endless[0].children = vec!["1".into(); most + 1];
    let patch = UiPatch(vec![UiChange::Put(endless)]);
    assert_eq!(seen.update(patch), Err(UiProblem::TooManyParts(most)));
}

#[test]
fn a_controller_reaches_all_that_stands_beside_a_slider() {
    let loud = |id: &str| slider(id, id, 5, [0, 9, 1]).does(act(id));
    let options = ["thin", "thick"].map(str::to_owned);
    let rope = choice("rope", "Rope", &options, "thin").does(act("rope"));
    let mut seen = Seen::of(row("all", [loud("a"), rope, loud("b"), press("c")]));
    // To the sides the value changes, so down and up lead on where nothing is below or above.
    assert_eq!(seen.go(&[Down]), "rope");
    assert_eq!(seen.go(&[Down]), "b");
    assert_eq!(seen.go(&[Down]), "c");
    assert_eq!(seen.go(&[Down]), "c");
    assert_eq!(seen.go(&[Left]), "b");
    assert_eq!(seen.go(&[Up, Up, Up]), "a");
    assert_eq!(seen.told(), []);
}

#[test]
fn an_update_keeps_the_focus_in_view_and_leaves_a_player_who_scrolled_away() {
    let menu = |more: usize| {
        let more = (0..more).map(|at| press(&format!("more {at}")));
        list("list", more.chain((0..9).map(|at| press(&at.to_string()))))
    };
    let mut seen = Seen::new(3);
    seen.open("menu", menu(0)).unwrap();
    seen.go(&[Down; 4]);
    assert_eq!(seen.text(), "  [2]\n  [3]\n> [4]");
    seen.update(UiPatch::put(menu(5))).unwrap();
    assert_eq!(seen.text(), "  [2]\n  [3]\n> [4]");
    seen.host.wheel([1.0, 1.0], -4.0);
    let away = "  [more 3]\n  [more 4]\n  [0]";
    assert_eq!(seen.text(), away);
    seen.update(UiPatch::put(menu(5))).unwrap();
    assert_eq!(seen.text(), away);
}

#[test]
fn nobody_uses_a_part_that_is_scrolled_out_of_view() {
    let loud = slider("loud", "Loud", 5, [0, 9, 1]).does(act("loud"));
    let parts = [press("first"), loud].into_iter();
    let parts = parts.chain((0..9).map(|at| press(&at.to_string())));
    let mut seen = Seen::new(3);
    seen.open("menu", list("list", parts)).unwrap();
    seen.text();
    let away = |seen: &mut Seen| {
        seen.host.wheel([1.0, 1.0], 5.0);
        assert_eq!(seen.text(), "  [3]\n  [4]\n  [5]");
    };
    away(&mut seen);
    // The first press only brings it back, and the next one counts.
    assert_eq!(seen.confirm(), []);
    assert!(seen.text().starts_with("> [first]"));
    assert_eq!(seen.confirm(), [("first".to_owned(), None)]);
    seen.go(&[Down]);
    away(&mut seen);
    seen.host.navigate(Right);
    assert_eq!(seen.told(), []);
    assert!(seen.text().contains("> Loud: 5"));
    seen.host.navigate(Right);
    assert_eq!(seen.told(), told("loud", 6));
}

#[test]
fn a_menu_of_the_engine_is_never_below_the_one_in_which_the_player_writes() {
    let mut seen = Seen::of(column(
        "all",
        [field("name", "Name", "Bo").does(act("name"))],
    ));
    seen.host.use_device(Device::Keyboard);
    seen.confirm();
    seen.host.write("b");
    let pause = UiModel::new("pause", column("all", [press("go-on")]));
    let open = UiRequest::Open(ME, pause);
    seen.host.handle(&Owner::Engine, open).unwrap();
    assert_eq!(seen.text(), "> [go-on]");
    assert!(!seen.host.takes_letters());
    seen.host.back();
    seen.host.answers();
    // The field has what it had before, and the mod heard of nothing.
    assert_eq!(seen.text(), "> Name: Bo");
}

#[test]
fn a_menu_that_its_owner_opens_again_goes_on_with_what_the_player_does() {
    let menu = |more| {
        let name = field("name", "Name", "Bo").does(act("name"));
        column("all", [name, press(more)])
    };
    let mut seen = Seen::of(menu("a"));
    seen.host.use_device(Device::Mouse);
    seen.confirm();
    seen.host.write("b");
    seen.open("menu", menu("c")).unwrap();
    assert_eq!(seen.text(), "> Name: Bob|\n  [c]");
    // A press in the field itself changes nothing, and tells the mod nothing.
    seen.host.press([3.0, 0.0]);
    assert_eq!(seen.told(), []);
    assert!(seen.host.takes_letters());
    // Without the field there is nothing left to write in.
    seen.open("menu", press("c")).unwrap();
    assert!(!seen.host.takes_letters());
    assert_eq!(seen.told(), []);
}

#[test]
fn a_menu_below_changes_nothing_of_the_one_on_top() {
    let mut seen = Seen::new(3);
    seen.host.use_device(Device::Mouse);
    seen.open("menu", column("all", [press("a"), press("b")]))
        .unwrap();
    let names = ["c", "d", "e", "f", "g", "h"];
    seen.open("top", list("all", names.map(press))).unwrap();
    seen.text();
    seen.host.wheel([3.0, 1.0], 3.0);
    let before = seen.text().to_owned();
    assert!(!before.contains("[c]"), "{before}");
    // The part with the focus goes from the menu below.
    seen.update(UiPatch::put(column("all", [press("b")])))
        .unwrap();
    assert_eq!(seen.text(), before);
}

#[test]
fn the_mouse_lets_go_of_a_slider_when_another_menu_comes_on_top() {
    let loud = || slider("loud", "Loud", 0, [0, 10, 5]).does(act("loud"));
    let mut seen = Seen::of(loud());
    seen.host.use_device(Device::Mouse);
    seen.text();
    seen.host.press([9.0, 0.0]);
    assert!(seen.host.is_held());
    seen.told();
    seen.open("other", loud()).unwrap();
    seen.text();
    seen.host.point([99.0, 0.0]);
    assert_eq!(seen.told(), []);
}

#[test]
fn a_menu_of_the_engine_says_what_a_step_back_does() {
    let menu = |back: &str| column("all", [press("a"), press("b")]).does(act(back));
    let mut host = UiHost::new(ME);
    let open = |host: &mut UiHost, owner: &Owner, menu: Branch| {
        let open = UiRequest::Open(ME, UiModel::new("menu", menu));
        host.handle(owner, open).unwrap();
    };
    open(&mut host, &Owner::Engine, menu("ask"));
    host.navigate(Down);
    host.back();
    let used = |node: &str, action: &str| Did::Used {
        node: node.into(),
        action: act(action),
        value: None,
    };
    let did = |host: &mut UiHost| host.answers().pop().map(|answer| answer.did);
    assert_eq!(did(&mut host), Some(used("all", "ask")));
    // It is still there, and so is the focus.
    assert_eq!(host.focus(), Some(&"b".into()));
    // An update can give it another one.
    let update = UiRequest::Update("menu".into(), UiPatch::put(menu("other")));
    host.handle(&Owner::Engine, update).unwrap();
    host.back();
    assert_eq!(did(&mut host), Some(used("all", "other")));
    // A single button is not the menu around others.
    open(&mut host, &Owner::Engine, press("alone").off());
    host.back();
    assert_eq!(did(&mut host), Some(Did::Closed));
    // Nobody is kept in the menu of a mod.
    open(&mut host, &bells(), menu("ask"));
    host.back();
    assert_eq!(did(&mut host), Some(Did::Closed));
    assert!(!host.is_open());
}

#[test]
fn a_text_that_is_longer_than_the_screen_is_read_with_the_directions() {
    let lines: Vec<_> = (1..=9).map(|line| line.to_string()).collect();
    let long = text("long", Look::Plain, &lines.join("\n"));
    let mut seen = Seen::new(4);
    let list = list("list", [long, press("a"), press("b")]);
    seen.open("menu", column("all", [list, press("c")]))
        .unwrap();
    // The first part has the focus and is there to be used, with as much of the text as there is room for.
    assert_eq!(seen.text(), "7\n8\n9\n> [a]\n  [c]");
    assert_eq!(seen.confirm(), [("a".to_owned(), None)]);
    let up = |seen: &mut Seen| {
        assert_eq!(seen.go(&[Up]), "a");
        seen.text().to_owned()
    };
    assert_eq!(up(&mut seen), "5\n6\n7\n8\n  [c]");
    assert_eq!(up(&mut seen), "3\n4\n5\n6\n  [c]");
    assert_eq!(up(&mut seen), "1\n2\n3\n4\n  [c]");
    assert_eq!(up(&mut seen), "1\n2\n3\n4\n  [c]");
    // An update leaves the player where he reads.
    let update = UiPatch::set("b", "about", "It is new.");
    seen.update(update).unwrap();
    assert_eq!(seen.text(), "1\n2\n3\n4\n  [c]");
    // The way back goes by the text too, and then on.
    assert_eq!(seen.go(&[Down]), "a");
    assert_eq!(seen.text(), "3\n4\n5\n6\n  [c]");
    assert_eq!(seen.go(&[Down, Down]), "a");
    assert_eq!(seen.text(), "7\n8\n9\n> [a]\n  [c]");
    assert_eq!(seen.go(&[Down]), "b");
    assert_eq!(seen.go(&[Down]), "c");
}

#[test]
fn a_text_at_the_end_of_a_list_is_read_before_the_way_leads_out_of_it() {
    let long = |id: &str| text(id, Look::Plain, &format!("{id}1\n{id}2\n{id}3\n{id}4"));
    let mut seen = Seen::new(4);
    let list = list("list", [long("a"), press("in"), long("b")]);
    let all = column("all", [press("above"), list, press("below")]);
    seen.open("menu", all).unwrap();
    assert_eq!(seen.go(&[Down]), "in");
    assert_eq!(seen.text(), "  [above]\na2\na3\na4\n> [in]\n  [below]");
    let mut text = |way, focus| {
        assert_eq!(seen.go(&[way]), focus);
        seen.text().to_owned()
    };
    assert_eq!(text(Down, "in"), "  [above]\na4\n> [in]\nb1\nb2\n  [below]");
    // The part that has the focus can be out of view, and the way goes on from what is seen.
    assert_eq!(text(Down, "in"), "  [above]\nb1\nb2\nb3\nb4\n  [below]");
    assert!(text(Down, "below").ends_with("> [below]"));
    text(Up, "in");
    let start = "  [above]\na1\na2\na3\na4\n  [below]";
    assert_eq!(text(Up, "in"), start);
    assert!(text(Up, "above").starts_with("> [above]"));
}

#[test]
fn a_list_that_shows_only_text_is_not_passed_over() {
    let menu = |list_id: &str| {
        let long = text("long", Look::Plain, "1\n2\n3\n4");
        let list = list(list_id, [long, press("a"), press("b")]);
        column("all", [list, press("below")])
    };
    let mut seen = Seen::new(3);
    seen.open("menu", menu("list")).unwrap();
    assert_eq!(seen.go(&[Down, Down]), "below");
    // Another list begins at its start, and the focus stays below it.
    seen.update(UiPatch::put(menu("other"))).unwrap();
    assert_eq!(seen.text(), "1\n2\n3\n> [below]");
    assert_eq!(seen.go(&[Up]), "a");
    assert_eq!(seen.text(), "3\n4\n> [a]\n  [below]");
}

#[test]
fn a_part_that_is_higher_than_the_list_is_read_from_its_upper_end_to_its_lower_one() {
    let high = button("high", "1\n2\n3\n4\n5", act("high"));
    let mut seen = Seen::new(3);
    seen.open("menu", list("list", [press("a"), high, press("b")]))
        .unwrap();
    assert_eq!(seen.go(&[Down]), "high");
    assert_eq!(seen.text(), "> [1\n2\n3");
    assert_eq!(seen.go(&[Down, Down]), "high");
    assert_eq!(seen.text(), "4\n5]\n  [b]");
    assert_eq!(seen.go(&[Down]), "b");
    assert_eq!(seen.go(&[Up]), "high");
    assert_eq!(seen.text(), "> [1\n2\n3");
    assert_eq!(seen.go(&[Up]), "a");
}

#[test]
fn a_step_that_leads_nowhere_moves_nothing() {
    let title = text("title", Look::Plain, "title");
    let high = button("high", "1\n2\n3", act("high"));
    let mut seen = Seen::new(2);
    seen.open("menu", list("list", [title, high])).unwrap();
    let mut ends = Vec::new();
    for way in [Up, Down] {
        assert_eq!(seen.go(&[way; 9]), "high");
        let end = seen.text().to_owned();
        assert_eq!(seen.go(&[way]), "high");
        assert_eq!(seen.text(), end);
        ends.push(end);
    }
    assert_eq!(ends, ["title\n> [1", "2\n3]"]);
}
