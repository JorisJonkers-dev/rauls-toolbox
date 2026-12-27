// SPDX-License-Identifier: GPL-3.0-only

//! The scripts of what was made in play: in which order they run, and that a tick does not look at everything that the
//! plugins have placed to find them.

mod place;

use std::cell::RefCell;

use nvdata_resolve::FormId;
use nvdata_script::{Catalogue, parse_group};
use nvdata_testkit::plugin_file::{GroupSpec, PluginFile, RecordSpec};
use nvsim_actors::ActorCommand;
use nvsim_actors::commands::leave;
use nvsim_core::{Forms, PeerId, forms_looked_at};
use nvsim_items::ItemCommand;
use nvsim_items::commands::take;
use nvsim_script::capabilities::WITH_A_TRAIT;
use nvsim_script::vm::rules::GAME_MODE;
use nvsim_script::{FunctionTable, Value};
use nvsim_testkit::records::{WORLD, ground, healthy, holder, joins, world};
use nvsim_testkit::script::{Line, On, Script, scripted};
use nvsim_testkit::{Plugins, object, placed};
use nvsim_world::commands::{enable, move_, place as put};
use nvsim_world::forms::reference::{all, all_made};
use nvsim_world::stores::positions::POSITIONS;
use nvsim_world::{Space, WorldCommand};

use place::{Played, of};

const SCRIPT: u32 = 0x20;
/// An object with the script, which can be carried.
const LAMP: u32 = 7;
/// An object without one.
const STONE: u32 = 8;
const CHEST: u32 = 9;
/// Who the players are. They have the script too.
const PERSON: u32 = 0x50;
/// One who has none.
const WITHOUT: u32 = 0x51;
/// The references of the plugin: a lamp and the chest.
const PLACED: u32 = 0x60;
const HOLDS: u32 = 0x61;
/// The references from here on are the many of [`with_things`].
const MANY: u32 = 0x1_0000;

thread_local! {
    /// Whose script ran, one after the other.
    static RAN: RefCell<Vec<FormId>> = const { RefCell::new(Vec::new()) };
}

/// One function, which notes on whom it is called.
fn functions() -> FunctionTable {
    const ROWS: &str = r#"
origin = "example"

[[function]]
name = "MadeUpHere"
opcode = 0xFF50
returns = "nothing"
source = "synthetic"
summary = "Notes the reference that it is called on."
built = true
"#;
    let group = parse_group("example", ROWS).unwrap();
    let mut table = FunctionTable::new(Catalogue::from_groups(vec![group]), &WITH_A_TRAIT);
    table.register("MadeUpHere", |ctx, _| {
        let reference = ctx.reference()?;
        RAN.with_borrow_mut(|ran| ran.push(reference));
        Ok(Value::Nothing)
    });
    assert_eq!(table.problems(), []);
    table
}

/// A field with a lamp and a chest, and with so many stones.
fn with_things(count: u32) -> Plugins {
    let here = Line::Call(On::Own, 0xFF50, Vec::new());
    let person = healthy(RecordSpec::new(b"NPC_", PERSON), 100);
    let records = [
        Script::new().block(GAME_MODE, [here]).record(SCRIPT),
        scripted(LAMP, SCRIPT),
        object(STONE),
        holder(*b"CONT", CHEST, LAMP, 1),
        person.sub(b"SCRI", &SCRIPT.to_le_bytes()),
        healthy(RecordSpec::new(b"NPC_", WITHOUT), 100),
    ];
    let others = records
        .into_iter()
        .fold(GroupSpec::top(b"MISC"), GroupSpec::record);
    let mut field = vec![
        placed(PLACED, LAMP, [100.0, 100.0, 50.0]),
        placed(HOLDS, CHEST, [200.0, 100.0, 50.0]),
    ];
    field.extend((0..count).map(|at| placed(MANY + at, STONE, [300.0, 100.0, 50.0])));
    let file = PluginFile::new().group(others).group(world([field]));
    Plugins::from_files(&[("Base.esm", file)])
}

fn start(plugins: &Plugins) -> Played {
    Played::start(plugins, functions())
}

/// What a tick asked before there was a list of its own for what was made in play.
fn among_all(forms: Forms<'_>) -> Vec<FormId> {
    let ids = all(forms).map(|(id, _)| id);
    ids.filter(|id| id.is_run_time()).collect()
}

