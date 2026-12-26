// SPDX-License-Identifier: GPL-3.0-only

use nvdata_menu::{Limits, MenuDoc, NoIncludes};
use nvdata_testkit::menu::{MADE_UP_NAMES, Part, list_of, made_up};
use nvdata_testkit::rng::Rng;

use crate::tree::{MENU, NONE};
use crate::{Seen, Setup, TileId, TileTree, TreeLimits, TreeProblem, Value};

fn document(menu: &Part) -> MenuDoc {
    MenuDoc::read("a", &menu.bytes(), &mut NoIncludes, &Limits::default()).expect("a menu")
}

fn piece(text: &str) -> MenuDoc {
    MenuDoc::read_piece("a", text.as_bytes(), &mut NoIncludes, &Limits::default()).expect("a piece")
}

fn build(menu: &Part, limits: TreeLimits) -> TileTree {
    let setup = Setup {
        limits,
        ..Setup::default()
    };
    TileTree::build(&document(menu), &setup).expect("tiles")
}

fn tree(menu: &Part) -> TileTree {
    build(menu, TreeLimits::default())
}

fn menu() -> Part {
    Part::called("menu", "Menu")
}

fn number_of(tree: &mut TileTree, path: &str) -> f32 {
    tree.read(path).expect(path).number()
}

/// Settles until nothing is left, and says how often that took.
fn settle_all(tree: &mut TileTree) -> usize {
    (1..10_000)
        .find(|_| !tree.settle().unfinished)
        .expect("it comes to an end")
}

/// Everything that is seen, by the place of the tile.
fn picture(tree: &TileTree) -> Vec<Option<Seen>> {
    let alive = tree.tiles.iter().filter(|tile| tile.alive);
    alive.map(|tile| tile.seen.clone()).collect()
}

/// What the tree holds is counted where it is changed; here it is counted anew.
fn check_books(tree: &TileTree) {
    let mut parts = 0;
    for (tile, slot) in tree.tiles.iter().zip(0_u32..) {
        if !tile.alive {
            assert!(tile.traits.is_empty() && tile.children.is_empty() && tile.seen.is_none());
            continue;
        }
        parts += 1 + tile.traits.len();
        for child in &tile.children {
            assert!(tree.tile(*child).alive && tree.tile(*child).parent == slot);
        }
        for (name, of_trait) in &tile.traits {
            let found = &tree.traits[*of_trait as usize];
            assert_eq!((found.tile, found.name), (slot, *name));
            parts += found.work.as_ref().map_or(0, |work| work.size());
            for link in found.links.iter().filter(|link| link.to != NONE) {
                assert!(tree.traits[link.to as usize].tile != NONE);
                let users = &tree.users[tree.users_of(link.to)];
                assert!(users.contains(of_trait));
            }
        }
    }
    assert_eq!(parts, tree.parts());
}

/// Sets, rows, clicks and pieces at random, as scripts and the program do them in any order.
fn change(tree: &mut TileTree, rng: &mut Rng) {
    let mut tiles = vec![tree.menu()];
    let mut at = 0;
    while let Some(tile) = tiles.get(at).copied() {
        tiles.extend(tree.children(tile));
        at += 1;
    }
    let tile = tiles[rng.below(u32::try_from(tiles.len()).expect("few tiles")) as usize];
    let name = MADE_UP_NAMES[rng.below(8) as usize];
    #[allow(clippy::cast_precision_loss, reason = "a small number")]
    let number = rng.below(300) as f32 - 100.0;
    match rng.below(9) {
        0..=2 => {
            let of_trait = ["x", "_value", "visible", "locus", "depth", "_Other"];
            let of_trait = of_trait[rng.below(6) as usize];
            // What steps work out keeps a value that is set, so it would not be what its steps give.
            let name = tree.names.find(of_trait);
            let found = name.and_then(|name| tree.find_trait(tile.slot, name));
            if found.is_none_or(|slot| tree.traits[slot as usize].work.is_none()) {
                tree.set(tile, of_trait, number.into());
            }
        }
        3 => {
            let _ = tree.row(name, tile, None);
        }
        // A tile that holds much would take most of the menu with it, and little would be left to compare.
        4 if tree.children(tile).count() < 2 => {
            tree.remove(tile);
        }
        4 => {}
        5 => {
            tree.set_io("_value", number.into());
            tree.set_screen(number.abs() + 1.0, 500.0);
        }
        6 => {
            tree.point(Some(tile));
            tree.click(tile);
        }
        7 => {
            let own = ["x", "visible", "locus", "_value"][rng.below(4) as usize];
            let text = format!("<{own}>{number}</{own}><rect name='{name}'><x>5</x></rect>");
            tree.insert(tile, &piece(&text)).expect("room for a piece");
        }
        _ => {
            tree.next_frame();
            tree.picture_size(tile, number.abs(), 20.0);
        }
    }
}

#[test]
fn a_made_up_menu_settles_and_stays_as_it_is_when_all_is_worked_out_again() {
    for part in 0..4 {
        for seed in (0..100).filter(|seed| seed % 4 == part) {
            let mut tree = tree(&made_up(seed, 150));
            settle_all(&mut tree);
            let settled = tree.settle();
            assert_eq!(
                (settled.steps, settled.changed.len()),
                (0, 0),
                "seed {seed}"
            );
            check_books(&tree);
        }
    }
}

/// What was worked out change by change is what is worked out from nothing. What a circle reaches depends on the way
/// there, so it is left out of the comparison and only has to settle; random numbers are taken out of the menus.
fn changes_in_any_order(seeds: std::ops::Range<u64>) {
    let (mut compared, mut circular_ones) = (0, 0);
    for seed in seeds {
        let text = made_up(seed, 400).xml();
        let text = text.replace("<rand", "<max").replace("</rand", "</max");
        let doc = MenuDoc::read("a", text.as_bytes(), &mut NoIncludes, &Limits::default());
        let mut tree = TileTree::build(&doc.expect("a menu"), &Setup::default()).expect("tiles");
        let mut rng = Rng::new(seed + 1);
        for _ in 0..30 {
            for _ in 0..=rng.below(3) {
                change(&mut tree, &mut rng);
            }
            assert!(!tree.settle().unfinished);
            check_books(&tree);
        }
        let before = picture(&tree);
        for slot in 0..tree.tiles.len() {
            tree.tiles[slot].stale = true;
            tree.stale.push(u32::try_from(slot).expect("few tiles"));
        }
        assert_eq!(tree.settle().changed, [], "seed {seed}: what is seen");
        assert_eq!(before, picture(&tree));

        let values: Vec<_> = tree
            .traits
            .iter()
            .map(|found| found.value.clone())
            .collect();
        let circular = reached_by_a_circle(&tree);
        for slot in 0..tree.traits.len() {
            tree.touch(u32::try_from(slot).expect("few traits"));
        }
        tree.settle();
        for (slot, value) in values.iter().enumerate() {
            let found = &tree.traits[slot];
            if found.work.is_some() && circular[slot] {
                circular_ones += 1;
            } else if found.work.is_some() {
                let name = tree.names.text(found.name);
                assert_eq!(&found.value, value, "seed {seed}: {name}");
                compared += 1;
            }
        }
    }
    // What a circle reaches is the smaller part, so this says something about nearly every trait.
    assert!(compared > 1_000, "only {compared} values were compared");
    assert!(compared > 4 * circular_ones, "{circular_ones} in circles");
}

/// The traits that depend on themselves, and all that depend on those.
fn reached_by_a_circle(tree: &TileTree) -> Vec<bool> {
    let reached = |from: u32| {
        let mut seen = vec![false; tree.traits.len()];
        let mut open = vec![from];
        while let Some(slot) = open.pop() {
            for user in &tree.users[tree.users_of(slot)] {
                if !std::mem::replace(&mut seen[*user as usize], true) {
                    open.push(*user);
                }
            }
        }
        seen
    };
    let mut all = vec![false; tree.traits.len()];
    for slot in 0..tree.traits.len() {
        let seen = reached(u32::try_from(slot).expect("few traits"));
        if seen[slot] {
            for (all, seen) in all.iter_mut().zip(seen) {
                *all |= seen;
            }
        }
    }
    all
}

#[test]
fn changes_in_any_order_first_part() {
    changes_in_any_order(0..40);
}

#[test]
fn changes_in_any_order_second_part() {
    changes_in_any_order(40..80);
}