/// Makes a tick, and returns whose script ran in it. The scripts must have run in the order that [`among_all`] gives.
fn ran(game: &mut Played) -> Vec<FormId> {
    RAN.take();
    game.ticks(1);
    let ran = RAN.take();
    let forms = game.stores().forms();
    let made = among_all(forms);
    assert_eq!(all_made(forms).collect::<Vec<_>>(), made);
    let is_placed = |id: &FormId| game.stores().get(POSITIONS).get(*id).is_some();
    let has_script = |id: &FormId| {
        let base = nvsim_world::forms::reference::find(forms, *id)
            .unwrap()
            .base;
        ![STONE, WITHOUT].map(of).contains(&base)
    };
    let expected = [of(PLACED)].into_iter().chain(made);
    let expected: Vec<_> = expected.filter(is_placed).filter(has_script).collect();
    assert_eq!(ran, expected);
    ran
}

fn makes(base: u32) -> WorldCommand {
    let space = Space::World(of(WORLD));
    let (base, at) = (of(base), [500.0, 500.0, 100.0]);
    put::Command { base, space, at }.into()
}

fn moves(reference: FormId, x: f32) -> WorldCommand {
    let to = [x, 600.0, 100.0];
    move_::Command { reference, to }.into()
}

fn switches(reference: FormId, on: bool) -> WorldCommand {
    enable::Command { reference, on }.into()
}

/// The chest takes a reference out of the world.
fn takes(reference: FormId) -> ItemCommand {
    let by = of(HOLDS);
    take::Command { reference, by }.into()
}

fn come(player: u16) -> ActorCommand {
    joins(
        player,
        PERSON,
        field([1000.0 + 100.0 * f32::from(player), 1000.0]),
    )
}

/// This place on the ground.
fn field([x, y]: [f32; 2]) -> [f32; 3] {
    [x, y, ground([x, y, 0.0])]
}

fn goes(player: u16) -> ActorCommand {
    let player = PeerId(player);
    leave::Command { player }.into()
}

#[test]
fn scripts_of_what_was_made_in_play_run_in_the_order_of_the_ids_whatever_happens_to_it() {
    let plugins = with_things(3);
    let mut game = start(&plugins);
    // Somebody without a script is near the field all the time.
    game.lab(joins(4, WITHOUT, field([900.0, 1000.0])));
    assert_eq!(ran(&mut game), [of(PLACED)]);

    // Two lamps, a player, a stone, another player and a lamp are made in turns.
    game.lab(makes(LAMP));
    game.lab(makes(LAMP));
    game.lab(come(0));
    game.lab(makes(STONE));
    game.lab(come(1));
    game.lab(makes(LAMP));
    let all = ran(&mut game);
    let [placed, first, second, one, other, last] = all[..] else {
        panic!("{all:?}")
    };
    assert_eq!(
        [one, other],
        [0, 1].map(|player| game.body(player).unwrap())
    );

    // What moves or is switched off keeps its turn, and what leaves the world has none.
    game.lab(moves(last, 900.0));
    game.lab(moves(first, 1900.0));
    game.lab(switches(second, false));
    assert_eq!(ran(&mut game), all);
    game.lab(takes(first));
    assert_eq!(ran(&mut game), [placed, second, one, other, last]);
    game.lab(goes(0));
    assert_eq!(ran(&mut game), [placed, second, other, last]);
    // What is made now is the last, although others have left.
    game.lab(makes(LAMP));
    let after = ran(&mut game);
    assert_eq!(after[..4], [placed, second, other, last]);
    assert!(after[4] > last);

    // A load brings the same ones back, and they go on in the same way.
    let mut loaded = game.loaded(start(&plugins));
    for game in [&mut game, &mut loaded] {
        assert_eq!(ran(game), after);
        game.lab(switches(second, true));
        game.lab(takes(last));
        game.lab(come(0));
        game.lab(makes(LAMP));
        let now = ran(game);
        assert_eq!(now[..4], [placed, second, one, other]);
        assert_eq!(now[4..], [after[4], *now.last().unwrap()]);
    }
    assert_eq!(game.digests(), loaded.digests());
}

/// How many forms this looks at.
fn looked_at(what: impl FnOnce()) -> u64 {
    let before = forms_looked_at();
    what();
    forms_looked_at() - before
}

#[test]
fn a_tick_looks_at_as_many_forms_in_a_place_of_8000_things_as_in_an_empty_one() {
    let [few, many] = [0, 8_000].map(|count| {
        let mut game = start(&with_things(count));
        game.lab(joins(4, WITHOUT, field([900.0, 1000.0])));
        // The first ticks find out what is near.
        game.ticks(3);
        // To look for what was made in play among everything is what a tick must not do, and it would be seen here.
        let all = looked_at(|| drop(among_all(game.stores().forms())));
        assert!(all > u64::from(count), "{all}");
        looked_at(|| game.ticks(1))
    });
    assert_eq!(many, few);
    assert!(many < 500, "{many}");
}