#[test]
fn changes_in_any_order_third_part() {
    changes_in_any_order(80..120);
}

#[test]
fn a_circle_comes_to_an_end_and_is_named_once() {
    let mut tree = tree(
        &menu()
            .works(
                "_up",
                [Part::from("copy", "me()", "_up"), Part::step("add", 1)],
            )
            .works(
                "_a",
                [Part::from("copy", "me()", "_b"), Part::step("add", 1)],
            )
            .works("_b", [Part::from("copy", "me()", "_a")])
            // These two depend on each other and agree at once.
            .works(
                "_c",
                [Part::from("copy", "me()", "_d"), Part::step("min", 5)],
            )
            .works("_d", [Part::from("copy", "me()", "_c")])
            .works(
                "_after",
                [Part::from("copy", "me()", "_up"), Part::step("mul", 10)],
            ),
    );
    let settled = tree.settle();
    let mut names: Vec<_> = settled.circles.iter().map(|(_, name)| &**name).collect();
    names.sort_unstable();
    // Of two that go round one is waiting for the other when the rounds are over.
    assert_eq!(names, ["_a", "_up"]);
    assert_eq!(number_of(&mut tree, "Menu/_up"), 8.0);
    assert_eq!(number_of(&mut tree, "Menu/_after"), 80.0);
    assert!(!settled.unfinished);
    assert_eq!(tree.settle().steps, 0);

    tree.write("Menu/_b", 100.0.into());
    let settled = tree.settle();
    assert!(settled.steps > 0 && settled.circles.is_empty());
    assert!(number_of(&mut tree, "Menu/_b") > 100.0);
}

#[test]
fn a_settle_stops_at_its_limit_and_the_next_one_goes_on() {
    let mut menu = menu().with("_0", 1);
    for at in 1..100 {
        let before = format!("_{}", at - 1);
        menu = menu.works(
            &format!("_{at}"),
            [Part::from("copy", "me()", &before), Part::step("add", 1)],
        );
    }
    let limits = TreeLimits {
        steps: 50,
        ..TreeLimits::default()
    };
    let mut tree = build(&menu, limits);
    let first = tree.settle();
    assert!(
        first.unfinished && (50..60).contains(&first.steps),
        "{}",
        first.steps
    );
    let times = settle_all(&mut tree);
    assert!((4..8).contains(&times), "{times}");
    assert_eq!(number_of(&mut tree, "Menu/_99"), 100.0);

    // A circle that needs more than the limit has all its rounds, and does not begin again.
    let mut large = self::menu();
    for at in 0..60 {
        let before = format!("_{}", (at + 59) % 60);
        large = large.works(
            &format!("_{at}"),
            [Part::from("copy", "me()", &before), Part::step("add", 1)],
        );
    }
    let limits = TreeLimits {
        steps: 100,
        ..TreeLimits::default()
    };
    let mut tree = build(&large, limits);
    let settled = tree.settle();
    assert_eq!((settled.steps, settled.unfinished), (8 * 60 * 3, false));
    assert_eq!(number_of(&mut tree, "Menu/_59"), 8.0 * 60.0);
}

#[test]
fn a_trait_is_worked_out_once_however_many_ways_lead_to_it() {
    // Each reads the one before it twice, so there are two to the power of 40 ways from the first to the last.
    let mut menu = menu().with("_0", 1);
    for at in 1..=40 {
        let before = format!("_{}", at - 1);
        menu = menu.works(
            &format!("_{at}"),
            [
                Part::from("copy", "me()", &before),
                Part::from("max", "me()", &before),
            ],
        );
    }
    let mut tree = tree(&menu);
    tree.settle();
    tree.write("Menu/_0", 7.0.into());
    // Two steps, and one for the trait itself.
    assert_eq!(tree.settle().steps, 40 * 3);
    assert_eq!(number_of(&mut tree, "Menu/_40"), 7.0);
}

#[test]
fn only_what_reads_something_new_is_worked_out() {
    let mut tree = tree(
        &menu()
            .with("_a", 1)
            .works(
                "_whole",
                [Part::from("copy", "me()", "_a"), Part::step("min", 5)],
            )
            .works("_far", [Part::from("copy", "me()", "_whole")])
            .put(Part::called("rect", "a").works("x", [Part::from("copy", "Menu", "_far")]))
            .put(Part::called("rect", "b").with("x", 3)),
    );
    tree.settle();
    tree.write("Menu/_a", 2.0.into());
    let settled = tree.settle();
    assert_eq!((settled.steps, settled.changed.len()), (3 + 2 + 2, 1));
    tree.write("Menu/_a", 7.0.into());
    tree.settle();
    // The value stays 5, so nothing behind it is touched.
    tree.write("Menu/_a", 8.0.into());
    let settled = tree.settle();
    assert_eq!((settled.steps, settled.changed.len()), (3, 0));
    // The same value again is no change at all.
    tree.write("Menu/_a", 8.0.into());
    assert_eq!(tree.settle(), crate::Settled::default());
}

#[test]
fn what_a_script_sets_stands_until_something_that_it_is_worked_out_from_changes() {
    let mut tree = tree(
        &menu()
            .with("_a", 1)
            .works("_b", [Part::from("copy", "me()", "_a")])
            .works("_c", [Part::from("copy", "me()", "_b")]),
    );
    assert!(tree.write("Menu/_b", 50.0.into()));
    assert_eq!(number_of(&mut tree, "Menu/_c"), 50.0);
    // A change that comes before the script sets the value counts before it.
    tree.write("Menu/_a", 2.0.into());
    tree.write("Menu/_b", 60.0.into());
    assert_eq!(number_of(&mut tree, "Menu/_b"), 60.0);
    tree.write("Menu/_a", 3.0.into());
    assert_eq!(number_of(&mut tree, "Menu/_c"), 3.0);
}

#[test]
fn a_name_means_the_nearest_tile_that_has_it() {
    let part = |of: i32| {
        Part::called("rect", "part")
            .put(Part::called("rect", "size").with("_v", of))
            .works("_read", [Part::from("copy", "size", "_v")])
    };
    let mut tree = tree(
        &menu()
            .put(part(1))
            .put(part(2))
            .works("_last", [Part::from("copy", "size", "_v")])
            .works(
                "_none",
                [Part::step("copy", 9), Part::from("copy", "gone", "_v")],
            )
            .works(
                "_not",
                [Part::step("copy", 9), Part::from("onlyif", "gone", "_v")],
            ),
    );
    assert_eq!(number_of(&mut tree, "Menu/part:0/_read"), 1.0);
    assert_eq!(number_of(&mut tree, "Menu/part:1/_read"), 2.0);
    assert_eq!(number_of(&mut tree, "Menu/_last"), 2.0);
    // A step that reads a tile that is not there is left out, and as a condition it does not hold.
    assert_eq!(number_of(&mut tree, "Menu/_none"), 9.0);
    assert_eq!(number_of(&mut tree, "Menu/_not"), 0.0);
    let gone: Vec<_> = tree.names_without_a_tile().collect();
    assert_eq!(gone, [(tree.menu(), "gone"); 2]);

    // The tile comes, and what looked for it finds it.
    let menu = tree.menu();
    let made = tree.insert(menu, &piece("<rect name='gone'><_v>4</_v></rect>"));
    let made = made.expect("a piece")[0];
    assert_eq!(number_of(&mut tree, "Menu/_none"), 4.0);
    assert_eq!(number_of(&mut tree, "Menu/_not"), 9.0);
    assert!(tree.remove(made));
    assert_eq!(number_of(&mut tree, "Menu/_none"), 9.0);
}

#[test]
fn slips_of_a_hand_with_one_meaning_are_read_as_they_are_meant() {
    let mut tree = tree(
        &menu()
            .with("_v", 5)
            .with("width", "10 px")
            .with("visible", "True")
            .works("_no_src", [Part::new("copy").attribute("trait", "_v")])
            .works("_case", [Part::from("copy", "MENU", "_V")])
            .works(
                "_no_trait",
                [
                    Part::step("copy", 3),
                    Part::new("copy").attribute("src", "me()"),
                ],
            )
            .put(
                Part::new("_like_a_copy")
                    .attribute("src", "me()")
                    .attribute("trait", "_v"),
            ),
    );
    for (name, is) in [
        ("_no_src", 5.0),
        ("_case", 5.0),
        ("_no_trait", 3.0),
        ("_like_a_copy", 5.0),
    ] {
        assert_eq!(number_of(&mut tree, &format!("Menu/{name}")), is, "{name}");
    }
    tree.settle();
    let seen = tree.seen(tree.menu()).expect("it is shown");
    assert_eq!(seen.rect.width, 10.0);
}

#[test]
fn a_path_leads_down_from_the_menu() {
    let mut tree = tree(
        &menu().with("id", 1).put(
            Part::called("rect", "List")
                .put(Part::called("rect", "row").with("_v", 1))
                .put(Part::called("rect", "row").with("_v", 2).with("id", 7))
                .put(Part::called("rect", "row:9").with("_v", 3))
                .put(
                    Part::new("rect")
                        .with("_v", 4)
                        .put(Part::called("rect", "deep")),
                ),
        ),
    );
    for (path, is) in [
        ("Menu/List/row/_v", 1.0),
        ("menu\\list\\ROW:1\\_V", 2.0),
        // A name with a colon of its own goes before the number.
        ("Menu/List/row:9/_v", 3.0),
        ("Menu/List/*:3/_v", 4.0),
        ("Menu/*/row:1/_v", 2.0),
        ("Menu#7/_v", 2.0),
        ("Menu#1/List/row/_v", 1.0),
    ] {
        assert_eq!(number_of(&mut tree, path), is, "{path}");
    }
    for path in [
        "",
        "/",
        "Menu",
        "Other/List/_v",
        "Menu/List/row:2/_v",
        "Menu/row/_v",
        "Menu#8/_v",
        "Menu/List/row/deep/_v",
        "Menu/List/row/",
        "Menu#/_v",
        "#7/_v",
    ] {
        assert_eq!(tree.read(path), None, "{path}");
        assert!(
            path.len() < 6 || !tree.write(path, 1.0.into()) || path.ends_with("/_v"),
            "{path}"
        );
    }
    assert_eq!(tree.find(&format!("Menu/{}", "*/".repeat(5000))), None);
    // The asterisk goes on where the rest of the path can be followed.
    let deep = tree.find("Menu/List/*/deep").expect("the tile");
    assert_eq!(tree.path(deep).as_deref(), Some("Menu/List/*:3/deep"));
    assert_eq!(tree.find("Menu/List/*:3/deep"), Some(deep));
    let row = tree.find("Menu/List/row:1").expect("the row");
    assert_eq!(tree.path(row).as_deref(), Some("Menu/List/row:1"));
    assert_eq!(tree.path(tree.menu()).as_deref(), Some("Menu"));
}

#[test]
fn the_first_child_of_a_path_can_be_number_one() {
    let menu = menu().put(Part::called("rect", "a").with("_v", 1));
    let setup = Setup {
        first_child: 1,
        ..Setup::default()
    };
    let mut tree = TileTree::build(&document(&menu), &setup).expect("tiles");
    assert_eq!(number_of(&mut tree, "Menu/*:1/_v"), 1.0);
    assert_eq!(tree.read("Menu/*:0/_v"), None);
}

#[test]
fn a_script_makes_a_trait_that_the_program_knows_or_that_is_the_files_own() {
    let mut tree = tree(&menu().put(Part::called("rect", "a")));
    assert!(tree.write("Menu/a/visible", 0.0.into()));
    assert!(tree.write("Menu/a/Width", 5.0.into()));
    assert!(tree.write("Menu/a/_new", 5.0.into()));
    assert!(!tree.write("Menu/a/visble", 0.0.into()));
    assert_eq!(number_of(&mut tree, "Menu/a/width"), 5.0);
}

#[test]
fn nothing_grows_beyond_its_limit() {
    let limits = TreeLimits {
        parts: 60,
        rows: 3,
        depth: 5,
        ..TreeLimits::default()
    };
    let mut tree = build(&list_of(), limits);
    let rows = tree.find("MadeUp/rows").expect("the list");
    let made: Vec<_> = (0..2)
        .map(|_| tree.row("row", rows, None).expect("room"))
        .collect();
    let parts = tree.parts();
    assert_eq!(tree.row("row", rows, None), Err(TreeProblem::TooManyParts));
    assert_eq!(tree.parts(), parts);
    for at in 0.. {
        if !tree.set(rows, &format!("_{at}"), 1.0.into()) {
            break;
        }
        assert!(tree.parts() <= 60);
    }
    // What goes makes room again, for the count of the rows too.
    for row in made {
        assert!(tree.remove(row));
        assert!(!tree.is_there(row));
    }
    check_books_after_settle(&mut tree);

    let limits = TreeLimits {
        rows: 2,
        depth: 4,
        ..TreeLimits::default()
    };
    let mut tree = build(&list_of(), limits);
    let rows = tree.find("MadeUp/rows").expect("the list");
    let row = tree.row("row", rows, None).expect("the first");
    assert_eq!(tree.row("row", row, None), Err(TreeProblem::TooDeep));
    tree.row("row", rows, None).expect("the second");
    assert_eq!(tree.row("row", rows, None), Err(TreeProblem::TooManyRows));
    tree.remove(row);
    tree.row("row", rows, None).expect("room again");
}

fn check_books_after_settle(tree: &mut TileTree) {
    tree.settle();
    check_books(tree);
}

#[test]
fn templates_that_a_script_brings_are_counted_too() {
    let limits = TreeLimits {
        parts: 60,
        ..TreeLimits::default()
    };
    let mut tree = build(&menu(), limits);
    let menu = tree.menu();
    let mut bring = |name: usize| {
        let text = format!("<template name='t{name}'><rect><x>1</x></rect></template>");
        tree.insert(menu, &piece(&text))
    };
    // The same name again takes no new room.
    assert!((0..100).all(|_| bring(0).is_ok()));
    let most = (1..100).find(|name| bring(*name).is_err());
    assert!(most.is_some_and(|most| most < 40), "{most:?}");
}

#[test]
fn all_that_a_template_made_goes_with_its_row() {
    let mut tree = tree(
        &menu().put(
            Part::called("template", "row")
                .put(Part::called("rect", "one"))
                .put(Part::called("text", "two").put(Part::called("rect", "three"))),
        ),
    );
    let menu = tree.menu();
    let parts = tree.parts();
    let first = tree.row("row", menu, None).expect("a row");
    let second = tree.row("row", menu, None).expect("a row");
    assert_eq!(tree.children(menu).count(), 4);
    let two = tree.find("Menu/two:1").expect("beside the second row");
    tree.settle();
    tree.remove(first);
    assert_eq!(tree.children(menu).collect::<Vec<_>>(), [second, two]);
    tree.settle();
    assert_eq!(tree.back_to_front().len(), 4);
    // One that went before does no harm.
    assert!(tree.remove(two) && tree.remove(second));
    check_books_after_settle(&mut tree);
    assert_eq!(tree.parts(), parts);
}

#[test]
fn a_tile_that_is_gone_is_named_by_nothing() {
    let mut tree = tree(&list_of());
    let rows = tree.find("MadeUp/rows").expect("the list");
    let first = tree.row("row", rows, None).expect("a row");
    tree.settle();
    tree.point(Some(first));
    tree.remove(first);
    assert!(tree.settle().changed.contains(&first));
    // The next row takes the room of the first one and is another tile.
    let room = tree.tiles.len();
    let second = tree.row("row", rows, None).expect("a row");
    assert_eq!(tree.tiles.len(), room);
    assert_ne!(second, first);
    assert_eq!((tree.pointed(), tree.seen(first)), (None, None));
    assert_eq!(tree.name(first), None);
    assert_eq!(tree.click(first), None);
    assert!(!tree.set(first, "x", 5.0.into()) && !tree.remove(first));
    assert!(!tree.remove(tree.menu()));
    assert_eq!(tree.tile(MENU).children.len(), 1);
}

#[test]
fn a_piece_changes_the_tile_that_it_is_put_into() {
    let mut tree = tree(
        &menu()
            .with("_v", 1)
            .works("x", [Part::from("copy", "me()", "_v")])
            .put(Part::called("rect", "a").works("x", [Part::from("copy", "Menu", "x")])),
    );
    let menu = tree.menu();
    let text = "<x>7</x><_v>2</_v><template name='t'><_w>8</_w><rect name='r'/></template><rect name='b'/>";
    let made = tree.insert(menu, &piece(text)).expect("a piece");
    assert_eq!(made, [tree.find("Menu/b").expect("the new tile")]);
    assert_eq!(number_of(&mut tree, "Menu/a/x"), 7.0);
    assert!(tree.settle().changed.contains(&menu));
    assert_eq!(tree.seen(menu).map(|seen| seen.rect.x), Some(7.0));
    // A trait that stands in the template itself is one of the row.
    tree.row("t", menu, None).expect("a row");
    assert_eq!(number_of(&mut tree, "Menu/r/_w"), 8.0);
    check_books_after_settle(&mut tree);
    let nothing = tree.insert(menu, &piece("<template name='empty'/>"));
    assert_eq!(nothing, Ok(Vec::<TileId>::new()));
    assert_eq!(
        tree.row("empty", menu, None),
        Err(TreeProblem::EmptyTemplate)
    );
    let no_menu = TileTree::build(&piece("<rect/>"), &Setup::default());
    assert_eq!(no_menu.err(), Some(TreeProblem::NoMenu));
}

#[test]
fn a_value_that_is_no_number_does_no_harm() {
    let mut tree = tree(&menu().works("_b", [Part::from("copy", "me()", "x")]));
    let menu = tree.menu();
    for number in [f32::NAN, f32::INFINITY] {
        tree.set(menu, "x", Value::Number(number));
        assert_eq!(number_of(&mut tree, "Menu/_b"), 0.0);
        assert_eq!(tree.settle().circles, []);
        assert_eq!(tree.settle(), crate::Settled::default());
    }
    tree.set(menu, "x", f32::MAX.into());
    tree.settle();
    assert_eq!(tree.seen(menu).map(|seen| seen.rect.x), Some(1e9));
}

#[test]
fn the_same_seed_gives_the_same_chance() {
    let menu = menu().works("_r", [Part::step("rand", 100)]);
    let with = |seed| {
        let setup = Setup {
            seed,
            ..Setup::default()
        };
        let mut tree = TileTree::build(&document(&menu), &setup).expect("tiles");
        tree.read("Menu/_r").expect("a number")
    };
    assert_eq!(with(3), with(3));
    assert_ne!(with(3), with(4));
}

#[test]
fn a_word_has_a_number_when_somebody_gives_it_one() {
    let menu = menu().with("_word", "&made_up;").works(
        "_sum",
        [Part::from("copy", "me()", "_word"), Part::step("add", 1)],
    );
    let setup = Setup {
        words: [("made_up".to_owned(), 41.0)].into(),
        ..Setup::default()
    };
    let mut tree = TileTree::build(&document(&menu), &setup).expect("tiles");
    assert_eq!(number_of(&mut tree, "Menu/_sum"), 42.0);
    assert_eq!(&*tree.read("Menu/_word").expect("a word").text(), "made_up");
    assert_ne!(tree.read("Menu/_word"), Some(Value::from("made_up")));
}

/// The inputs of the fuzz target `tiles`: a menu, a path, and three bytes for each act, with a byte 0 between them.
fn seeds() -> Vec<Vec<u8>> {
    let acts: Vec<u8> = (0..33_u8).flat_map(|at| [at, at / 11, 90 + at]).collect();
    let mut seeds = vec![Vec::new(), b"<menu/>".to_vec()];
    for (menu, path) in [
        (list_of(), "MadeUp/rows/row"),
        (list_of(), "MadeUp/rows/*:1/name/string"),
        (made_up(1, 60), "MadeUp/*/row"),
        (made_up(2, 60), "MadeUp/frame:0/_value"),
        (made_up(3, 60), "MadeUp#1/label"),
    ] {
        seeds.push([&menu.bytes(), &b"\0"[..], path.as_bytes(), b"\0", &acts].concat());
    }
    seeds
}

#[test]
fn the_committed_fuzz_seeds_are_the_generated_ones() {
    let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fuzz")
        .join("seeds")
        .join("tiles");
    for (number, bytes) in seeds().into_iter().enumerate() {
        let path = folder.join(format!("{number:02}"));
        if std::env::var_os("UPDATE_GOLDEN").is_some() {
            std::fs::create_dir_all(&folder).expect("a folder for the seeds");
            std::fs::write(&path, &bytes).expect("a seed is written");
        }
        let committed = std::fs::read(&path).expect("a committed seed");
        assert!(committed == bytes, "seed {number:02}");
    }
}
